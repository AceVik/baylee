//! Lab tables (`docs/protocol/chairs.md` §"Lab tables"): only a lab account
//! opens one; a chair is handed to a seat bridge with its deck already in
//! it; a mirror is dealt from the first table's seed with the pilots
//! swapped, and `GET /lab/tables/{id}` tells that seed only once both have
//! ended; a lab table is listed to nobody; its chair also seats a test
//! script (`TEST-`), which an ordinary room's does not.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use baylee_protocol::v1::{self, Envelope};
use common::{
    Socket, WAIT_STEP, http, json_field, login, login_with_id, ranked, spawn_gateway_with,
};
use prost::Message as _;

/// A lab table of two chairs, `house` the house's level and `chair_first`
/// whether the bridge's chair comes first.
fn table(house: &str, chair_first: bool, deck: &str, mirror_of: Option<&str>) -> String {
    let deck = serde_json::json!({"name": "Forests", "cards": [deck]});
    let house = serde_json::json!({"pilot": "house", "level": house, "deck": deck});
    let chair = serde_json::json!({"pilot": "chair", "deck": deck});
    let seats = if chair_first {
        [chair, house]
    } else {
        [house, chair]
    };
    serde_json::json!({
        "format": "standard",
        "tag": "e2e",
        "seats": seats,
        "mirror_of": mirror_of,
        "mirrors": u8::from(mirror_of.is_none()),
    })
    .to_string()
}

fn status(port: u16, token: &str, id: &str) -> serde_json::Value {
    let (code, body) = http(port, "GET", &format!("/lab/tables/{id}"), Some(token), "");
    assert_eq!(code, 200, "{body}");
    serde_json::from_str(&body).expect("json")
}

/// Open the table, hand its one chair to a bridge that says ready, start it,
/// and sit the bridge down: its socket, and its chair.
async fn open_and_start(port: u16, host: &str, body: &str, name: &str) -> (String, Socket, u64) {
    let (code, answer) = http(port, "POST", "/lab/tables", Some(host), body);
    assert_eq!(code, 200, "{answer}");
    let opened: serde_json::Value = serde_json::from_str(&answer).unwrap();
    let id = opened["game_id"].as_str().unwrap().to_owned();
    let seat = opened["chairs"][0].as_u64().expect("one chair");
    let (code, answer) = http(
        port,
        "POST",
        &format!("/lobby/games/{id}/chairs/{seat}/ticket"),
        Some(host),
        "{}",
    );
    assert_eq!(code, 200, "a chair ticket: {answer}");
    let ticket = json_field(&answer, "ticket").to_owned();
    // The bridge brings swamps; the chair already holds the lab's forests.
    let redeem = serde_json::json!({"display_name": name,
        "deck": {"name": "swamps", "cards": ["60 Swamp"]}})
    .to_string();
    let (code, answer) = http(
        port,
        "POST",
        &format!("/lobby/games/{id}/chairs/{seat}/redeem"),
        Some(&ticket),
        &redeem,
    );
    assert_eq!(code, 200, "redeem: {answer}");
    let seat_token = json_field(&answer, "seat_token").to_owned();
    let (code, answer) = http(
        port,
        "POST",
        &format!("/lobby/games/{id}/start"),
        Some(host),
        "",
    );
    assert_eq!(code, 409, "the bridge has not said ready: {answer}");
    let (code, answer) = http(
        port,
        "POST",
        &format!("/lobby/games/{id}/chair/ready"),
        Some(&seat_token),
        "{}",
    );
    assert_eq!(code, 204, "{answer}");
    let (code, answer) = http(
        port,
        "POST",
        &format!("/lobby/games/{id}/start"),
        Some(host),
        "",
    );
    assert_eq!(code, 200, "start: {answer}");
    let mut ws = common::dial_seat(port, &id, &seat_token).await;
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            match common::next_msg(&mut ws).await {
                Some(v1::envelope::Msg::GameStatic(_)) => {
                    let ready = Envelope {
                        msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
                    };
                    common::send(&mut ws, &ready).await;
                }
                Some(v1::envelope::Msg::Curtain(_)) => break,
                Some(_) => {}
                None => panic!("the socket closed before play"),
            }
        }
    })
    .await
    .expect("the table opened");
    (id, ws, seat)
}

async fn concede(ws: &mut Socket) {
    use futures_util::SinkExt as _;
    let concede = Envelope {
        msg: Some(v1::envelope::Msg::PlayerAction(v1::PlayerActionMsg {
            game_id: String::new(),
            seat_token: String::new(),
            action: baylee_core::wire::encode(&baylee_engine::choice::PlayerAction::Concede),
        })),
    };
    ws.send(tokio_tungstenite::tungstenite::Message::Binary(
        concede.encode_to_vec().into(),
    ))
    .await
    .expect("concede");
}

async fn ended(port: u16, token: &str, id: &str) -> serde_json::Value {
    for _ in 0..common::WAIT_TRIES {
        let now = status(port, token, id);
        if now["state"] == "over" {
            return now;
        }
        assert_ne!(now["state"], "gone", "{now}");
        tokio::time::sleep(WAIT_STEP).await;
    }
    panic!("lab table {id} never ended");
}

#[tokio::test]
async fn a_lab_account_plays_a_mirror_pair_and_reads_one_seed_after_both() {
    let lab = uuid::Uuid::now_v7();
    let gw = spawn_gateway_with("lab-tables", &[("BAYLEE_LAB_ACCOUNTS", lab.to_string())]);
    let port = gw.port;
    let _agent = ranked::provision(&gw).await;
    let host = login_with_id(port, lab, "lab-host", "Lab");
    let stranger = login(port, "stranger", "Stranger");

    let body = table("expert", false, "60 Forest", None);
    let (code, answer) = http(port, "POST", "/lab/tables", Some(&stranger), &body);
    assert_eq!(code, 403, "only a lab account: {answer}");
    let seer = table("seer", false, "60 Forest", None);
    let (code, answer) = http(port, "POST", "/lab/tables", Some(&host), &seer);
    assert_eq!(code, 400, "the seer reads hidden cards: {answer}");
    let house = serde_json::json!({"pilot": "house", "level": "novice",
        "deck": {"name": "Forests", "cards": ["60 Forest"]}});
    let alone = serde_json::json!({"format": "standard", "seats": [house.clone(), house]});
    let (code, answer) = http(port, "POST", "/lab/tables", Some(&host), &alone.to_string());
    assert_eq!(code, 400, "the house alone never begins: {answer}");

    let (first, mut ws, seat) = open_and_start(port, &host, &body, "LLM-lab").await;
    assert_eq!(seat, 1);
    let (code, list) = http(port, "GET", "/lobby/games", Some(&stranger), "");
    assert_eq!(code, 200, "{list}");
    assert!(
        !list.contains(&first),
        "a lab table is listed to nobody: {list}"
    );
    concede(&mut ws).await;
    let one = ended(port, &host, &first).await;
    assert_eq!(one["winners"], serde_json::json!([0]), "{one}");
    assert!(
        one.get("seed").is_none(),
        "the seed waits for the declared mirror: {one}"
    );

    let other_deck = table("expert", true, "61 Forest", Some(&first));
    let (code, answer) = http(port, "POST", "/lab/tables", Some(&host), &other_deck);
    assert_eq!(code, 409, "a mirror keeps the decks: {answer}");

    let swapped = table("expert", true, "60 Forest", Some(&first));
    let (mirror, mut ws, seat) = open_and_start(port, &host, &swapped, "TEST-lab").await;
    assert_eq!(seat, 0, "the pilots swapped chairs");
    let (code, answer) = http(port, "POST", "/lab/tables", Some(&host), &swapped);
    assert_eq!(code, 409, "one mirror was declared: {answer}");
    let waiting = status(port, &host, &first);
    assert!(
        waiting.get("seed").is_none(),
        "the first table's seed waits for its mirror: {waiting}"
    );
    concede(&mut ws).await;
    let two = ended(port, &host, &mirror).await;
    assert_eq!(two["winners"], serde_json::json!([1]), "{two}");
    let one = status(port, &host, &first);
    assert!(one["seed"].is_string(), "{one}");
    assert_eq!(one["seed"], two["seed"], "one deal: {one} {two}");
    let again = table("expert", false, "60 Forest", Some(&mirror));
    let (code, answer) = http(port, "POST", "/lab/tables", Some(&host), &again);
    assert_eq!(code, 409, "no mirror of a mirror: {answer}");
}
