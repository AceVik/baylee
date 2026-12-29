//! A gateway that brings its own parts along, seen from its supervisor: these
//! tests are that supervisor (`baylee_companions::wire`), so nothing is
//! fetched and no other program is needed. The real one is in
//! `e2e_processes`.

use crate::common::{self, Gateway, http, json_field};
use crate::e2e_administration::{give, post, signed};
use crate::e2e_local_agents::{hear, over_unix, say};
use crate::e2e_manage::{ADMIN, COLLEAGUE, House, PLAYER};
use crate::stub_central::{Stub, linked};
use baylee_client_core::manage::asks::Order;
use baylee_client_core::manage::server::{Server, UpdateMode, UpdateStage};
use baylee_companions::wire::{
    Choice, EXIT_AGAIN, EXIT_NO_DATABASE, LATER_SCHEMA_VAR, Mode, Release, SUPERVISED_STATE_VAR,
    SUPERVISED_VAR, Says, Stage, Told, Update, socket,
};
use baylee_protocol::execution::{Identity, Variant};
use baylee_protocol::v1::{self, envelope::Msg};
use futures_util::StreamExt as _;
use std::path::Path;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

/// What a gateway is given to have a supervisor.
pub(crate) fn supervised(run: &Path) -> Vec<(&'static str, String)> {
    let run = run.display().to_string();
    vec![
        (SUPERVISED_VAR, run.clone()),
        (SUPERVISED_STATE_VAR, run.clone()),
        ("BAYLEE_UNIX_SOCKET", format!("{run}/gateway.sock")),
        ("RUST_LOG", "warn,baylee_gateway=info".into()),
    ]
}

/// `what` once `look` finds it, within half a minute.
async fn soon<T>(what: &str, gw: &Gateway, mut look: impl FnMut() -> Option<T>) -> T {
    // Once a second: the administration answers one administrator no faster.
    for _ in 0..30 {
        if let Some(found) = look() {
            return found;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    panic!("never: {what}\n{}", gw.logs());
}

fn unix_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after 1970")
        .as_secs()
}

fn native(variant: Variant) -> Identity {
    Identity::native(
        variant,
        baylee_build::short(),
        baylee_build::COMMIT,
        u32::from(baylee_core::preset::AIProfile::GENERATION),
    )
}

fn hello(gw: &Gateway) -> Msg {
    Msg::AgentHello(v1::AgentHello {
        engines: vec![
            native(Variant::Standard).to_metadata(),
            native(Variant::StandardLoops).to_metadata(),
        ],
        token: gw.agent_token.clone(),
        name: "its own".into(),
        capacity: 2,
        executor: baylee_build::short().into(),
        protocol_version: baylee_protocol::PROTOCOL_VERSION,
    })
}

/// The secret a gateway made for its own agent opens nothing from outside.
#[tokio::test]
async fn the_agent_of_a_supervised_gateway_comes_in_on_its_socket_only() {
    let run = tempfile::tempdir().expect("a directory");
    let gw = common::spawn_gateway_with("supervised_door", &supervised(run.path()));
    let mut outside = common::dial(&format!("ws://127.0.0.1:{}/agent/ws", gw.port))
        .await
        .expect("the port answers");
    common::send(
        &mut outside,
        &v1::Envelope {
            msg: Some(hello(&gw)),
        },
    )
    .await;
    assert_eq!(common::next_msg(&mut outside).await, None, "sent away");

    let mut own = over_unix(&socket(run.path()), "/agent/ws").await;
    say(&mut own, hello(&gw)).await;
    assert!(matches!(hear(&mut own).await, Msg::AgentWelcome(_)));
    let says = soon("the supervisor hears of the agent", &gw, || {
        Says::read(run.path()).filter(|says| says.agents == 1)
    })
    .await;
    assert_eq!(says.build, baylee_build::short());
    assert_eq!(says.port, gw.port);
    assert!(says.ok);
    assert_eq!(says.holds, None, "nothing runs here");
}

/// Ranked games are offered with the signed release's engine and no other;
/// an administrator reads why not, and chooses what becomes of a newer one.
#[tokio::test(flavor = "multi_thread")]
async fn a_supervised_gateway_tells_its_administrator_how_it_stands() {
    let run = tempfile::tempdir().expect("a directory");
    let mut house = House::with("supervised_page", &supervised(run.path()));
    common::ranked::seed(&house.gw).await;
    let mut own = over_unix(&socket(run.path()), "/agent/ws").await;
    say(&mut own, hello(&house.gw)).await;
    assert!(matches!(hear(&mut own).await, Msg::AgentWelcome(_)));
    let admin = house.admin();
    let page = |house: &House| -> Server {
        let (status, body) = house.get(Some(&admin), "/manage/server?hours=1");
        assert_eq!(status, 200, "{body}");
        serde_json::from_str(&body).expect("the page reads it")
    };
    let ranked = |house: &House| {
        let parts = page(house).parts;
        let part = parts.into_iter().find(|part| part.part == "ranked");
        part.expect("every gateway says it of its ranked games")
    };
    let release = |engines| Release {
        version: "9.9.9".into(),
        commit: "0".repeat(40),
        engines,
    };
    let mut told = Told {
        update: Update {
            package: true,
            installed: "9.9.9".into(),
            ..Update::default()
        },
        ..Told::default()
    };
    house.gw.tell(&told);
    let now = ranked(&house);
    assert_ne!(now.state, "running", "no package was checked");
    assert!(now.say.is_some(), "and it says so");

    told.release = Some(release(vec![native(Variant::Standard)]));
    house.gw.tell(&told);
    let other = soon("the release's engines are known", &house.gw, || {
        Some(ranked(&house)).filter(|part| part.say != now.say)
    })
    .await;
    assert_ne!(other.state, "running", "another source's engine");

    told.release = Some(release(vec![
        native(Variant::Standard),
        native(Variant::StandardLoops),
    ]));
    house.gw.tell(&told);
    soon("ranked games are offered", &house.gw, || {
        (ranked(&house).state == "running").then_some(())
    })
    .await;

    // A newer release waits: no ranked game is held up for nothing.
    let updates = page(&house).updates.expect("the supervisor said");
    assert_eq!(updates.mode, UpdateMode::Install);
    let choose = |house: &House, bearer: &str, key: u8, order: &Order| {
        let token = house.stub.order_token(house.port(), key, 0, signed(order));
        post(house, bearer, order, &token)
    };
    let yes_to = |version| Order::update_yes(version).expect("a version");
    let only_tell = Order::update_mode(UpdateMode::Tell).expect("a switch");
    let player = linked(&house.gw, &house.stub, PLAYER);
    assert_eq!(choose(&house, &player, PLAYER, &only_tell).0, 401);
    assert_eq!(Choice::read(run.path()), Choice::default());
    assert_eq!(choose(&house, &admin, ADMIN, &only_tell).0, 204);
    assert_eq!(Choice::read(run.path()).mode, Some(Mode::Tell));
    let yes = yes_to("9.9.10");
    assert_eq!(choose(&house, &admin, ADMIN, &yes).0, 409, "nobody asked");

    told.update.mode = Mode::Tell;
    told.update.locked = true;
    told.update.stage = Stage::Asks;
    told.update.available = Some("9.9.10".into());
    house.gw.tell(&told);
    soon("the page asks for a yes", &house.gw, || {
        page(&house)
            .updates
            .filter(|updates| updates.stage == UpdateStage::Asks && updates.locked)
    })
    .await;
    assert_eq!(
        choose(&house, &admin, ADMIN, &only_tell).0,
        409,
        "it is locked"
    );
    let wrong = yes_to("9.9.11");
    assert_eq!(choose(&house, &admin, ADMIN, &wrong).0, 409);
    let colleague = house.stub.sign_in_admin(house.port(), COLLEAGUE, 0);
    assert_eq!(choose(&house, &colleague, COLLEAGUE, &yes).0, 204);
    let chosen = Choice::read(run.path());
    assert_eq!(chosen.yes.as_deref(), Some("9.9.10"));
    assert_eq!(chosen.mode, Some(Mode::Tell), "one does not undo the other");
    let logs = house.gw.logs();
    assert!(logs.contains("switch.set") && logs.contains("update.agree"));
}

/// What the supervisor passes on of the agent's log stands beside the gateway's
/// own lines, and is counted where it is grave.
#[tokio::test(flavor = "multi_thread")]
async fn a_supervised_gateway_shows_what_its_agent_says() {
    let run = tempfile::tempdir().expect("a directory");
    let house = House::with("supervised_log", &supervised(run.path()));
    let admin = house.admin();
    let lines = std::os::unix::net::UnixDatagram::unbound().expect("a socket");
    let line = "agent\t2026-12-29T15:00:00.123456Z ERROR baylee_agent: engine wait failed \
                game_id=\"g-1\" peer=203.0.113.9:4711";
    lines
        .send_to(line.as_bytes(), run.path().join("lines.sock"))
        .expect("the gateway listens");
    let read = |path: &str| {
        let (status, body) = house.get(Some(&admin), path);
        assert_eq!(status, 200, "{body}");
        body
    };
    soon("the line is there", &house.gw, || {
        let body = read("/manage/log?level=error&find=engine%20wait");
        body.contains(r#""said":"engine wait failed game_id=\"g-1\"""#)
            .then_some(())
    })
    .await;
    soon("it is counted", &house.gw, || {
        read("/manage/errors?days=1")
            .contains("engine wait failed")
            .then_some(())
    })
    .await;
}

/// Reads the lobby on until it names `wanted` as the newest release; it moves
/// for other reasons too.
async fn says(lobby: &mut common::Socket, wanted: Option<&str>) {
    let read = async {
        loop {
            let frame = lobby.next().await.expect("open").expect("readable");
            let Message::Text(text) = frame else { continue };
            let page: serde_json::Value = serde_json::from_str(&text).expect("a page");
            if page["release"].as_str() == wanted {
                return;
            }
        }
    };
    let within = tokio::time::timeout(common::WAIT_BUDGET, read).await;
    assert!(within.is_ok(), "the lobby never named {wanted:?}");
}

/// A gateway says that it is at work for as long as it is there, whatever
/// became of its supervisor: nobody is started beside one that still stores its
/// games.
#[tokio::test]
async fn a_gateway_says_that_it_is_at_work_until_it_is_gone() {
    let run = tempfile::tempdir().expect("a directory");
    let mut gw = common::spawn_gateway_with("supervised_at_work", &supervised(run.path()));
    let held = || {
        let file = std::fs::File::open(run.path().join(".at-work")).expect("the lock");
        matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock))
    };
    assert!(held());
    gw.crash();
    assert!(!held());
}

/// What the supervisor finds reaches a client that is already here, without
/// its asking: it fetches its own update then.
#[tokio::test(flavor = "multi_thread")]
async fn a_newer_release_is_pushed_to_every_client() {
    let run = tempfile::tempdir().expect("a directory");
    let mut house = House::with("supervised_newer", &supervised(run.path()));
    let player = linked(&house.gw, &house.stub, PLAYER);
    let url = common::lobby_url(house.port(), &player, "");
    let mut lobby = common::dial(&url).await.expect("the lobby answers");
    says(&mut lobby, None).await;

    let mut told = Told::default();
    told.update.available = Some("9.9.10".into());
    house.gw.tell(&told);
    says(&mut lobby, Some("9.9.10")).await;

    // Taken back, it is no longer said.
    told.update.available = None;
    house.gw.tell(&told);
    says(&mut lobby, None).await;
}

/// Once a newer release has waited two hours, no table begins that would hold
/// it up further, neither while it is arranged nor when it is started; one of
/// people or the house does. The tables it ends hear of it in time.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_that_has_waited_long_is_held_up_by_no_new_table() {
    let run = tempfile::tempdir().expect("a directory");
    let mut gw = common::spawn_gateway_with("supervised_closed", &supervised(run.path()));
    let mut own = over_unix(&socket(run.path()), "/agent/ws").await;
    say(&mut own, hello(&gw)).await;
    assert!(matches!(hear(&mut own).await, Msg::AgentWelcome(_)));
    let port = gw.port;
    let post = |path: &str, bearer: &str, body: &str| http(port, "POST", path, Some(bearer), body);
    let opened = |who: &str, more: &str| {
        let player = common::login(port, who, who);
        let deck = r#"{"name":"d","cards":["60 Forest"]}"#;
        let (status, said) = post("/decks", &player, deck);
        assert_eq!(status, 200, "{said}");
        let deck = json_field(&said, "deck_id");
        let table = format!(r#"{{"deck_id":"{deck}",{more}}}"#);
        let (status, said) = post("/lobby/games", &player, &table);
        assert_eq!(status, 200, "{said}");
        (player, json_field(&said, "game_id").to_owned())
    };
    let ticket = |game: &str| baylee_protocol::chair_ticket_path(game, 1);
    let updating = |(status, said): (u16, String)| {
        let said: serde_json::Value = serde_json::from_str(&said).expect("an answer");
        status == 503 && said["refusal"]["code"] == "updating"
    };

    // One table with a language model is arranged already.
    let (early, arranged) = opened("early", r#""seats":2"#);
    let (status, said) = post(&ticket(&arranged), &early, "{}");
    assert_eq!(status, 200, "{said}");
    let (status, said) = post(
        &baylee_protocol::chair_redeem_path(&arranged, 1),
        json_field(&said, "ticket"),
        r#"{"display_name":"LLM-test","deck":{"name":"s","cards":["60 Swamp"]}}"#,
    );
    assert_eq!(status, 200, "{said}");
    let ready = format!("/lobby/games/{arranged}/chair/ready");
    assert_eq!(post(&ready, json_field(&said, "seat_token"), "{}").0, 204);

    let mut told = Told::default();
    told.update.stage = Stage::Ready;
    told.update.closed = true;
    told.update.ends_at = Some(unix_now() + 3600);
    gw.tell(&told);
    let (late, room) = opened("later", r#""seats":2"#);
    soon("no language model sits down any more", &gw, || {
        updating(post(&ticket(&room), &late, "{}")).then_some(())
    })
    .await;
    let start = format!("/lobby/games/{arranged}/start");
    assert!(updating(post(&start, &early, "{}")), "{}", gw.logs());
    let tape = format!("/replays/{arranged}/tape");
    assert!(
        updating(post(&tape, &early, r#"{"perspective":"public"}"#)),
        "nor is a game replayed"
    );
    let (alone, playing) = opened("alone", r#""mode":"ai""#);
    let says = soon("the supervisor hears of the game", &gw, || {
        Says::read(run.path()).filter(|says| says.holds.is_some())
    })
    .await;
    assert!(says.ready, "it knew what it was asked");

    let lines = |who: &str| {
        let (status, said) = http(port, "GET", "/lobby/games", Some(who), "");
        assert_eq!(status, 200, "{said}");
        let page: serde_json::Value = serde_json::from_str(&said).expect("a page");
        page["lines"].as_array().cloned().unwrap_or_default()
    };
    assert!(lines(&alone).is_empty(), "an hour before");
    told.update.ends_at = Some(unix_now() + 600);
    gw.tell(&told);
    // Its engine never came, so there is no record to go on from.
    let said = soon("the table hears of its end", &gw, || {
        Some(lines(&alone)).filter(|lines| !lines.is_empty())
    })
    .await;
    assert_eq!(said.len(), 1, "once: {said:?}");
    assert_eq!(said[0]["game_id"], *playing);
    assert!(said[0]["text"].as_str().unwrap().contains("ends then"));
    assert!(lines(&late).is_empty(), "a room is not playing");
}

/// Which engines ended by themselves is what a release on trial is judged by,
/// so one that was let go is none of them.
#[tokio::test(flavor = "multi_thread")]
async fn the_supervisor_hears_of_the_engines_that_broke() {
    use crate::e2e_engine_lifecycle::{create, engine};
    let run = tempfile::tempdir().expect("a directory");
    let gw = common::spawn_gateway_with("supervised_broken", &supervised(run.path()));
    let mut own = over_unix(&socket(run.path()), "/agent/ws").await;
    say(&mut own, hello(&gw)).await;
    assert!(matches!(hear(&mut own).await, Msg::AgentWelcome(_)));
    let exited = |game: &str| {
        Msg::EngineStatus(v1::EngineStatus {
            game_id: game.into(),
            kind: v1::engine_status::Kind::Exited.into(),
            detail: "exit status: 101".into(),
        })
    };

    // One whose game was over ends with an error too: its link was closed.
    let mut said = 0;
    for how in ["over", "its link first", "its agent first", "it never came"] {
        let (_, game) = create(&gw, &how.replace(' ', "_"));
        let Msg::StartEngine(start) = hear(&mut own).await else {
            panic!("an engine is ordered");
        };
        let mut link = None;
        if how != "it never came" {
            link = Some(engine(&start).await);
        }
        if how == "over" {
            let over = Msg::GameEnded(v1::GameEnded {
                game_id: game.clone(),
                ..Default::default()
            });
            let link = link.as_mut().expect("its link");
            common::send(link, &v1::Envelope { msg: Some(over) }).await;
        } else {
            said += 1;
        }
        if how == "its agent first" {
            say(&mut own, exited(&game)).await;
            tokio::time::sleep(Duration::from_millis(300)).await;
            drop(link);
            assert!(matches!(hear(&mut own).await, Msg::StopEngine(_)));
        } else {
            if how != "over" {
                drop(link);
            }
            if how != "it never came" {
                assert!(matches!(hear(&mut own).await, Msg::StopEngine(_)));
            }
            say(&mut own, exited(&game)).await;
            if how == "it never came" {
                assert!(matches!(hear(&mut own).await, Msg::StopEngine(_)));
            }
        }
        let says = soon(how, &gw, || {
            Says::read(run.path()).filter(|says| says.broken == said)
        });
        says.await;
    }
    assert_eq!(said, 3);
}

/// Whoever runs the programs themselves has no switch here.
#[tokio::test(flavor = "multi_thread")]
async fn an_operator_s_own_programs_are_not_updated_from_the_page() {
    let house = House::with(
        "supervised_not",
        &[("BAYLEE_ADMIN_ORDERS", "all".to_owned())],
    );
    let order = Order::update_mode(UpdateMode::Off).expect("a switch");
    let (status, said) = give(&house, &house.admin(), &order);
    assert_eq!(status, 404, "{said}");
}

/// Runs a second gateway on `gw`'s database until it ends by itself: its code
/// and its last words.
fn another_on(gw: &Gateway, env: &[(&str, String)]) -> (Option<i32>, String) {
    let there = tempfile::tempdir().expect("a directory");
    let done = std::process::Command::new(env!("CARGO_BIN_EXE_baylee-gateway"))
        .current_dir(there.path())
        .env("PORT", "0")
        .env("BAYLEE_BIND", "127.0.0.1")
        .env("BAYLEE_COMPANIONS", "off")
        .env("DATABASE_URL", gw.database_url())
        .env("BAYLEE_AGENT_TOKEN", "another")
        .env("BAYLEE_ART_PATH", "off")
        .env("BAYLEE_DECK_IMAGE_PATH", "off")
        .env("BAYLEE_BANLIST_UPDATES", "off")
        .env("BAYLEE_CATALOG_UPDATES", "off")
        .envs(env.iter().map(|(key, value)| (*key, value.as_str())))
        .stdin(std::process::Stdio::piped())
        .output()
        .expect("it starts");
    let words = String::from_utf8_lossy(&done.stderr).into_owned();
    (done.status.code(), words)
}

/// Two gateways that both bring their own agent would play every running game
/// twice.
#[tokio::test(flavor = "multi_thread")]
async fn a_database_has_one_supervised_gateway_and_one_that_loses_it_starts_again() {
    let run = tempfile::tempdir().expect("a directory");
    let mut gw = common::spawn_gateway_with("supervised_hold", &supervised(run.path()));
    let second = tempfile::tempdir().expect("a directory");
    let env = [(SUPERVISED_VAR, second.path().display().to_string())];
    let (code, words) = tokio::task::block_in_place(|| another_on(&gw, &env));
    assert_eq!(code, Some(EXIT_NO_DATABASE), "{words}");
    assert!(
        words.contains("another gateway runs on this database"),
        "{words}"
    );

    let ended = gw.scalar(
        "SELECT count(pg_terminate_backend(pid)) FROM pg_locks WHERE locktype = 'advisory' \
         AND objid::bigint = hashtext(current_schema() || '/baylee/gateway/v1')::bigint \
         & 4294967295",
    );
    assert_eq!(ended, 1, "one connection holds the database");
    assert_eq!(gw.ends_with(), Some(EXIT_AGAIN), "{}", gw.logs());
    gw.restart();
    assert_eq!(http(gw.port, "GET", "/health", None, "").0, 200);
}

/// A release on trial is not blamed for a database that is not there.
#[test]
fn a_supervised_gateway_says_when_its_database_is_not_to_be_had() {
    let there = tempfile::tempdir().expect("a directory");
    let done = std::process::Command::new(env!("CARGO_BIN_EXE_baylee-gateway"))
        .current_dir(there.path())
        .env("PORT", "0")
        // Nobody listens on port 1 of this machine.
        .env("DATABASE_URL", "postgres://baylee@127.0.0.1:1/baylee")
        .env("BAYLEE_AGENT_TOKEN", "another")
        .env(SUPERVISED_VAR, there.path())
        .stdin(std::process::Stdio::piped())
        .output()
        .expect("it starts");
    let words = String::from_utf8_lossy(&done.stderr);
    assert_eq!(done.status.code(), Some(EXIT_NO_DATABASE), "{words}");
}

/// An update may be taken back: the release before starts on the database the
/// newer one changed, but only if its supervisor says that this is so.
#[tokio::test(flavor = "multi_thread")]
async fn an_older_release_starts_on_a_later_schema_only_when_told_to() {
    let run = tempfile::tempdir().expect("a directory");
    let mut gw = common::spawn_gateway_with("supervised_later", &supervised(run.path()));
    assert!(gw.stop());
    gw.sql(
        "INSERT INTO seaql_migrations (version, applied_at) VALUES ('m29991231_000999_later', 0)",
    );
    let there = tempfile::tempdir().expect("a directory");
    let env = [(SUPERVISED_VAR, there.path().display().to_string())];
    let (code, words) = tokio::task::block_in_place(|| another_on(&gw, &env));
    assert!(
        code != Some(0) && words.contains("m29991231_000999_later"),
        "{code:?} {words}"
    );
    gw.env.push((LATER_SCHEMA_VAR.into(), "1".into()));
    gw.restart();
    assert_eq!(http(gw.port, "GET", "/health", None, "").0, 200);
}

/// With nobody's choice, guests come in for as long as nobody else could, and
/// the token's file links the gateway while it runs.
#[tokio::test(flavor = "multi_thread")]
async fn guests_come_in_until_the_gateway_is_linked_and_no_restart_is_needed() {
    use std::os::unix::fs::PermissionsExt as _;
    let run = tempfile::tempdir().expect("a directory");
    let stub = Stub::serve(Duration::ZERO);
    let mut env = supervised(run.path());
    env.push(("BAYLEE_AUTH_MODE", String::new()));
    env.push((
        "BAYLEE_CENTRAL_ENDPOINT",
        format!("http://127.0.0.1:{}", stub.port),
    ));
    let gw = common::spawn_gateway_with("supervised_link", &env);
    let mode = || {
        let (status, body) = http(gw.port, "GET", "/auth/config", None, "");
        assert_eq!(status, 200, "{body}");
        json_field(&body, "auth_mode").to_owned()
    };
    let guest = || {
        let body = r#"{"display_name":"Visitor"}"#;
        http(gw.port, "POST", "/auth/guest", None, body)
    };
    assert_eq!(mode(), "guests");
    let (status, body) = guest();
    assert_eq!(status, 200, "{body}");

    let file = run.path().join("central-token");
    let token =
        baylee_account::owner::token_text(&baylee_account::Token::generate().expect("a token"));
    std::fs::write(&file, token.as_bytes()).expect("written");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).expect("its owner's");
    soon("the gateway is linked", &gw, || {
        (mode() == "central").then_some(())
    })
    .await;
    assert_eq!(guest().0, 403);
}

/// Whoever takes the link away on the console has done so for good: the
/// token's file, which still lies there, links again only when it is written
/// anew.
#[tokio::test(flavor = "multi_thread")]
async fn a_link_taken_away_on_the_console_stays_away_over_a_restart() {
    use std::os::unix::fs::PermissionsExt as _;
    const CONSOLE: &str = "e2e-admin-token-0123456789abcdef0123456789";
    let run = tempfile::tempdir().expect("a directory");
    let stub = Stub::serve(Duration::ZERO);
    let port_file = run.path().join("console.port");
    let mut env = supervised(run.path());
    env.extend([
        ("BAYLEE_AUTH_MODE", String::new()),
        (
            "BAYLEE_CENTRAL_ENDPOINT",
            format!("http://127.0.0.1:{}", stub.port),
        ),
        ("BAYLEE_ADMIN_TOKEN", CONSOLE.into()),
        ("BAYLEE_ADMIN_BIND", "127.0.0.1:0".into()),
        ("BAYLEE_ADMIN_PORT_FILE", port_file.display().to_string()),
    ]);
    let write = || {
        let file = run.path().join("central-token");
        let token =
            baylee_account::owner::token_text(&baylee_account::Token::generate().expect("a token"));
        std::fs::write(&file, token.as_bytes()).expect("written");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600))
            .expect("its owner's");
    };
    write();
    let mut gw = common::spawn_gateway_with("supervised_unlink", &env);
    let mode = |gw: &Gateway| {
        let (status, body) = http(gw.port, "GET", "/auth/config", None, "");
        assert_eq!(status, 200, "{body}");
        json_field(&body, "auth_mode").to_owned()
    };
    let is_linked = async |gw: &Gateway| {
        soon("the gateway is linked", gw, || {
            (mode(gw) == "central").then_some(())
        })
        .await;
    };
    is_linked(&gw).await;

    // The file is older than the order by a second at least.
    tokio::time::sleep(Duration::from_millis(1100)).await;
    let console = std::fs::read_to_string(&port_file).expect("the console's port");
    let (status, body) = common::http_headers(
        console.trim().parse().expect("a port"),
        "DELETE",
        "/admin/central/token",
        &[
            ("Authorization", &format!("Bearer {CONSOLE}")),
            ("X-Baylee-Admin", "ada"),
        ],
    );
    assert_eq!(status, 204, "{body}");
    assert_eq!(mode(&gw), "guests");
    assert!(gw.stop());
    gw.restart();
    // The file is read as soon as the gateway runs.
    tokio::time::sleep(Duration::from_secs(4)).await;
    assert_eq!(mode(&gw), "guests", "{}", gw.logs());

    write();
    is_linked(&gw).await;
}

/// A running ranked match goes on under a supervisor, and is played on and
/// scored: its own agent is ordered the engine, and that it then has no room
/// left does not read as an agent without that engine.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_goes_on_when_its_agent_has_room_for_no_other() {
    use crate::{e2e_ranked, e2e_restart};
    let stub = Stub::serve(Duration::ZERO);
    let (gw, _settings, agent, id, game, _) =
        e2e_ranked::a_ranked_game(&stub, "supervised_goes_on").await;
    let mut gw = e2e_restart::stopped(gw).await;
    agent.abort();
    let run = tempfile::tempdir().expect("a directory");
    for (name, value) in supervised(run.path()) {
        gw.env.push((name.to_owned(), value));
    }
    gw.restart();
    stub.moved_to(gw.port);
    let mut own = over_unix(&socket(run.path()), "/agent/ws").await;
    let Msg::AgentHello(mut one) = hello(&gw) else {
        unreachable!("it says hello");
    };
    one.capacity = 1;
    say(&mut own, Msg::AgentHello(one)).await;
    assert!(matches!(hear(&mut own).await, Msg::AgentWelcome(_)));
    let ordered = tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            if let Msg::StartEngine(start) = hear(&mut own).await {
                return start;
            }
        }
    })
    .await
    .expect("its engine is ordered");
    assert_eq!(ordered.game_id, game);
    let probe = common::engine_ordered(ordered);
    let [mut first, mut second] = e2e_ranked::chairs_again(&gw, &stub, id, &game).await;
    let asked = e2e_ranked::ready_and_asked(&mut first, &mut second).await;
    e2e_restart::answer(&mut first, &asked, &probe).await;
    // Longer than a match without an engine is kept for.
    tokio::time::sleep(Duration::from_secs(15)).await;
    assert_eq!(stub.ranked_voided(), None, "{}", gw.logs());
    e2e_ranked::one_concedes(&gw, &stub, &mut first).await;
}

/// An update that kept no engine for a running ranked match frees its players
/// at once: no agent but this gateway's own is to come, and that one says what
/// it has.
#[tokio::test(flavor = "multi_thread")]
async fn a_ranked_match_whose_engine_is_gone_is_given_back_when_its_agent_comes() {
    use crate::{e2e_ranked, e2e_restart};
    let stub = Stub::serve(Duration::ZERO);
    let (gw, _settings, agent, _, game, _) =
        e2e_ranked::a_ranked_game(&stub, "supervised_no_engine").await;
    let mut gw = e2e_restart::stopped(gw).await;
    agent.abort();
    let mut older = e2e_restart::older_build();
    older.variant = Variant::StandardLoops;
    e2e_restart::as_if_older_played(&gw, &game, &older);
    let run = tempfile::tempdir().expect("a directory");
    for (name, value) in supervised(run.path()) {
        gw.env.push((name.to_owned(), value));
    }
    gw.restart();
    stub.moved_to(gw.port);
    let mut own = over_unix(&socket(run.path()), "/agent/ws").await;
    say(&mut own, hello(&gw)).await;
    assert!(matches!(hear(&mut own).await, Msg::AgentWelcome(_)));
    e2e_ranked::given_back(&stub, &gw).await;
}
