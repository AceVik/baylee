//! Several decks for an AI's chair (`docs/protocol/chairs.md` §"Several decks
//! for an AI's chair"): the host names a set, the table reads its names, and
//! the start draws one of it.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;
use crate::e2e_banlists::{id_of, new_list, oracle_of, write_cards};
use crate::e2e_rematch::{concede, opening, rematch_when_over};

use baylee_protocol::{chair_redeem_path, chair_ticket_path};
use common::{attach_agent, http, json_field, login, spawn_gateway, spawn_gateway_with};
use serde_json::{Value, json};

fn deck(port: u16, token: &str, name: &str, cards: &str) -> String {
    let body = json!({ "name": name, "cards": [cards] }).to_string();
    let (status, body) = http(port, "POST", "/decks", Some(token), &body);
    assert_eq!(status, 200, "create deck: {body}");
    json_field(&body, "deck_id").to_string()
}

/// A room of `seats` chairs with its host in chair 0: the room and the
/// host's seat token.
fn room(port: u16, host: &str, seats: usize) -> (String, String) {
    let mine = deck(port, host, "mine", "60 Swamp");
    let create = json!({ "deck_id": mine, "seats": seats, "name": "sets" }).to_string();
    let (status, body) = http(port, "POST", "/lobby/games", Some(host), &create);
    assert_eq!(status, 200, "create room: {body}");
    (
        json_field(&body, "game_id").to_string(),
        json_field(&body, "seat_token").to_string(),
    )
}

fn post(port: u16, token: &str, path: &str, body: &Value) -> (u16, String) {
    http(port, "POST", path, Some(token), &body.to_string())
}

fn give(port: u16, token: &str, game: &str, seat: usize, ids: &[&str]) -> (u16, String) {
    let decks: Vec<Value> = ids.iter().map(|id| json!({ "deck_id": id })).collect();
    let path = format!("/lobby/games/{game}/chairs/{seat}/decks");
    post(port, token, &path, &json!({ "decks": decks }))
}

fn house(port: u16, token: &str, game: &str, seat: usize) {
    let path = format!("/lobby/games/{game}/seats/{seat}");
    let (status, body) = post(port, token, &path, &json!({ "kind": "ai", "ai": "casual" }));
    assert_eq!(status, 200, "{body}");
}

fn read(port: u16, token: &str, path: &str) -> Value {
    let (status, body) = http(port, "GET", path, Some(token), "");
    assert_eq!(status, 200, "{path}: {body}");
    serde_json::from_str(&body).unwrap()
}

/// Chair `seat` of `game` as `viewer`'s listing has it.
fn chair(port: u16, viewer: &str, game: &str, seat: usize) -> Value {
    read(port, viewer, "/lobby/games")["games"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == game)
        .map(|row| row["seats"][seat].clone())
        .expect("the room is listed")
}

/// Who may choose, what may be chosen, and what each reader is told.
#[tokio::test]
#[allow(clippy::too_many_lines)] // one room, each door in turn
async fn a_chairs_decks_are_the_hosts_to_choose_and_the_tables_to_read() {
    let gw = spawn_gateway("chair-decks-doors");
    let port = gw.port;
    let host = login(port, "sethost", "Sethost");
    let guest = login(port, "setguest", "Setguest");
    let stranger = login(port, "setother", "Setother");
    let (game, _) = room(port, &host, 3);
    house(port, &host, &game, 1);
    let elves = deck(port, &host, "Elves", "60 Forest");
    let goblins = deck(port, &host, "Goblins", "60 Mountain");
    let theirs = deck(port, &guest, "Theirs", "60 Plains");
    let join = json!({ "seat": 2, "deck_id": theirs });
    let (status, body) = post(port, &guest, &format!("/lobby/games/{game}/join"), &join);
    assert_eq!(status, 200, "{body}");

    let shelf = read(port, &host, "/decks/shared");
    let template = shelf.as_array().expect("a shelf")[0].clone();
    let shared = template["id"].as_str().unwrap();
    let (status, body) = give(port, &host, &game, 1, &[&elves, shared, &goblins]);
    assert_eq!(status, 200, "{body}");

    // The listing says the names, as one line, to old clients too.
    for viewer in [&host, &guest] {
        let row = chair(port, viewer, &game, 1);
        let line = row["deck"].as_str().unwrap();
        assert!(line.starts_with("Elves / "), "{line}");
        assert_eq!(row["ready"], true);
    }
    // The set itself is for the table. Only a deck a reader may open has its
    // id there.
    let path = format!("/lobby/games/{game}/decks");
    let mine = read(port, &host, &path);
    assert_eq!(mine["max"], 12);
    assert_eq!(mine["chairs"].as_array().unwrap().len(), 1);
    assert_eq!(mine["chairs"][0]["seat"], 1);
    assert_eq!(mine["chairs"][0]["decks"][0]["deck_id"], elves.as_str());
    let told = read(port, &guest, &path);
    let told = &told["chairs"][0]["decks"];
    assert_eq!(
        told[0],
        json!({ "deck_id": null, "format": "freeform", "name": "Elves" })
    );
    assert_eq!(told[1]["deck_id"], shared);
    assert_eq!(told[1]["name"], template["name"]);
    let (status, body) = http(port, "GET", &path, Some(&stranger), "");
    assert_eq!(status, 403, "{body}");
    // Which of the shelf's decks are illegal is for who chooses from it.
    let illegal = |who: &str| read(port, who, &path)["illegal"].as_array().cloned();
    // The two decks every house AI brings have a sideboard, and Commander none.
    let shelf = illegal(&host).expect("a list");
    assert!(!shelf.is_empty(), "the seeded shelf");
    for one in &shelf {
        assert_eq!(one["legality"]["standing"], "illegal", "{one}");
        assert_eq!(
            one["legality"]["problems"][0]["kind"], "sideboard_too_big",
            "{one}"
        );
    }
    assert_eq!(illegal(&guest), Some(Vec::new()));
    // An unknown room says so in words: a gateway without the route has none.
    let missing = "/lobby/games/0190a000-0000-7000-8000-0000000000aa/decks";
    let (status, body) = http(port, "GET", missing, Some(&host), "");
    assert_eq!(status, 404);
    assert!(body.contains("no such game"), "{body}");

    for (who, seat, ids, wanted) in [
        (&guest, 1, vec![theirs.as_str()], 403),
        (&stranger, 1, vec![], 403),
        (&host, 1, vec![elves.as_str(), theirs.as_str()], 403),
        (&host, 1, vec![elves.as_str(), elves.as_str()], 400),
        (&host, 1, vec!["not-an-id"], 404),
        (&host, 1, vec![elves.as_str(); 13], 400),
        (&host, 0, vec![elves.as_str(), goblins.as_str()], 409),
        (&host, 2, vec![elves.as_str(), goblins.as_str()], 409),
        (&host, 7, vec![elves.as_str()], 404),
    ] {
        let (status, body) = give(port, who, &game, seat, &ids);
        assert_eq!(status, wanted, "seat {seat}, {ids:?}: {body}");
    }
    let path = format!("/lobby/games/{game}/chairs/1/decks");
    // Nobody's body is read before it is known whose it is.
    for body in ["{\"decks\":[{},{}", "{\"decks\":7}"] {
        assert_eq!(http(port, "POST", &path, None, body).0, 401, "{body}");
        assert_eq!(http(port, "POST", &path, Some(&host), body).0, 400);
    }
    for body in [
        json!({ "decks": [{}] }),
        json!({ "decks": [{ "deck_id": elves, "submitted_deck": { "name": "x", "cards": [] } }] }),
    ] {
        let (status, said) = post(port, &host, &path, &body);
        assert_eq!(status, 400, "{body}: {said}");
    }
    // Nothing of what was refused stuck.
    assert_eq!(told.as_array().unwrap().len(), 3);
    assert_eq!(
        read(port, &host, &format!("/lobby/games/{game}/decks"))["chairs"][0]["decks"]
            .as_array()
            .unwrap()
            .len(),
        3
    );

    // A deck lent by a private library sits in a set like any other.
    let lent = json!({ "decks": [
        { "submitted_deck": { "name": "Lent", "cards": ["60 Island"] } },
        { "deck_id": goblins },
    ] });
    let (status, body) = post(port, &host, &path, &lent);
    assert_eq!(status, 200, "{body}");
    assert_eq!(chair(port, &host, &game, 1)["deck"], "Lent / Goblins");
    let mine = read(port, &host, &format!("/lobby/games/{game}/decks"));
    assert_eq!(mine["chairs"][0]["decks"][0]["deck_id"], Value::Null);

    // The older question about one deck, and none at all, end the set.
    let one = json!({ "deck_id": goblins });
    let (status, body) = post(port, &host, &format!("/lobby/games/{game}/seats/1"), &one);
    assert_eq!(status, 200, "{body}");
    assert_eq!(chair(port, &host, &game, 1)["deck"], "Goblins");
    assert_eq!(give(port, &host, &game, 1, &[&elves, &goblins]).0, 200);
    assert_eq!(give(port, &host, &game, 1, &[]).0, 200);
    assert_eq!(chair(port, &host, &game, 1)["deck"], "Victory");
}

/// A bridge in the chair is told the names while the room waits and the
/// deck once it was drawn, which is one of the set and stays the same.
#[tokio::test]
async fn a_bridge_learns_its_deck_from_the_start_and_not_before() {
    let gw = spawn_gateway_with("chair-decks-bridge", &[]);
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "bridgehost", "Bridgehost");
    let (game, _) = room(port, &host, 2);
    let elves = deck(port, &host, "Elves", "60 Forest");
    let goblins = deck(port, &host, "Goblins", "60 Mountain");
    assert_eq!(give(port, &host, &game, 1, &[&elves, &goblins]).0, 200);

    let (status, body) = post(port, &host, &chair_ticket_path(&game, 1), &json!({}));
    assert_eq!(status, 200, "{body}");
    let ticket = json_field(&body, "ticket").to_string();
    let bring = json!({
        "display_name": "LLM-test",
        "deck": { "name": "swamps", "cards": ["60 Swamp"] },
    });
    let (status, body) = post(port, &ticket, &chair_redeem_path(&game, 1), &bring);
    assert_eq!(status, 200, "{body}");
    let seat_token = json_field(&body, "seat_token").to_string();

    // Its own deck stays in its bag: the host's set is what it plays.
    let status_path = format!("/lobby/games/{game}/chair");
    let waiting = read(port, &seat_token, &status_path);
    assert_eq!(waiting["state"], "waiting");
    assert_eq!(waiting["deck"]["name"], "Elves / Goblins");
    assert_eq!(waiting["deck"]["cards"], json!([]));

    // The host takes its decks back, and the bridge plays what it brought.
    assert_eq!(give(port, &host, &game, 1, &[]).0, 200);
    assert_eq!(chair(port, &host, &game, 1)["deck"], "swamps");
    let own = read(port, &seat_token, &status_path);
    assert_eq!(own["deck"]["cards"], json!(["60 Swamp"]));

    // A list the host writes is no question about the deck it brought: that
    // is taken back all the same, and the answer names none of its cards.
    let list = new_list(port, &host, "No swamps", "freeform");
    let swamp = oracle_of("Swamp");
    write_cards(port, &host, id_of(&list), &[(swamp, "banned")]);
    let strict = json!({ "list_id": id_of(&list) });
    let list_path = format!("/lobby/games/{game}/list");
    assert_eq!(give(port, &host, &game, 1, &[&elves, &goblins]).0, 200);
    assert_eq!(post(port, &host, &list_path, &strict).0, 200);
    assert_eq!(chair(port, &host, &game, 1)["off_list"], false);
    let (status, body) = give(port, &host, &game, 1, &[]);
    assert_eq!(status, 200, "{body}");
    assert_eq!(chair(port, &host, &game, 1)["off_list"], true);
    assert_eq!(post(port, &host, &list_path, &json!({})).0, 200);
    assert_eq!(give(port, &host, &game, 1, &[&elves, &goblins]).0, 200);

    let ready = format!("/lobby/games/{game}/chair/ready");
    let (status, body) = post(port, &seat_token, &ready, &json!({ "ready": true }));
    assert_eq!(status, 204, "{body}");
    let start = format!("/lobby/games/{game}/start");
    let (status, body) = http(port, "POST", &start, Some(&host), "");
    assert_eq!(status, 200, "{body}");
    let playing = read(port, &seat_token, &status_path);
    assert_eq!(playing["state"], "playing");
    let dealt = (&playing["deck"]["name"], &playing["deck"]["cards"]);
    assert!(
        dealt == (&json!("Elves"), &json!(["60 Forest"]))
            || dealt == (&json!("Goblins"), &json!(["60 Mountain"])),
        "{dealt:?}"
    );
    assert_eq!(
        read(port, &seat_token, &status_path)["deck"],
        playing["deck"]
    );
    // The table still reads the set and not the draw.
    assert_eq!(
        read(port, &host, &format!("/lobby/games/{game}/decks"))["chairs"][0]["decks"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

/// The house's chair keeps its set for the next table, which starts on one
/// press like any rematch against the house.
#[tokio::test]
async fn a_rematch_has_the_set_again() {
    let gw = spawn_gateway("chair-decks-again");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "againhost", "Againhost");
    let (game, seat_token) = room(port, &host, 2);
    house(port, &host, &game, 1);
    let elves = deck(port, &host, "Elves", "60 Forest");
    let goblins = deck(port, &host, "Goblins", "60 Mountain");
    assert_eq!(give(port, &host, &game, 1, &[&elves, &goblins]).0, 200);
    let start = format!("/lobby/games/{game}/start");
    let (status, body) = http(port, "POST", &start, Some(&host), "");
    assert_eq!(status, 200, "{body}");
    let mut ws = common::dial_seat(port, &game, &seat_token).await;
    opening(&mut ws).await;
    concede(&mut ws).await;

    let body = rematch_when_over(port, &host, &game).await;
    let next = json_field(&body, "game_id").to_string();
    assert_ne!(next, game);
    let again = read(port, &host, &format!("/lobby/games/{next}/decks"));
    let names: Vec<_> = again["chairs"][0]["decks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|deck| deck["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Elves", "Goblins"]);
}

/// No engine could be ordered: the table waits with its set as before, says
/// nothing of the draw it made, and starts on the next press. Refused starts
/// are counted, for each account on its own.
#[tokio::test]
async fn a_start_without_an_engine_takes_the_draw_back() {
    let gw = spawn_gateway("chair-decks-undeal");
    let port = gw.port;
    let mut tables = Vec::new();
    for name in ["undealone", "undealtwo"] {
        let host = login(port, name, name);
        let (game, _) = room(port, &host, 3);
        house(port, &host, &game, 1);
        let elves = deck(port, &host, "Elves", "60 Forest");
        let goblins = deck(port, &host, "Goblins", "60 Mountain");
        for seat in [1, 2] {
            assert_eq!(give(port, &host, &game, seat, &[&elves, &goblins]).0, 200);
        }
        let bridge = bridge(port, &host, &game, 2);
        tables.push((host, game, bridge));
    }
    let start = |(host, game, _): &(String, String, String)| {
        let path = format!("/lobby/games/{game}/start");
        http(port, "POST", &path, Some(host), "")
    };
    let (status, body) = start(&tables[0]);
    assert_eq!(status, 503, "{body}");
    let (host, game, bridge) = &tables[0];
    // The one reader of a dealt deck's cards has none to read again.
    let told = read(port, bridge, &format!("/lobby/games/{game}/chair"));
    assert_eq!(told["state"], "waiting");
    assert_eq!(told["deck"]["name"], "Elves / Goblins");
    assert_eq!(told["deck"]["cards"], json!([]), "the draw is told");
    let set = read(port, host, &format!("/lobby/games/{game}/decks"));
    assert_eq!(set["chairs"][0]["decks"].as_array().unwrap().len(), 2);
    let row = chair(port, host, game, 1);
    assert_eq!(
        (&row["deck"], &row["ready"]),
        (&json!("Elves / Goblins"), &json!(true))
    );

    let answers: Vec<u16> = (0..32).map(|_| start(&tables[1]).0).collect();
    assert_eq!(answers[..30], [503; 30]);
    assert_eq!(answers[30..], [429; 2]);

    let _agent = attach_agent(&gw).await;
    let (status, body) = start(&tables[0]);
    assert_eq!(status, 200, "{body}");
    assert_eq!(start(&tables[1]).0, 429);
    // Naming decks is counted as well.
    let (host, game, _) = &tables[1];
    let answers: Vec<u16> = (0..31).map(|_| give(port, host, game, 1, &[]).0).collect();
    assert_eq!((answers[0], answers[30]), (200, 429));
    // And so is a change of the rules, which asks every deck of the table.
    let list = format!("/lobby/games/{game}/list");
    let answers: Vec<u16> = (0..31)
        .map(|n| {
            let format = json!({ "format": if n % 2 == 0 { "modern" } else { "legacy" } });
            post(port, host, &list, &format).0
        })
        .collect();
    assert_eq!((answers[0], answers[29], answers[30]), (200, 200, 429));
}

/// A seat bridge with a deck of its own in chair `seat`, ready: its token.
fn bridge(port: u16, host: &str, game: &str, seat: u32) -> String {
    let (status, body) = post(port, host, &chair_ticket_path(game, seat), &json!({}));
    assert_eq!(status, 200, "{body}");
    let ticket = json_field(&body, "ticket").to_string();
    let bring = json!({
        "display_name": "LLM-test",
        "deck": { "name": "swamps", "cards": ["60 Swamp"] },
    });
    let (status, body) = post(port, &ticket, &chair_redeem_path(game, seat), &bring);
    assert_eq!(status, 200, "{body}");
    let seat_token = json_field(&body, "seat_token").to_string();
    let ready = format!("/lobby/games/{game}/chair/ready");
    let (status, body) = post(port, &seat_token, &ready, &json!({ "ready": true }));
    assert_eq!(status, 204, "{body}");
    seat_token
}

/// Two-Headed Giant with a list: any deck of a chair may meet any of its
/// partner's, so one shared card between the sets refuses the start whatever
/// would be drawn, and sets without one play.
#[tokio::test]
async fn a_giant_team_starts_only_if_no_two_decks_of_its_sets_overlap() {
    let gw = spawn_gateway("chair-decks-giant");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "gianthost", "Gianthost");
    let (game, seat_token) = room(port, &host, 4);
    let modes = json!({"planechase":{"sets":["First2009"]},"five_lands":true});
    let mut offered = modes.clone();
    offered["same_deck"] = json!(true);
    assert_eq!(read(port, &host, "/info")["table_modes"], offered);
    let configure = json!({
        "name": "giants", "chairs": 4,
        "setup": { "two_headed_giant": true, "starting_life": 30, "modes": modes },
    });
    let (status, body) = post(
        port,
        &host,
        &format!("/lobby/games/{game}/configure"),
        &configure,
    );
    assert_eq!(status, 200, "{body}");
    for seat in 0..4 {
        if seat > 0 {
            house(port, &host, &game, seat);
        }
        let side = json!({ "team": seat / 2 + 1 });
        let path = format!("/lobby/games/{game}/seats/{seat}");
        assert_eq!(post(port, &host, &path, &side).0, 200);
    }
    let list = json!({ "name": "open", "format": "freeform" });
    let (status, body) = post(port, &host, "/banlists", &list);
    assert_eq!(status, 200, "{body}");
    let list = json!({ "list_id": json_field(&body, "id") });
    let (status, body) = post(port, &host, &format!("/lobby/games/{game}/list"), &list);
    assert_eq!(status, 200, "{body}");

    let forests = deck(port, &host, "Forests", "60 Forest");
    let islands = deck(port, &host, "Islands", "60 Island");
    let rings = |name: &str| {
        let body = json!({ "name": name, "cards": ["59 Forest", "1 Sol Ring"] }).to_string();
        let (status, body) = http(port, "POST", "/decks", Some(&host), &body);
        assert_eq!(status, 200, "{body}");
        json_field(&body, "deck_id").to_string()
    };
    let (one, other) = (rings("Ring one"), rings("Ring other"));
    // The house's own deck has a sideboard, which this table has none of.
    assert_eq!(give(port, &host, &game, 1, &[&forests, &islands]).0, 200);
    assert_eq!(give(port, &host, &game, 2, &[&forests, &one]).0, 200);
    assert_eq!(give(port, &host, &game, 3, &[&islands, &other]).0, 200);
    let start = format!("/lobby/games/{game}/start");
    let (status, body) = http(port, "POST", &start, Some(&host), "");
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("Two-Headed Giant"), "{body}");
    let warned = chair(port, &host, &game, 2)["deck_warning"].to_string();
    assert!(warned.contains("team_overlap"), "{warned}");

    assert_eq!(give(port, &host, &game, 3, &[&islands, &forests]).0, 200);
    let (status, body) = http(port, "POST", &start, Some(&host), "");
    assert_eq!(status, 200, "{body}");
    let listed = read(port, &host, "/lobby/games");
    let row = listed["games"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == game)
        .unwrap();
    assert_eq!(row["setup"]["modes"], modes);
    let mut ws = common::dial_seat(port, &game, &seat_token).await;
    assert_eq!(opening(&mut ws).await.seats.len(), 4);
    concede(&mut ws).await;
}
