//! A maintenance an administrator orders from the game client
//! (`docs/protocol/orders.md` §"More of the administration from the client"):
//! no new game starts from its beginning on, it is over by itself, everybody
//! is told, and the games it ends are the ones that count for nothing.

use crate::common::{self, http};
use crate::e2e_administration::listing;
use crate::e2e_administration_settings::Desk;
use crate::e2e_hosted_llm::until;
use crate::e2e_manage::{COLLEAGUE, PLAYER, ranked};
use crate::stub_central::linked;
use central_api::wire::GatewayOrder;
use serde_json::{Value, json};

fn begin(starts_in: u16, minutes: u16, end_games: bool) -> GatewayOrder {
    GatewayOrder::BeginMaintenance {
        starts_in,
        minutes,
        end_games,
    }
}

fn health(desk: &Desk) -> Value {
    let (status, body) = http(desk.house.port(), "GET", "/health", None, "");
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).expect("json")
}

/// What starting a game against the house comes to.
fn start(desk: &Desk, player: &str) -> (u16, Value) {
    let deck = desk.house.deck(player);
    let body = json!({"deck_id": deck, "mode": "ai"}).to_string();
    let (status, body) = desk.asked("/lobby/games", player, &body);
    (status, serde_json::from_str(&body).expect("json"))
}

fn running(desk: &Desk) -> i64 {
    health(desk)["games"]["running"].as_i64().expect("a count")
}

#[tokio::test(flavor = "multi_thread")]
async fn no_game_starts_during_a_maintenance_and_the_running_ones_go_on() {
    let mut desk = Desk::new("administration_maintenance", &[]);
    let _agent = common::attach_agent(&desk.house.gw).await;
    let player = linked(&desk.house.gw, &desk.house.stub, PLAYER);
    let (game, seat) = desk.house.game(&player, "");
    let seat = common::dial_seat(desk.house.port(), &game, &seat).await;
    let (status, said) = desk.give(&GatewayOrder::EndMaintenance {});
    assert_eq!(status, 409, "there is none: {said}");
    assert_eq!(health(&desk)["maintenance"], Value::Null);

    // One that is announced holds nothing yet, and there is one at a time.
    assert_eq!(desk.give(&begin(30, 60, false)).0, 204);
    let other = desk.house.plays(COLLEAGUE);
    let told = listing(&desk.house, &other)["announcements"][0].clone();
    assert_eq!(told["weight"], "maintenance", "{told}");
    assert_eq!(told["words"], "maintenance_keeps", "{told}");
    let planned = desk.settings()["maintenance"].clone();
    assert_eq!(planned["planned"]["begins"], told["starts_at"]);
    assert_eq!(planned["planned"]["ends"], told["until"]);
    assert_eq!(
        (&planned["ends"], &planned["stays"]),
        (&json!(1), &json!(0))
    );
    let (status, said) = desk.give(&begin(0, 5, true));
    assert_eq!(status, 409, "{said}");
    let (status, theirs) = start(&desk, &desk.house.plays(3));
    assert_eq!(status, 200, "{theirs}");

    // Called off, nothing is left of it.
    assert_eq!(desk.give(&GatewayOrder::EndMaintenance {}).0, 204);
    assert_eq!(listing(&desk.house, &other)["announcements"], Value::Null);
    assert_eq!(desk.settings()["maintenance"]["planned"], Value::Null);

    // Under way it holds every start, in words a client knows.
    assert_eq!(desk.give(&begin(0, 60, false)).0, 204);
    let (status, refused) = start(&desk, &other);
    assert_eq!(status, 503, "{refused}");
    assert_eq!(refused["refusal"]["code"], "maintenance", "{refused}");
    let now = health(&desk);
    assert_ne!(now["maintenance"], Value::Null);
    assert_eq!(now["admission"], "unmanaged", "a deploy reads what it did");
    assert_eq!(running(&desk), 2, "the running ones go on");
    // A room is opened all the same, and waits.
    assert_eq!(desk.room(&other, 2).0, 200);

    // So it stands after a restart, which the game came through.
    drop(seat);
    assert!(desk.house.gw.stop());
    desk.house.gw.restart();
    common::central_ready(desk.house.port());
    let _agent = common::attach_agent(&desk.house.gw).await;
    assert_eq!(start(&desk, &desk.house.plays(COLLEAGUE)).0, 503);
    assert_eq!(running(&desk), 2);

    // It is over by itself, also where the gateway was away for it.
    assert!(desk.house.gw.stop());
    let past = "UPDATE setting SET value = regexp_replace(value, '^\\d+ \\d+', '1000 2000') \
                WHERE key = 'maintenance'";
    desk.house.gw.sql(past);
    desk.house.gw.restart();
    common::central_ready(desk.house.port());
    let _agent = common::attach_agent(&desk.house.gw).await;
    until("nothing is on file", || {
        desk.house.gw.scalar("SELECT count(*) FROM setting") == 0
    })
    .await;
    let other = desk.house.plays(COLLEAGUE);
    assert_eq!(listing(&desk.house, &other)["announcements"], Value::Null);
    let (status, body) = start(&desk, &other);
    assert_eq!(status, 200, "{body}");
}

/// A ranked match is neither ended nor void, whatever is ordered.
#[tokio::test(flavor = "multi_thread")]
async fn a_maintenance_ends_only_what_counts_for_nothing() {
    let desk = Desk::new("administration_maintenance_ends", &[]);
    let (_players, match_, _here) = ranked(&desk.house).await;
    let other = desk.house.plays(COLLEAGUE);
    let (game, seat) = desk.house.game(&other, "");
    let _socket = desk.house.at_table(&game, &seat).await;
    let maintenance = &desk.settings()["maintenance"];
    let counts = (&maintenance["ends"], &maintenance["stays"]);
    assert_eq!(counts, (&json!(1), &json!(1)), "said before the order");

    assert_eq!(desk.give(&begin(0, 60, true)).0, 204);
    let told = listing(&desk.house, &other)["announcements"][0].clone();
    assert_eq!(told["words"], "maintenance_ends", "{told}");
    until("the room's game is ended", || running(&desk) == 1).await;
    let admin = desk.house.admin();
    let live = desk.house.read(&admin, "/manage/live");
    assert_eq!(live["tables"].as_array().map(Vec::len), Some(1), "{live}");
    assert_eq!(live["tables"][0]["id"], match_, "the match goes on");
    assert_eq!(desk.house.stub.ranked_voided(), None);
    let closed = format!(
        "SELECT count(*) FROM game_record WHERE game_id = '{game}' AND end_reason = 'closed by an admin'"
    );
    until("its record says why", || desk.house.gw.scalar(&closed) == 1).await;
    // The clock did it: no person's name is on it.
    let line = |logs: String| logs.lines().any(|l| l.contains("game.close"));
    until("the log says so", || line(desk.house.gw.logs())).await;
}

/// Nobody is held off by a maintenance nobody was told of.
#[test]
fn one_that_cannot_be_told_is_not_begun() {
    let desk = Desk::new("administration_maintenance_untold", &[]);
    let full = "INSERT INTO announcement (weight, said, until, created_at, created_by) \
                SELECT 'note', 'x', now() + interval '1 hour', now(), 'x' \
                FROM generate_series(1, 10)";
    desk.house.gw.sql(full);
    let (status, said) = desk.give(&begin(0, 60, false));
    assert_eq!(status, 409, "{said}");
    assert_eq!(health(&desk)["maintenance"], Value::Null);
    assert_eq!(desk.house.gw.scalar("SELECT count(*) FROM setting"), 0);
    let player = desk.house.plays(COLLEAGUE);
    assert_eq!(desk.room(&player, 2).0, 200);
}
