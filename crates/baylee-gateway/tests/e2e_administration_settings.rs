//! What an administrator sets at the gateway from the game client: its limits
//! and switches, and which language models may be seated
//! (`docs/protocol/orders.md` §"More of the administration from the client").
//! Each holds from the next guest, table or report on and after a restart, and
//! what the operator set is not changed from there.

use crate::common::{ask_ticket, http, json_field, json_number};
use crate::e2e_administration::{post, signed};
use crate::e2e_central_barrier::until_the_decks_are_locked;
use crate::e2e_hosted_llm::{Played, SEATHOST_TOKEN, definition, seat_agent, until};
use crate::e2e_manage::{House, PLAYER};
use crate::e2e_social_messages::{Chat, account, register};
use crate::stub_central::linked;
use baylee_client_core::llmseat::keys::MemoryKeys;
use baylee_client_core::manage::asks::Order;
use central_api::wire::{GatewayOrder, OrderName};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

/// A house and an administrator of it who may order as much as a test likes:
/// ten orders a minute are a session's, so every ninth is given by a new one.
pub(crate) struct Desk {
    pub(crate) house: House,
    given: AtomicU8,
}

impl Desk {
    pub(crate) fn new(label: &str, env: &[(&str, String)]) -> Self {
        let mut all = vec![("BAYLEE_ADMIN_ORDERS", "all".to_owned())];
        all.extend(env.iter().cloned());
        Self {
            house: House::with(label, &all),
            given: AtomicU8::new(0),
        }
    }

    pub(crate) fn give(&self, order: &GatewayOrder) -> (u16, String) {
        let key = 40 + self.given.fetch_add(1, Ordering::Relaxed) / 9;
        let (house, port) = (&self.house, self.house.port());
        house.stub.knows(key);
        house.stub.appoint(key);
        let admin = house.stub.sign_in_admin(port, key, 0);
        let order = Order::Own(order.clone());
        let token = house.stub.order_token(port, key, 0, signed(&order));
        post(house, &admin, &order, &token)
    }

    pub(crate) fn limit(&self, limit: &str, to: u32) -> (u16, String) {
        let limit = name(limit);
        self.give(&GatewayOrder::SetLimit { limit, to })
    }

    pub(crate) fn switch(&self, switch: &str, to: &str) -> (u16, String) {
        let (switch, to) = (name(switch), name(to));
        self.give(&GatewayOrder::SetSwitch { switch, to })
    }

    pub(crate) fn settings(&self) -> Value {
        self.house.read(&self.house.admin(), "/manage/settings")
    }

    /// The row called `key` of the `list` in the answer.
    pub(crate) fn row(&self, list: &str, key: &str) -> Value {
        let settings = self.settings();
        let rows = settings[list].as_array().expect("a list");
        let row = rows.iter().find(|row| row["key"] == key);
        row.unwrap_or_else(|| panic!("no {key} in {rows:?}"))
            .clone()
    }

    pub(crate) fn asked(&self, path: &str, player: &str, body: &str) -> (u16, String) {
        http(self.house.port(), "POST", path, Some(player), body)
    }

    /// `player` opens a room with `seats` chairs.
    pub(crate) fn room(&self, player: &str, seats: u8) -> (u16, String) {
        let room = format!("{{\"mode\":\"open\",\"seats\":{seats}}}");
        self.asked("/lobby/games", player, &room)
    }
}

pub(crate) fn name(text: &str) -> OrderName {
    OrderName::new(text).expect("a name")
}

#[test]
fn a_limit_holds_at_once_and_after_a_restart() {
    let mut desk = Desk::new("administration_limits", &[]);
    let guests = desk.row("limits", "guests");
    assert_eq!(guests["value"], 1000);
    assert_eq!(guests["locked"], false);
    assert_eq!(guests["since"], Value::Null, "nobody set it");
    let player = linked(&desk.house.gw, &desk.house.stub, PLAYER);
    let other = desk.house.plays(3);

    // Waiting rooms a player hosts.
    assert_eq!(desk.limit("tables_a_player", 1).0, 204);
    let (status, room) = desk.room(&player, 4);
    assert_eq!(status, 200, "{room}");
    assert_eq!(desk.room(&player, 2).0, 429);
    assert_eq!(desk.room(&other, 2).0, 200, "each has their own");

    // AI players at them.
    assert_eq!(desk.limit("ai_seats_a_player", 1).0, 204);
    let room = json_field(&room, "game_id").to_owned();
    let ai = |seat: u8| {
        let path = format!("/lobby/games/{room}/seats/{seat}");
        desk.asked(&path, &player, r#"{"kind":"ai"}"#)
    };
    assert_eq!(ai(1).0, 200);
    let (status, said) = ai(2);
    assert_eq!(status, 429, "{said}");
    assert_eq!(ai(1).0, 200, "which is one already");

    // Tables in all.
    assert_eq!(desk.limit("tables_a_player", 5).0, 204);
    assert_eq!(desk.limit("tables", 2).0, 204);
    assert_eq!(desk.row("limits", "tables")["now"], 2);
    let (status, said) = desk.room(&player, 2);
    assert_eq!(status, 503, "{said}");
    assert_eq!(desk.limit("tables", 3).0, 204);
    let (status, said) = desk.room(&player, 2);
    assert_eq!(status, 200, "{said}");

    // Guests at once: there are none, and then as many as there may be.
    assert_eq!(desk.limit("guests", 1).0, 204);
    let guest = || http(desk.house.port(), "POST", "/auth/guest", None, "{}").0;
    assert_eq!(guest(), 200);
    assert_eq!(guest(), 503);

    // How long a lost player is waited for: rooms opened from now on.
    assert_eq!(desk.limit("reconnect_secs", 45).0, 204);
    assert_eq!(desk.limit("tables", 9).0, 204);
    let listed = || {
        let (status, room) = desk.room(&player, 2);
        assert_eq!(status, 200, "{room}");
        let list = desk.house.read(&player, "/lobby/games");
        let rows = list["games"].as_array().expect("rooms");
        let id = json_field(&room, "game_id");
        let row = rows.iter().find(|row| row["id"] == id).expect("listed");
        json_number(&row.to_string(), "reconnect_secs")
    };
    assert_eq!(listed(), 45);

    // All of it is there after a restart.
    let before = desk.settings();
    assert!(desk.house.gw.stop());
    desk.house.gw.restart();
    let after = desk.settings();
    let values = |of: &Value| -> Vec<(Value, Value)> {
        let rows = of["limits"].as_array().expect("limits");
        rows.iter()
            .map(|row| (row["value"].clone(), row["since"].clone()))
            .collect()
    };
    assert_eq!(values(&after), values(&before));
    assert_ne!(desk.row("limits", "guests")["since"], Value::Null);
    // Who set it is said by their name here, where this gateway has one.
    let by = desk.row("limits", "guests")["by"].clone();
    assert!(by.as_str().is_some_and(|by| by.contains('#')), "{by}");
    let nobody = "UPDATE setting SET changed_by = gen_random_uuid()::text";
    desk.house.gw.sql(nobody);
    let guests = desk.row("limits", "guests");
    assert_eq!(guests["by"], Value::Null);
    assert_ne!(guests["since"], Value::Null);
}

#[test]
fn what_is_not_to_be_set_is_refused_and_changes_nothing() {
    let given = [
        ("BAYLEE_GUEST_CAP", "5"),
        ("BAYLEE_SOCIAL", "on"),
        ("BAYLEE_ADMIN_WATCH", "off"),
    ];
    let given: Vec<_> = given.map(|(k, v)| (k, v.to_owned())).into();
    let desk = Desk::new("administration_limits_refused", &given);
    let before = desk.settings();
    for (limit, to, status, why) in [
        ("none", 5, 404, "no such limit"),
        ("watch", 1, 404, "what an administrator sees is no limit"),
        ("keep_days", 30, 404, "nor how long messages are held"),
        ("tables", 0, 400, "none is no bound and no end of play"),
        ("tables", 10_001, 400, "more than it may be"),
        ("reconnect_secs", 9, 400, "less than it may be"),
        ("room_grace_secs", 601, 400, "more than it may be"),
        ("guests", 6, 409, "the operator set it"),
        ("guests", 5, 409, "and it stays theirs"),
    ] {
        let (got, said) = desk.limit(limit, to);
        assert_eq!(got, status, "{limit} to {to}: {why}: {said}");
    }
    for (switch, to, status, why) in [
        ("none", "on", 404, "no such switch"),
        ("watch", "on", 404, "what an administrator sees"),
        ("watch_everything", "on", 404, "or sees of hidden cards"),
        ("orders", "all", 404, "or may order"),
        ("card_table", "maybe", 400, "no way to turn it"),
        ("chat", "off", 409, "the operator set it"),
        ("ban_lists", "on", 409, "the operator set it"),
        ("updates", "off", 404, "no supervisor here"),
    ] {
        let (got, said) = desk.switch(switch, to);
        assert_eq!(got, status, "{switch} to {to}: {why}: {said}");
    }
    let still = |of: &Value| (of["limits"].clone(), of["switches"].clone());
    assert_eq!(still(&desk.settings()), still(&before));
    let guests = desk.row("limits", "guests");
    assert_eq!(
        (&guests["value"], &guests["locked"]),
        (&json!(5), &json!(true))
    );
    assert_eq!(desk.house.gw.scalar("SELECT count(*) FROM setting"), 0);
    // Each was proven, so each stands in the audit with how it ended.
    let ended = "SELECT count(*) FROM audit WHERE done = false";
    assert_eq!(desk.house.gw.scalar(ended), 17);
    // The operator's secrets: whether, and never what.
    let operators = &desk.settings()["operators"];
    for row in operators.as_array().expect("a list") {
        assert_eq!(row.as_object().expect("a row").len(), 2, "{row}");
        assert!(row["set"].is_boolean(), "{row}");
    }
}

#[tokio::test]
async fn chat_is_switched_off_and_on_while_people_are_there() {
    let desk = Desk::new("administration_chat", &[]);
    let port = desk.house.port();
    let info = || {
        let (_, info) = http(port, "GET", "/info", None, "");
        serde_json::from_str::<Value>(&info).expect("json")["social"].clone()
    };
    let ann = register(&account(port, "ann", "Ann"));
    let (mut chat, _) = Chat::open(&ann).await;
    assert_ne!(info(), Value::Null);

    assert_eq!(desk.switch("chat", "off").0, 204);
    assert_eq!(chat.closed().await, Some(4004));
    assert_eq!(info(), Value::Null);
    let ticket = || ask_ticket(port, &ann.acct.session, r#"{"socket":"social"}"#).0;
    assert_eq!(ticket(), 403);
    assert_eq!(desk.row("switches", "chat")["on"], false);

    assert_eq!(desk.switch("chat", "on").0, 204);
    assert_ne!(info(), Value::Null);
    let (_chat, _) = Chat::open(&ann).await;
}

/// The two that read something from outside are asked before each reading.
#[test]
fn what_the_gateway_reads_by_itself_is_switched() {
    let nobody = "http://127.0.0.1:9".to_owned();
    let env = [
        ("BAYLEE_CATALOG_UPDATES", String::new()),
        ("BAYLEE_CATALOG_SOURCE", nobody),
        ("BAYLEE_BANLIST_UPDATES", String::new()),
    ];
    let mut desk = Desk::new("administration_readings", &env);
    for switch in ["card_table", "ban_lists"] {
        assert_eq!(desk.row("switches", switch)["on"], true);
        assert_eq!(desk.switch(switch, "off").0, 204);
        assert_eq!(desk.row("switches", switch)["on"], false);
    }
    let server = desk
        .house
        .read(&desk.house.admin(), "/manage/server?hours=1");
    if let Some(table) = server["card_table"].as_object() {
        assert_eq!(table["kept"], false, "and the server's page says so");
    }
    assert!(desk.house.gw.stop());
    desk.house.gw.restart();
    for switch in ["card_table", "ban_lists"] {
        assert_eq!(desk.row("switches", switch)["on"], false);
    }
}

/// One part of the log says more for a while, and a restart ends that too.
#[test]
fn a_part_of_the_log_says_more_for_a_while() {
    let mut desk = Desk::new("administration_log", &[]);
    let raise = |desk: &Desk, part: &str, minutes| {
        let part = name(part);
        desk.give(&GatewayOrder::RaiseLog { part, minutes }).0
    };
    let log = |desk: &Desk| {
        let admin = desk.house.admin();
        desk.house.read(&admin, "/manage/settings")["log"].clone()
    };
    let parts = json!(["gateway", "play", "chat", "central", "models"]);
    assert_eq!(log(&desk), json!({"parts": parts, "raised": null}));
    // What could write out what it carries is no part of it, and Central signs
    // no more than an hour.
    for none in ["sqlx", "rmcp", "tungstenite", "baylee_gateway"] {
        assert_eq!(raise(&desk, none, 15), 404, "{none}");
    }
    assert_eq!(log(&desk)["raised"], Value::Null);
    assert_eq!(raise(&desk, "chat", 60), 204);
    assert_eq!(log(&desk)["raised"]["part"], "chat");
    assert_eq!(raise(&desk, "play", 1), 204, "in place of the other");
    assert_eq!(log(&desk)["raised"]["part"], "play");
    assert!(desk.house.gw.stop());
    desk.house.gw.restart();
    assert_eq!(log(&desk)["raised"], Value::Null);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_is_turned_off_and_on_where_it_runs() {
    let pid = std::process::id();
    let socket = std::env::temp_dir().join(format!("baylee-gw-administration-{pid}.sock"));
    let env = [
        ("BAYLEE_SEATHOST_TOKEN", SEATHOST_TOKEN.to_owned()),
        ("BAYLEE_UNIX_SOCKET", socket.display().to_string()),
    ];
    let desk = Desk::new("administration_models", &env);
    let set = |host: &str, profile: &str, enabled| {
        let (host, profile) = (name(host), name(profile));
        desk.give(&GatewayOrder::SetProfile {
            host,
            profile,
            enabled,
        })
    };
    assert_eq!(set("a", "swift", false).0, 404, "nobody has it yet");
    let agent = seat_agent(
        "a",
        format!("unix:{}", socket.display()),
        None,
        &BTreeMap::from([("swift".to_owned(), definition("Swift", 2, None))]),
        &Arc::new(Played::default()),
        Arc::new(MemoryKeys::default()),
    );
    let running = tokio::spawn(agent.serve());
    let admin = desk.house.admin();
    let model = || desk.house.read(&admin, "/manage/settings")["models"][0].clone();
    until("the model is offered", || model()["profile"] == "swift").await;
    assert_eq!(model()["host"], "a");
    assert_eq!(model()["enabled"], true);
    assert_eq!(set("a", "other", false).0, 404);
    assert_eq!(set("b", "swift", false).0, 404);

    let (status, said) = set("a", "swift", false);
    assert_eq!(status, 204, "{said}");
    until("it is off", || model()["enabled"] == false).await;
    assert_eq!(model()["state"], "disabled");
    let (status, said) = set("a", "swift", true);
    assert_eq!(status, 204, "{said}");
    until("it is on", || model()["enabled"] == true).await;
    running.abort();
}

/// Each task answers at once and says later how it ended; the sums are counted
/// anew only while nothing they were counted from is gone.
#[tokio::test]
async fn the_store_is_tidied_up_one_task_at_a_time() {
    let desk = Desk::new("administration_upkeep", &[]);
    let upkeep = |task: &str| desk.give(&GatewayOrder::Upkeep { task: name(task) });
    assert_eq!(upkeep("none").0, 404);
    assert_eq!(upkeep("vacuum_full").0, 404);
    let admin = desk.house.admin();
    let stand = || desk.house.read(&admin, "/manage/settings")["upkeep"].clone();
    let task = |at: usize| stand()["tasks"][at].clone();
    assert_eq!(task(0)["last"], Value::Null);
    for (at, key) in ["analyse", "vacuum", "tallies"].into_iter().enumerate() {
        let (status, said) = upkeep(key);
        assert_eq!(status, 204, "{key}: {said}");
        until("it is done", || task(at)["last"].is_string()).await;
        assert_eq!(task(at)["key"], key);
        assert_eq!(task(at)["done"], true, "{key}");
        until("the next may begin", || stand()["running"].is_null()).await;
    }

    // A counted game whose record is gone.
    let gw = &desk.house.gw;
    gw.sql("INSERT INTO game_record (game_id, started_at) VALUES ('gone', now())");
    gw.sql("INSERT INTO game_tally (game_id) VALUES ('gone')");
    assert_eq!(task(2)["possible"], false);
    let (status, said) = upkeep("tallies");
    assert_eq!(status, 409, "{said}");
    assert_eq!(gw.scalar("SELECT count(*) FROM game_tally"), 1);

    // A second one while the first is held up by somebody else's lock.
    std::thread::scope(|scope| {
        let held = "BEGIN; LOCK TABLE deck IN ACCESS EXCLUSIVE MODE; \
                    SELECT pg_sleep(8); COMMIT";
        scope.spawn(|| gw.sql(held));
        until_the_decks_are_locked(gw);
        assert_eq!(upkeep("vacuum").0, 204);
        let (status, said) = upkeep("analyse");
        assert_eq!(status, 409, "{said}");
        assert_eq!(stand()["running"]["task"], "vacuum");
    });
    until("the first is done", || stand()["running"].is_null()).await;
    assert_eq!(upkeep("analyse").0, 204);
}
