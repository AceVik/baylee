//! An administrator closes a table that is not being played: a waiting room
//! and a draft (`docs/protocol/administration.md` §"Closing a waiting
//! table").

use crate::common::{self, http, json_field};
use crate::e2e_manage::{ADMIN, COLLEAGUE, House, NO_GAME, PLAYER, SPECTATOR};
use crate::stub_central::linked;
use serde_json::{Value, json};

const PASSWORD: &str = "a-room-password-nobody-reads";

/// A waiting room of `player`'s with a password and one chair free: its id.
fn room(house: &House, player: &str) -> String {
    let body = json!({
        "mode": "open", "seats": 2, "deck_id": house.deck(player),
        "name": "Evening", "password": PASSWORD,
    });
    let (status, body) = http(
        house.port(),
        "POST",
        "/lobby/games",
        Some(player),
        &body.to_string(),
    );
    assert_eq!(status, 200, "a room: {body}");
    json_field(&body, "game_id").to_owned()
}

/// The reading the page's list is made of answers everybody for a second.
const READING: std::time::Duration = std::time::Duration::from_millis(1100);

/// The table `id` in the administrator's list, and what they may do there.
fn shown(house: &House, admin: &str, id: &str) -> Option<(Value, Value)> {
    let live = house.read(admin, "/manage/live");
    let of = |list: &str| {
        let rows = live[list].as_array().expect("a list");
        rows.iter().find(|row| row["id"] == id).cloned()
    };
    Some((of("tables")?, of("acts")?))
}

/// The list of tables as `player` reads it.
fn listing(house: &House, player: &str) -> Value {
    let (status, body) = http(house.port(), "GET", "/lobby/games", Some(player), "");
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).expect("json")
}

fn draft(house: &House, player: &str, body: &Value) -> Value {
    let (status, body) = http(
        house.port(),
        "POST",
        "/lobby/draft",
        Some(player),
        &body.to_string(),
    );
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).expect("json")
}

fn opened(house: &House, player: &str, password: &str) -> String {
    let body = json!({"Create": {
        "name": "Friday", "seats": 2, "password": password,
        "source": {"Cube": {"cards": ["90 Forest"]}},
    }});
    let draft = draft(house, player, &body);
    draft["current"]["room"]["id"]
        .as_str()
        .expect("an id")
        .to_owned()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_waiting_room_is_closed_and_everybody_in_it_told_why() {
    let house = House::new("manage_waiting");
    let port = house.port();
    let host = linked(&house.gw, &house.stub, PLAYER);
    let guest = linked(&house.gw, &house.stub, SPECTATOR);
    let other = linked(&house.gw, &house.stub, COLLEAGUE);
    let admin = house.admin();
    let id = room(&house, &host);
    let join = json!({"deck_id": house.deck(&guest), "password": PASSWORD}).to_string();
    let path = format!("/lobby/games/{id}/join");
    let (status, body) = http(port, "POST", &path, Some(&guest), &join);
    assert_eq!(status, 200, "{body}");

    let (table, acts) = shown(&house, &admin, &id).expect("the room is listed");
    assert_eq!(table["state"], "waiting");
    assert_eq!(table["kind"], "room");
    assert_eq!(table["name"], "Evening");
    assert_eq!(table["locked"], true);
    assert!(table["host"].is_string(), "{table}");
    assert!(table["seats"][1]["player"].is_string(), "{table}");
    let (_, live) = house.get(Some(&admin), "/manage/live");
    assert!(!live.contains(PASSWORD), "only that there is a password");
    assert_eq!(acts["close"], Value::Null);
    assert_eq!(acts["watch"], "not_playing", "there is nothing to watch");

    // Who may not, and what is not there.
    let word = |key, game: &str| house.close_token(key, game);
    let order = |bearer: &str, token: &str| {
        let body = json!({"token": token, "reason": "x"}).to_string();
        let path = format!("/manage/games/{id}/close");
        http(port, "POST", &path, Some(bearer), &body).0
    };
    assert_eq!(order(&host, &word(ADMIN, &id)), 401, "a player's session");
    assert_eq!(order(&admin, &word(ADMIN, NO_GAME)), 403, "another table's");
    assert_eq!(order(&admin, &word(COLLEAGUE, &id)), 403, "somebody else's");
    assert_eq!(house.end(&admin, NO_GAME, ADMIN, "x").0, 404);
    let unmoved = listing(&house, &guest);
    assert_eq!(
        unmoved["games"][0]["id"], id,
        "refused orders close nothing"
    );
    assert_eq!(unmoved["closed"], Value::Null);

    assert_eq!(house.end(&admin, &id, ADMIN, "maintenance").0, 202);
    let told = json!([{"id": id, "name": "Evening", "reason": "maintenance"}]);
    for (player, closed) in [(&host, &told), (&guest, &told), (&other, &Value::Null)] {
        let list = listing(&house, player);
        assert_eq!(list["games"], json!([]), "it is in nobody's list");
        assert_eq!(&list["closed"], closed, "and who sat there reads why");
    }
    tokio::time::sleep(READING).await;
    assert!(shown(&house, &admin, &id).is_none(), "nor in the page's");

    // It is over for everybody: nobody starts it, joins it or closes it twice,
    // and who sat there may sit down elsewhere.
    let start = format!("/lobby/games/{id}/start");
    assert_eq!(http(port, "POST", &start, Some(&host), "").0, 404);
    let join = json!({"deck_id": house.deck(&other), "password": PASSWORD}).to_string();
    assert_eq!(http(port, "POST", &path, Some(&other), &join).0, 404);
    assert_eq!(house.end(&admin, &id, ADMIN, "again").0, 404);
    let next = room(&house, &host);
    assert_ne!(next, id);

    let logs = house.gw.logs();
    let lines: Vec<&str> = logs.lines().filter(|l| l.contains("table.close")).collect();
    let account = house.stub.account(ADMIN).to_string();
    assert_eq!(
        lines.len(),
        1,
        "one line for the one that was closed: {lines:?}"
    );
    assert!(lines[0].contains(&id) && lines[0].contains(&account));
    assert!(!lines[0].contains("maintenance"), "never the reason");
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_sits_at_a_waiting_table_does_not_close_it() {
    let house = House::new("manage_waiting_own");
    let playing = linked(&house.gw, &house.stub, ADMIN);
    let admin = house.admin();
    let ids = [room(&house, &playing), opened(&house, &playing, "")];
    for id in &ids {
        let (_, acts) = shown(&house, &admin, id).expect("listed");
        assert_eq!(acts["close"], "seated");
        assert_eq!(house.end(&admin, id, ADMIN, "mine").0, 409);
    }
    let other = house.stub.sign_in_admin(house.port(), COLLEAGUE, 0);
    for id in &ids {
        assert_eq!(house.end(&other, id, COLLEAGUE, "theirs").0, 202);
    }
}

/// A draft is no game of the lobby until its matches: it is listed and closed
/// all the same, while it waits and after it began, and takes the match its
/// player is in along.
#[tokio::test(flavor = "multi_thread")]
async fn a_draft_is_closed_with_the_match_its_player_is_in() {
    let house = House::new("manage_draft");
    let port = house.port();
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let admin = house.admin();

    let waiting = opened(&house, &player, PASSWORD);
    let (table, acts) = shown(&house, &admin, &waiting).expect("listed");
    assert_eq!(
        (&table["state"], &table["kind"]),
        (&json!("waiting"), &json!("draft"))
    );
    assert_eq!(table["locked"], true);
    assert!(table["seats"][0]["player"].is_string(), "{table}");
    assert_eq!(table["seats"][1]["kind"], "human", "a free chair");
    assert_eq!(acts["close"], Value::Null);
    assert_eq!(house.end(&admin, &waiting, ADMIN, "too many").0, 202);
    let mine = |body: &str| serde_json::from_str::<Value>(body).expect("json")["current"].clone();
    let (_, body) = http(port, "GET", "/lobby/draft", Some(&player), "");
    assert_eq!(mine(&body), Value::Null, "the player is out of it");
    assert_eq!(listing(&house, &player)["closed"][0]["reason"], "too many");

    let id = opened(&house, &player, "");
    draft(&house, &player, &json!({"Start": {"id": id}}));
    for round in 1..=3 {
        for pick in 1..=15 {
            let pick = json!({"Pick": {"round": round, "pick": pick, "index": 0}});
            draft(&house, &player, &json!({"Act": {"id": id, "action": pick}}));
        }
    }
    let forest = baylee_core::generated::index::FOREST;
    let deck = json!({"Submit": {"main": vec![forest; 40]}});
    draft(&house, &player, &json!({"Act": {"id": id, "action": deck}}));
    let table = draft(&house, &player, &json!({"Play": {"id": id, "round": 1}}));
    let game = table["current"]["game_id"]
        .as_str()
        .expect("a match")
        .to_owned();
    let path = format!("/lobby/games/{game}/seat");
    let (status, body) = http(port, "POST", &path, Some(&player), "");
    assert_eq!(status, 200, "{body}");
    let mut seat = common::dial_seat(port, &game, json_field(&body, "seat_token")).await;
    assert!(common::next_msg(&mut seat).await.is_some(), "it is played");

    tokio::time::sleep(READING).await;
    let (table, _) = shown(&house, &admin, &id).expect("listed");
    assert_eq!(table["state"], "drafting");
    assert_eq!(table["seats"][1]["kind"], "ai", "the house drafts there");
    assert_eq!(house.end(&admin, &id, ADMIN, "a rule dispute").0, 202);
    let ended = tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            match common::next_msg(&mut seat).await {
                Some(baylee_protocol::v1::envelope::Msg::GameClosed(closed)) => {
                    break closed.reason;
                }
                Some(_) => {}
                None => panic!("the match ends with its reason"),
            }
        }
    })
    .await
    .expect("the match ends with its draft");
    assert!(ended.contains("a rule dispute"), "{ended}");
    let list = listing(&house, &player);
    assert_eq!(list["closed"][1]["id"], id, "{list}");
    let logs = house.gw.logs();
    let lines: Vec<&str> = logs.lines().filter(|l| l.contains("draft.close")).collect();
    assert_eq!(lines.len(), 2, "one for each draft: {lines:?}");
    assert!(lines[0].contains(&waiting) && lines[1].contains(&id));
}
