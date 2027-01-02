//! End-to-end tests for decks with cards this gateway cannot play
//! (`docs/play/deck-format.md` §"Cards nobody can play yet"): such a deck is
//! stored, listed, read and shared like any other, and every way to a game
//! answers `409` naming the deck and every such card, whoever saved the deck
//! and whenever.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use common::{Gateway, attach_agent, http, json_field, login, spawn_gateway};
use serde_json::{Value, json};

fn post(gw: &Gateway, token: &str, path: &str, body: &Value) -> (u16, Value) {
    send(gw, token, "POST", path, body)
}

fn send(gw: &Gateway, token: &str, method: &str, path: &str, body: &Value) -> (u16, Value) {
    let (status, text) = http(gw.port, method, path, Some(token), &body.to_string());
    let value = serde_json::from_str(&text).unwrap_or(Value::String(text));
    (status, value)
}

fn get(gw: &Gateway, token: &str, path: &str) -> Value {
    let (status, text) = http(gw.port, "GET", path, Some(token), "");
    assert_eq!(status, 200, "{path}: {text}");
    serde_json::from_str(&text).unwrap()
}

fn save(gw: &Gateway, token: &str, deck: &Value) -> String {
    let (status, body) = http(gw.port, "POST", "/decks", Some(token), &deck.to_string());
    assert_eq!(status, 200, "save deck: {body}");
    json_field(&body, "deck_id").to_string()
}

fn lands(name: &str) -> Value {
    json!({ "name": name, "cards": ["40 Forest", "20 Swamp"] })
}

/// Sixty cards, two of them no game takes: one nobody will ever write, and
/// one whose definition says less than is printed.
fn waiting(name: &str) -> Value {
    json!({
        "name": name,
        "cards": ["4 Chaos Orb", "36 Forest", "20 Swamp"],
        "sideboard": [format!("1 {}", partial())],
    })
}

fn partial() -> &'static str {
    baylee_cards::all()
        .find(|def| matches!(def.coverage, baylee_cards::dsl::Coverage::Partial(_)))
        .expect("a card that is only partly read")
        .name()
}

/// Asserts the refusal a player and their client read.
fn assert_waiting(door: &str, answer: &(u16, Value), deck: &str) {
    let (status, body) = answer;
    assert_eq!(*status, 409, "{door}: {body}");
    let said = body["error"].as_str().expect("a sentence");
    assert!(
        said.starts_with(&format!("the deck \u{201c}{deck}\u{201d} ")),
        "{door}: {said}"
    );
    let named: Vec<&str> = body["unplayable"]
        .as_array()
        .unwrap_or_else(|| panic!("{door}: no list in {body}"))
        .iter()
        .map(|card| card["name"].as_str().unwrap())
        .collect();
    assert_eq!(named, ["Chaos Orb", partial()], "{door}");
    for name in named {
        assert!(said.contains(name), "{door}: {said}");
    }
}

/// Stored, listed with its count and its standing, and read back word for
/// word: nothing about the deck is lost while its cards are missing.
#[test]
fn a_waiting_deck_is_kept_like_any_other() {
    let gw = spawn_gateway("waiting_kept");
    let token = login(gw.port, "keeper", "keeper");
    let deck = json!({
        "name": "Old School", "format": "commander", "commanders": ["Chaos Orb"],
        "cards": ["1 Chaos Orb", "2 Shahrazad", "97 Plains"],
    });
    let id = save(&gw, &token, &deck);
    let rows = get(&gw, &token, "/decks");
    let row = &rows[0];
    assert_eq!(row["unplayable"], 3, "{row}");
    assert_eq!(row["identity"], "", "its leader is an artifact: {row}");
    assert_eq!(row["leaders"][0]["name"], "Chaos Orb", "{row}");
    assert!(
        !row["leaders"][0]["scryfall_id"]
            .as_str()
            .unwrap()
            .is_empty(),
        "it has a picture: {row}"
    );
    let problems = row["legality"]["problems"].to_string();
    assert!(problems.contains("too_many_copies"), "{problems}");
    assert!(!problems.contains("unknown_card"), "{problems}");
    let stored = get(&gw, &token, &format!("/decks/{id}"));
    assert_eq!(stored["cards"], deck["cards"], "{stored}");
    assert_eq!(stored["commanders"], deck["commanders"], "{stored}");

    // Every later save too, whatever client makes it.
    let (status, body) = send(
        &gw,
        &token,
        "PUT",
        &format!("/decks/{id}"),
        &waiting("Newer"),
    );
    assert!((200..300).contains(&status), "{status} {body}");
}

/// What a client reads before it lets somebody save such a deck here, and the
/// rows it shows them with. The words of `coverage` are the ones clients
/// before 0.6.1 know: to them such a card is a stub, which they hide from a
/// search and keep in a deck.
#[test]
fn the_pool_says_what_no_game_takes() {
    let gw = spawn_gateway("waiting_pool");
    let token = login(gw.port, "reader", "reader");
    let pool = get(&gw, &token, "/pool");
    assert_eq!(pool["keeps_unplayable"], true);
    let cards = pool["cards"].as_array().unwrap();
    assert_eq!(pool["total"], cards.len());
    let named = |name: &str| cards.iter().find(|card| card["english_name"] == name);
    let orb = named("Chaos Orb").expect("Chaos Orb is found");
    assert_eq!(orb["coverage"], "unimplemented");
    assert_eq!(orb["never"], "dexterity");
    assert_eq!(orb["type_line"], "Artifact");
    for field in [
        "index",
        "name",
        "mana_cost",
        "cmc",
        "colors",
        "identity",
        "kinds",
        "stats",
        "oracle_text",
        "commander",
        "basic_land",
        "scryfall_id",
        "oracle_id",
    ] {
        assert!(orb.get(field).is_some(), "a client reads {field}");
    }
    assert!(named("Jeweled Bird").is_none(), "no ante card anywhere");
    let index = orb["index"].as_u64().unwrap();
    let printings = get(&gw, &token, &format!("/printings?card={index}"));
    assert_eq!(printings["english_name"], "Chaos Orb");
    assert_eq!(printings["printings"][0]["scryfall_id"], orb["scryfall_id"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[allow(clippy::too_many_lines)] // every door to a game, one after the other
async fn no_door_to_a_game_takes_a_waiting_deck() {
    let gw = spawn_gateway("waiting_doors");
    let _agent = attach_agent(&gw).await;
    let host = login(gw.port, "waithost", "waithost");
    let guest = login(gw.port, "waitguest", "waitguest");
    let clean = save(&gw, &host, &lands("Clean"));
    let bad = save(&gw, &host, &waiting("Waiting"));
    let guest_clean = save(&gw, &guest, &lands("Guest Clean"));
    let guest_bad = save(&gw, &guest, &waiting("Guest Waiting"));

    let open = |choice: Value| post(&gw, &host, "/lobby/games", &choice);
    assert_waiting(
        "a room",
        &open(json!({"deck_id": bad, "seats": 2})),
        "Waiting",
    );
    assert_waiting(
        "the one-tap game",
        &open(json!({"deck_id": bad, "mode": "ai"})),
        "Waiting",
    );
    assert_waiting(
        "a deck sent along",
        &open(json!({"submitted_deck": waiting("Lent")})),
        "Lent",
    );
    let listing = get(&gw, &guest, "/lobby/games");
    assert!(
        listing["games"].as_array().unwrap().is_empty(),
        "a refusal opened nothing: {listing}"
    );

    let (status, room) = open(json!({"deck_id": clean, "seats": 3}));
    assert_eq!(status, 200, "{room}");
    let room = room["game_id"].as_str().unwrap();
    let at = |path: &str| format!("/lobby/games/{room}/{path}");
    assert_waiting(
        "joining",
        &post(&gw, &guest, &at("join"), &json!({"deck_id": guest_bad})),
        "Guest Waiting",
    );
    let (status, body) = post(&gw, &guest, &at("join"), &json!({"deck_id": guest_clean}));
    assert_eq!(status, 200, "{body}");
    assert_waiting(
        "another deck for one's chair",
        &post(&gw, &guest, &at("seats/1"), &json!({"deck_id": guest_bad})),
        "Guest Waiting",
    );
    assert_waiting(
        "a deck lent to one's chair",
        &post(
            &gw,
            &guest,
            &at("seats/1"),
            &json!({"submitted_deck": waiting("Lent")}),
        ),
        "Lent",
    );
    assert_waiting(
        "a deck for the house",
        &post(
            &gw,
            &host,
            &at("seats/2"),
            &json!({"kind": "ai", "deck_id": bad}),
        ),
        "Waiting",
    );
}

/// The deck of a room that is open is changed from another client. What sat
/// down plays; what was saved since does not sneak in.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_deck_changed_while_its_room_is_open_brings_no_such_card_in() {
    let gw = spawn_gateway("waiting_changed");
    let _agent = attach_agent(&gw).await;
    let host = login(gw.port, "changer", "changer");
    let deck = save(&gw, &host, &lands("Changing"));
    let (status, room) = post(
        &gw,
        &host,
        "/lobby/games",
        &json!({"deck_id": deck, "seats": 2}),
    );
    assert_eq!(status, 200, "{room}");
    let room = room["game_id"].as_str().unwrap().to_owned();
    let (status, body) = send(
        &gw,
        &host,
        "PUT",
        &format!("/decks/{deck}"),
        &waiting("Changing"),
    );
    assert!((200..300).contains(&status), "{status} {body}");
    let chair = format!("/lobby/games/{room}/seats/0");
    assert_waiting(
        "choosing it again",
        &post(&gw, &host, &chair, &json!({"deck_id": deck})),
        "Changing",
    );
    let (status, body) = post(
        &gw,
        &host,
        &format!("/lobby/games/{room}/seats/1"),
        &json!({"kind": "ai"}),
    );
    assert_eq!(status, 200, "{body}");
    let (status, body) = post(
        &gw,
        &host,
        &format!("/lobby/games/{room}/start"),
        &json!({}),
    );
    assert_eq!(status, 200, "the deck that sat down plays: {body}");
}
