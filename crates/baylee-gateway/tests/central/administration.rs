//! The official gateway's administration from the game client, against a real
//! Central (`docs/protocol/orders.md` §"Administration from the client"): the
//! right is Central's administrators' and nobody else's, it reads this
//! gateway and ends a game on it with Central's word of that moment, and it
//! ends with the session at Central.
use super::{Endpoint, common, fresh, seat, server::Served};
use baylee_account::clerk::Clerk;
use baylee_account::wire::{GatewayAct, GatewayOrder};
use baylee_account::{Account, Error, Reading, Refusal};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;

fn read(session: &baylee_account::Administration, what: Reading<'_>) -> serde_json::Value {
    serde_json::from_slice(&session.read(what).unwrap()).unwrap()
}

/// The last time `name` showed Central the password is an hour past: what wants it
/// shown anew asks for it.
fn an_hour_later(runtime: &Runtime, operator: &sea_orm::DatabaseConnection, name: &str) {
    use sea_orm::ConnectionTrait as _;
    let aged = format!(
        "UPDATE central_identity.sessions s
            SET created_at = s.created_at - interval '1 hour',
                proven_at = s.proven_at - interval '1 hour'
           FROM central_identity.accounts a
          WHERE a.id = s.account_id AND a.username_key = '{name}'"
    );
    let aged = runtime
        .block_on(operator.execute_unprepared(&aged))
        .unwrap();
    assert!(aged.rows_affected() >= 1, "no session of {name}");
}

/// An order that wants the password shown anew is signed once it was, and so is
/// an act: the session it begins at Central holds no administrator's token yet.
fn proves_then_orders(
    runtime: &Runtime,
    operator: &sea_orm::DatabaseConnection,
    mut keeper: Account,
    origin: &str,
) -> Account {
    let asked = Arc::new(AtomicUsize::new(0));
    let asks = Arc::clone(&asked);
    keeper.password_dialog(move || {
        asks.fetch_add(1, Ordering::Relaxed);
        Ok(fresh::password().to_owned().into())
    });
    let mut keeper = Clerk::new(keeper);
    let restart = || {
        serde_json::from_str::<GatewayOrder>(r#"{"order":"restart_part","part":"agent"}"#).unwrap()
    };
    for times in 1..=2 {
        an_hour_later(runtime, operator, "gateway_keeper");
        for _ in 0..2 {
            let signed = runtime.block_on(keeper.order_token(origin.to_owned(), restart()));
            assert!(matches!(signed, Ok(Some(_))), "Central signs the order");
            assert_eq!(asked.load(Ordering::Relaxed), times, "asked once");
        }
    }
    keeper.into_account().unwrap()
}

pub(super) fn run(
    runtime: &Runtime,
    served: &Served,
    endpoint: &Endpoint,
    operator: &sea_orm::DatabaseConnection,
) {
    let (gateway, origin) = (&served.gateway, &served.origin);
    let register = |name: &str| -> Account {
        fresh::register(runtime, &served.service, endpoint, name, fresh::DOCUMENT)
    };
    let keeper = register("gateway_keeper");
    // Playing here makes nobody an administrator.
    keeper.admit(origin).unwrap();
    assert_eq!(keeper.administers(origin), Some(false));
    runtime
        .block_on(central_postgres::appoint_admin(operator, "gateway_keeper"))
        .unwrap();
    assert_eq!(keeper.administers(origin), Some(true));
    let mut session = keeper
        .administer(origin)
        .map_err(|turned| turned.error)
        .unwrap();
    assert_eq!(read(&session, Reading::Overview)["role"], "central");
    let keeper = proves_then_orders(runtime, operator, keeper, origin);
    session = session
        .renewed(&keeper.administrator_token(origin).unwrap())
        .or_else(|_| keeper.administer(origin).map_err(|turned| turned.error))
        .unwrap();

    // Somebody else's game.
    let player = register("kept_player");
    let bearer = player.admit(origin).unwrap().token.clone();
    let table = seat::LiveSeat::open(runtime, gateway, &bearer);
    let live = read(&session, Reading::Live);
    let acts = live["acts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|acts| acts["id"] == table.game.as_str())
        .expect("the running game is listed");
    assert_eq!(acts["close"], serde_json::Value::Null);
    session = session
        .renewed(&keeper.administrator_token(origin).unwrap())
        .unwrap();
    // Central's word that opens a session ends no game, nor does one for
    // following it.
    let end = |token| {
        session
            .end_game(&table.game, "the check is over", &token)
            .map_err(|turned| turned.error)
    };
    let whole = keeper.administrator_token(origin).unwrap();
    assert_eq!(end(whole), Err(Error::TermsRequired), "a 403");
    let act = |act| keeper.act_token(origin, act, &table.game).unwrap();
    assert_eq!(end(act(GatewayAct::Watch)), Err(Error::TermsRequired));
    session
        .follow(&table.game, &act(GatewayAct::Watch))
        .map_err(|turned| turned.error)
        .unwrap();
    end(act(GatewayAct::Close)).unwrap();

    // Signed out at Central, and not told to this gateway: it learns on its
    // own, and the bearer opens nothing any more.
    keeper.logout().unwrap();
    let deadline = Instant::now() + Duration::from_secs(40);
    while !matches!(session.read(Reading::Overview), Err(Refusal::Session)) {
        assert!(
            Instant::now() < deadline,
            "the session outlived its sign-out"
        );
        std::thread::sleep(Duration::from_millis(500));
    }
    let (status, _) = common::http(gateway.port, "GET", "/manage/overview", Some(&bearer), "");
    assert_eq!(status, 401, "a player's session is not an administrator's");
}
