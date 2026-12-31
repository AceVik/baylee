//! The deck-builder contract, against a real gateway process.
//!
//! The builder in `baylee-client-core` decides everything locally — what the
//! pool holds, whether a deck is legal, which route a save takes. All of that
//! is only worth anything if the gateway agrees, and none of it is exercised
//! by the duel tests, which start from a deck that is already stored.
//!
//! No agent is attached: nothing here starts a game.

use crate::common;

use common::{http, json_field, json_number, login, spawn_gateway};

/// The pool the deck builder searches, for a signed-in session only (#270):
/// its rows carry the catalog's text, which is Scryfall's data. A guest's
/// session is enough.
#[test]
fn the_card_pool_answers_a_session_and_says_what_the_engine_does_with_each_card() {
    let gateway = spawn_gateway("pool");

    for token in [None, Some("not-a-session")] {
        let (status, body) = http(gateway.port, "GET", "/pool", token, "");
        assert_eq!(status, 401, "{token:?}: {body}");
    }
    let (status, guest) = http(
        gateway.port,
        "POST",
        "/auth/guest",
        None,
        r#"{"display_name":"Casper"}"#,
    );
    assert_eq!(status, 200, "guest: {guest}");
    let (status, body) = http(
        gateway.port,
        "GET",
        "/pool",
        Some(json_field(&guest, "token")),
        "",
    );
    assert_eq!(status, 200, "a guest's session: {body}");

    let token = login(gateway.port, "pooled", "Pooled");
    let (status, body) = http(gateway.port, "GET", "/pool", Some(&token), "");
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("\"cards\":["), "{body}");
    assert!(body.contains("\"pool_hash\""), "{body}");
    assert!(
        body.contains("\"english_name\""),
        "a deck row is written with the English name: {body}"
    );
    // Every row says how far the engine gets with it, or a builder offering a
    // stub would be lying about it.
    assert!(
        body.contains("\"coverage\":\"implemented\""),
        "at least one card is fully implemented: {body}"
    );
    // The pool is the registry, so a card the client can name is in it.
    assert!(body.contains("Baleful Strix"), "{body}");

    let (status, translated) = http(gateway.port, "GET", "/pool?lang=de", Some(&token), "");
    assert_eq!(status, 200, "{translated}");
    assert!(
        translated.contains("\"lang\":\"de\""),
        "the answer says which language it is in: {translated}"
    );
    // Without a catalog there is nothing to translate *to*, and the honest
    // answer is the English row rather than a blank one.
    assert!(translated.contains("Baleful Strix"), "{translated}");
}

/// A deck's whole life: saved, listed, read back, edited, deleted.
#[test]
fn a_deck_survives_a_round_trip_with_its_sideboard() {
    let gateway = spawn_gateway("decks");
    let token = login(gateway.port, "builder", "Builder");

    let body = r#"{"name":"Strixes","cards":["4 Baleful Strix","20 Forest"],
                   "sideboard":["2 Counterspell"],"commander":null}"#;
    let (status, saved) = http(gateway.port, "POST", "/decks", Some(&token), body);
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();

    // The list carries counts, which is what the lobby's deck rows show.
    let (status, list) = http(gateway.port, "GET", "/decks", Some(&token), "");
    assert_eq!(status, 200, "{list}");
    assert!(list.contains("\"cards\":2"), "two lines, not 24: {list}");
    assert!(list.contains("\"sideboard\":1"), "{list}");
    // And, since #254, what a player asks of a deck: how many cards, in
    // which colours. A four-of is four.
    assert!(list.contains("\"copies\":24"), "{list}");
    assert!(list.contains("\"side_copies\":2"), "{list}");
    let identity = json_field(&list, "identity");
    assert!(
        identity.contains('U') && identity.contains('B'),
        "Baleful Strix is blue and black: {list}"
    );
    assert!(list.contains("\"leaders\":[]"), "no commander: {list}");

    // The deck itself comes back row for row — this is what the builder
    // re-opens, and a lost row would be silently dropped on the next save.
    let (status, one) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{one}");
    assert!(one.contains("4 Baleful Strix"), "{one}");
    assert!(one.contains("20 Forest"), "{one}");
    assert!(one.contains("2 Counterspell"), "{one}");

    // Editing overwrites in place: same id, new contents.
    let edited = r#"{"name":"Strixes, again","cards":["4 Baleful Strix"],
                     "sideboard":[],"commander":null}"#;
    let (status, answer) = http(
        gateway.port,
        "PUT",
        &format!("/decks/{id}"),
        Some(&token),
        edited,
    );
    assert_eq!(status, 200, "{answer}");
    let (_, one) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}"),
        Some(&token),
        "",
    );
    assert!(one.contains("Strixes, again"), "{one}");
    assert!(
        !one.contains("Counterspell"),
        "the sideboard went with it: {one}"
    );

    let (status, answer) = http(
        gateway.port,
        "DELETE",
        &format!("/decks/{id}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 204, "{answer}");
    let (status, _) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 404, "and it is really gone");
}

/// #254: a commander deck is listed with its commander, pictured by the
/// printing its own row names, and with the commander's colour identity
/// (CR 903.4) rather than the colours of whatever else the rows hold. This
/// pool has no partner pair `POST /decks` would accept, so the pair's
/// combined identity is `baylee_cards::digest`'s own test.
#[test]
fn the_deck_list_pictures_a_deck_by_its_commander() {
    let pool = baylee_cards::pool::rows();
    let leader = pool
        .iter()
        .find(|c| c.commander && c.identity == "G")
        .expect("this pool has a green commander");
    let stray = pool
        .iter()
        .find(|c| !c.commander && !c.basic_land && c.identity == "R")
        .expect("this pool has a red card");
    let gateway = spawn_gateway("deck_leaders");
    let token = login(gateway.port, "leader", "Leader");
    let body = serde_json::json!({
        "name": "Green",
        "cards": [
            format!("1 {} *F*", leader.english_name),
            format!("3 {}", stray.english_name),
        ],
        "sideboard": [],
        "commanders": [leader.english_name],
    })
    .to_string();
    let (status, saved) = http(gateway.port, "POST", "/decks", Some(&token), &body);
    assert_eq!(status, 200, "{saved}");

    let (status, list) = http(gateway.port, "GET", "/decks", Some(&token), "");
    assert_eq!(status, 200, "{list}");
    let list: serde_json::Value = serde_json::from_str(&list).expect("json");
    let deck = &list[0];
    assert_eq!(deck["format"], "commander", "{deck}");
    assert_eq!(deck["copies"], 4, "{deck}");
    assert_eq!(
        deck["identity"], "G",
        "the commander's, not the red card's: {deck}"
    );
    let leaders = deck["leaders"].as_array().expect("leaders");
    assert_eq!(leaders.len(), 1, "{deck}");
    assert_eq!(leaders[0]["name"], leader.english_name.as_str());
    assert_eq!(leaders[0]["scryfall_id"], leader.scryfall_id, "{deck}");
    assert_eq!(leaders[0]["lang"], "en", "{deck}");
    assert_eq!(leaders[0]["finish"], "Foil", "the row's finish: {deck}");
    assert_eq!(
        leaders[0].get("has_back_image").is_some(),
        leader.has_back_image,
        "the flag is sent when true and left out when false: {deck}"
    );
}

/// What the builder greys the save button for, the gateway refuses. The two
/// lists must agree or a live button would still fail.
#[test]
fn the_gateway_refuses_exactly_what_the_builder_calls_blocking() {
    let gateway = spawn_gateway("legality");
    let token = login(gateway.port, "picky", "Picky");

    for (why, body) in [
        (
            "an unknown card",
            r#"{"name":"D","cards":["1 Not A Real Card"],"sideboard":[],"commander":null}"#,
        ),
        (
            "an empty deck",
            r#"{"name":"D","cards":[],"sideboard":[],"commander":null}"#,
        ),
        (
            "a nameless deck",
            r#"{"name":"","cards":["1 Forest"],"sideboard":[],"commander":null}"#,
        ),
        (
            "an unknown card in the sideboard",
            r#"{"name":"D","cards":["1 Forest"],"sideboard":["1 Not A Real Card"],"commander":null}"#,
        ),
    ] {
        let (status, answer) = http(gateway.port, "POST", "/decks", Some(&token), body);
        assert_eq!(status, 400, "{why}: {answer}");
    }

    // How many copies is the format's question, and a save is never refused
    // for it (`docs/play/banlists-and-formats.md`): a deck is stored and
    // told, and `formats::validate` counts per card over every row and
    // printing.
    for body in [
        r#"{"name":"Mono-forest","cards":["40 Forest"],"sideboard":[],"commander":null}"#,
        r#"{"name":"Split","cards":["2 Baleful Strix","2 Baleful Strix *F*"],"sideboard":[],"commander":null}"#,
        r#"{"name":"Both","cards":["4 Baleful Strix"],"sideboard":["4 Baleful Strix"],"commander":null}"#,
        r#"{"name":"Eight","cards":["4 Baleful Strix","4 Baleful Strix *F*"],"sideboard":[],"commander":null}"#,
        r#"{"name":"Five","cards":["5 Baleful Strix"],"sideboard":[],"commander":null}"#,
    ] {
        let (status, answer) = http(gateway.port, "POST", "/decks", Some(&token), body);
        assert_eq!(status, 200, "{body}: {answer}");
    }
}

/// Decks belong to accounts, and the builder addresses them by id alone.
#[test]
fn another_account_cannot_read_edit_or_delete_a_deck() {
    let gateway = spawn_gateway("deck-owners");
    let mine = login(gateway.port, "mine", "Mine");
    let theirs = login(gateway.port, "theirs", "Theirs");

    let body = r#"{"name":"Mine","cards":["1 Forest"],"sideboard":[],"commander":null}"#;
    let (status, saved) = http(gateway.port, "POST", "/decks", Some(&mine), body);
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();

    for (method, payload) in [("GET", ""), ("PUT", body), ("DELETE", "")] {
        let (status, answer) = http(
            gateway.port,
            method,
            &format!("/decks/{id}"),
            Some(&theirs),
            payload,
        );
        assert_eq!(status, 403, "{method}: {answer}");
    }
    // And an unsigned request never gets that far.
    let (status, _) = http(gateway.port, "GET", &format!("/decks/{id}"), None, "");
    assert_eq!(status, 401);
}

/// A row may name the printing, the language and the finish, and the gateway
/// stores it verbatim — which is what makes the stored form the exported form.
#[test]
fn a_row_keeps_the_printing_its_owner_chose() {
    let gateway = spawn_gateway("printings");
    let token = login(gateway.port, "collector", "Collector");

    let rows = r#"["4 Baleful Strix (2X2) 155 [de] *F*",
                   "1 Counterspell scryfall=11111111-2222-3333-4444-555555555555",
                   "20 Forest *E*"]"#;
    let body = format!(r#"{{"name":"Shiny","cards":{rows},"sideboard":[],"commander":null}}"#);
    let (status, saved) = http(gateway.port, "POST", "/decks", Some(&token), &body);
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();

    let (status, one) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{one}");
    for kept in [
        "4 Baleful Strix (2X2) 155 [de] *F*",
        "1 Counterspell scryfall=11111111-2222-3333-4444-555555555555",
        "20 Forest *E*",
    ] {
        assert!(one.contains(kept), "{kept} was not kept: {one}");
    }
}

/// The row's rules still apply through the extra groups.
#[test]
fn a_printing_does_not_excuse_a_row() {
    let gateway = spawn_gateway("printing-rules");
    let token = login(gateway.port, "sneaky", "Sneaky");

    for (why, row) in [
        ("an unknown card", "1 Not A Real Card [de]"),
        ("a finish this build has never heard of", "1 Forest *Q*"),
        ("a language that is a word", "1 Forest [deutsch]"),
    ] {
        let body = format!(r#"{{"name":"D","cards":["{row}"],"sideboard":[],"commander":null}}"#);
        let (status, answer) = http(gateway.port, "POST", "/decks", Some(&token), &body);
        assert_eq!(status, 400, "{why}: {answer}");
    }
}

/// The printing picker's one request. Without a catalog the gateway still
/// answers with a printing to pick, because a picker that had to handle a
/// 503 would need a second code path for every gateway without a database.
#[test]
fn a_card_always_has_at_least_one_printing_to_choose() {
    let gateway = spawn_gateway("printing-list");
    let token = login(gateway.port, "picker", "Picker");

    // The pool says which card, and carries the identity the picker asks on.
    let (status, pool) = http(gateway.port, "GET", "/pool", Some(&token), "");
    assert_eq!(status, 200, "{pool}");
    assert!(
        pool.contains("\"oracle_id\""),
        "a row names the card behind its printing: {pool}"
    );

    // Asked about a card the pool actually holds. It used to ask about index
    // 1 — fine while the ledger numbered this pool and wrong the moment it
    // numbered the whole corpus, where index 1 is a card nobody implemented.
    let card = pool
        .split("\"index\":")
        .nth(1)
        .and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next())
        .expect("the pool names an index");
    let asked = format!("/printings?card={card}");
    // For a session only, as the pool is (#270): the printings are the
    // catalog's.
    let (status, one) = http(gateway.port, "GET", &asked, None, "");
    assert_eq!(status, 401, "without a session: {one}");
    let (status, one) = http(gateway.port, "GET", &asked, Some(&token), "");
    assert_eq!(status, 200, "{one}");
    assert!(one.contains("\"printings\":["), "{one}");
    assert!(
        one.contains("\"nonfoil\""),
        "every card can be had plain: {one}"
    );
    // No catalog is configured here, so the answer says the list is the
    // registry's own reference rather than everything ever printed.
    assert!(one.contains("\"from_catalog\":false"), "{one}");

    // A card outside the registry is a 404, not an empty list: the picker
    // asked about something this build cannot play.
    let (status, answer) = http(
        gateway.port,
        "GET",
        "/printings?card=999999",
        Some(&token),
        "",
    );
    assert_eq!(status, 404, "{answer}");
}

/// Every change to a deck's cards is a version somebody can go back to.
///
/// The whole of the owner's ask, end to end: save, change, look at what the
/// deck used to be, put it back — and then put the putting-back back, which
/// is the part that says a revert is a change like any other rather than a
/// rewind that erases one.
#[test]
fn a_deck_remembers_every_state_it_has_been_in() {
    let gateway = spawn_gateway("history");
    let token = login(gateway.port, "historian", "Historian");

    let first = r#"{"name":"Strixes","cards":["4 Baleful Strix","20 Forest"],
                    "commander":null,"description":"erster Wurf"}"#;
    let (status, saved) = http(gateway.port, "POST", "/decks", Some(&token), first);
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();

    // A new deck is version 1 with nothing behind it.
    let (status, history) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}/history"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{history}");
    assert!(history.contains("\"version\":1"), "{history}");
    assert!(
        history.contains("\"past\":[]"),
        "nothing to undo yet: {history}"
    );

    // Change the cards.
    let second = r#"{"name":"Strixes","cards":["4 Baleful Strix","4 Counterspell","20 Island"],
                     "commander":null,"summary":"Wald raus, Insel rein"}"#;
    let (status, body) = http(
        gateway.port,
        "PUT",
        &format!("/decks/{id}"),
        Some(&token),
        second,
    );
    assert_eq!(status, 200, "{body}");

    let (status, history) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}/history"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{history}");
    assert!(
        history.contains("\"version\":2"),
        "the deck moved on: {history}"
    );
    assert!(
        history.contains("Wald raus, Insel rein"),
        "the change says what it was: {history}"
    );

    // The old state is readable in full, and it is the one that was replaced.
    let (status, old) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}/versions/1"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{old}");
    assert!(old.contains("20 Forest"), "{old}");
    assert!(
        !old.contains("20 Island"),
        "version 1 never had islands: {old}"
    );
    assert!(old.contains("\"current\":false"), "{old}");

    // And so is the current one, from the deck rather than from the history.
    let (status, now) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}/versions/2"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{now}");
    assert!(now.contains("\"current\":true"), "{now}");
    assert!(now.contains("20 Island"), "{now}");

    // What going back does with all of this is the next test.
}

/// A builder session is one entry in the history, and it is written by the
/// session's first change, not by leaving: however a session ends, what the
/// deck held before it is already kept.
#[test]
fn a_builder_session_keeps_what_it_replaced_before_it_changes_anything() {
    let gateway = spawn_gateway("session_history");
    let token = login(gateway.port, "sessions", "Sessions");
    let save = |cards: &str, versioned: bool| {
        format!(r#"{{"name":"Sessions","cards":[{cards}],"versioned":{versioned}}}"#)
    };
    let (status, saved) = http(
        gateway.port,
        "POST",
        "/decks",
        Some(&token),
        &save(r#""4 Baleful Strix""#, true),
    );
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();
    let put = |body: &str| {
        let (status, answer) = http(
            gateway.port,
            "PUT",
            &format!("/decks/{id}"),
            Some(&token),
            body,
        );
        assert_eq!(status, 200, "{answer}");
        serde_json::from_str::<serde_json::Value>(&answer).expect("json")
    };
    let history = || {
        let (status, history) = http(
            gateway.port,
            "GET",
            &format!("/decks/{id}/history"),
            Some(&token),
            "",
        );
        assert_eq!(status, 200, "{history}");
        serde_json::from_str::<serde_json::Value>(&history).expect("json")
    };
    let kept = |version: u32| {
        let (status, state) = http(
            gateway.port,
            "GET",
            &format!("/decks/{id}/versions/{version}"),
            Some(&token),
            "",
        );
        assert_eq!(status, 200, "{state}");
        let state: serde_json::Value = serde_json::from_str(&state).expect("json");
        state["cards"][0].as_str().unwrap_or_default().to_owned()
    };

    // A save that keeps history and changes nothing keeps nothing, and says
    // so: this is how a rename leaves the next save asking.
    let answer = put(&save(r#""4 Baleful Strix""#, true));
    assert_eq!(answer["archived"], false, "{answer}");

    // The session's first change keeps the state it replaces, at once.
    let answer = put(&save(r#""4 Counterspell""#, true));
    assert_eq!(answer["archived"], true, "{answer}");
    let during = history();
    assert_eq!(during["version"], 2, "{during}");
    assert_eq!(during["past"][0]["version"], 1, "{during}");
    assert_eq!(kept(1), "4 Baleful Strix");

    // Every save after it updates the deck where it stands.
    let answer = put(&save(r#""4 Island""#, false));
    assert_eq!(answer["archived"], false, "{answer}");
    let answer = put(&save(r#""4 Forest""#, false));
    assert_eq!(answer["archived"], false, "{answer}");
    let after = history();
    assert_eq!(after["version"], 2, "one session, one entry: {after}");
    assert_eq!(after["past"].as_array().map(Vec::len), Some(1), "{after}");

    // Nothing left: quit here and nothing has to be committed. The next
    // session keeps what this one ended with.
    let answer = put(&save(r#""4 Mountain""#, true));
    assert_eq!(answer["archived"], true, "{answer}");
    let next = history();
    assert_eq!(next["version"], 3, "{next}");
    assert_eq!(kept(2), "4 Forest");
    assert_eq!(kept(1), "4 Baleful Strix");
}

/// A save is free and each one leaves a state behind, so a deck keeps its last
/// fifty and lets go of the oldest as the next is written.
#[test]
fn a_deck_keeps_its_last_fifty_states_and_no_more() {
    let gateway = spawn_gateway("history_bound");
    let token = login(gateway.port, "bounded", "Bounded");
    let cards = |n: u32| format!("[\"{n} Baleful Strix\",\"20 Island\"]");
    let body = |n: u32| format!(r#"{{"name":"Bounded","cards":{}}}"#, cards(n));
    let (status, saved) = http(gateway.port, "POST", "/decks", Some(&token), &body(1));
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();
    // The first fifty-five saves after the deck was made.
    for n in 2..=56 {
        let (status, saved) = http(
            gateway.port,
            "PUT",
            &format!("/decks/{id}"),
            Some(&token),
            &body(n),
        );
        assert_eq!(status, 200, "{saved}");
    }
    let (status, history) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}/history"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{history}");
    let history: serde_json::Value = serde_json::from_str(&history).expect("json");
    assert_eq!(history["version"], 56, "the numbers go on");
    let past = history["past"].as_array().expect("a list");
    assert_eq!(past.len(), 50);
    assert_eq!(past[0]["version"], 55, "the newest is kept");
    assert_eq!(past[49]["version"], 6, "and the fifty before the deck");

    let version = |n: u32| {
        http(
            gateway.port,
            "GET",
            &format!("/decks/{id}/versions/{n}"),
            Some(&token),
            "",
        )
        .0
    };
    assert_eq!(version(5), 404, "what was let go of is gone");
    assert_eq!(version(6), 200);
}

/// A deck line is as long as a card, its printing and a note can make it, and
/// a deck as long as its lines: every list an account keeps is read whole by
/// `GET /decks`, so neither is left to the transport's limit.
#[test]
fn a_deck_is_only_as_long_as_its_cards() {
    let gateway = spawn_gateway("deck_bytes");
    let token = login(gateway.port, "bytes", "Bytes");
    let save = |cards: &[String]| {
        let body = serde_json::json!({ "name": "Long", "cards": cards }).to_string();
        http(gateway.port, "POST", "/decks", Some(&token), &body)
    };
    let id = "0190a0b0-0000-7000-8000-000000000001";
    let good = format!("1 Forest scryfall={id}");
    let (status, answer) = save(std::slice::from_ref(&good));
    assert_eq!(status, 200, "{answer}");

    // A group said twice: the first of them was never looked at.
    let twice = format!("1 Forest scryfall={id} scryfall=not-a-printing");
    let (status, answer) = save(&[twice]);
    assert_eq!(status, 400, "{answer}");

    let padded = format!("1 Forest{}", " [de]".repeat(1000));
    let (status, answer) = save(&[padded]);
    assert_eq!(status, 400, "{answer}");

    // Lines that each pass and come to more than a deck holds.
    let note = format!("1 Forest # {}", "n".repeat(490));
    let (status, answer) = save(&vec![note; 250]);
    assert_eq!(status, 200, "{answer}");
    let wide = format!("1 Forest # {}", "ü".repeat(490));
    let (status, answer) = save(&vec![wide; 250]);
    assert_eq!(status, 400, "{answer}");
}

/// What a history row holds comes from the deck itself, never from the body:
/// a row can come back through a revert, and a body's lists that skipped
/// `validate_deck` would come back with it.
#[test]
fn a_save_cannot_write_the_history_it_is_replacing() {
    let gateway = spawn_gateway("history_forgery");
    let token = login(gateway.port, "forger", "Forger");
    let (status, saved) = http(
        gateway.port,
        "POST",
        "/decks",
        Some(&token),
        r#"{"name":"Forger","cards":["4 Baleful Strix"]}"#,
    );
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();
    let (status, answer) = http(
        gateway.port,
        "PUT",
        &format!("/decks/{id}"),
        Some(&token),
        r#"{"name":"Forger","cards":["4 Counterspell"],
            "superseded":{"cards":["9999 Not A Card"],"sideboard":[],"commanders":[]}}"#,
    );
    assert!((200..300).contains(&status), "{status}: {answer}");
    let (status, old) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}/versions/1"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{old}");
    assert!(old.contains("4 Baleful Strix"), "{old}");
    assert!(!old.contains("Not A Card"), "{old}");
}

/// Each version says what changed against the one before it (WG-6), in the
/// words the history sheet uses: a finish change is a finish change, not a
/// card out and a card in; and how many cards it holds, counted by copies.
#[test]
fn a_deck_history_says_what_each_save_changed() {
    let gateway = spawn_gateway("history_delta");
    let token = login(gateway.port, "deltas", "Deltas");
    let save = |cards: &str| {
        format!(
            r#"{{"name":"Deltas","cards":[{cards}],"sideboard":["2 Counterspell"],"commander":null}}"#
        )
    };

    let (status, saved) = http(
        gateway.port,
        "POST",
        "/decks",
        Some(&token),
        &save(r#""4 Baleful Strix (2X2) 155","20 Forest""#),
    );
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();
    let saves = [
        // v2: a card added.
        r#""4 Baleful Strix (2X2) 155","20 Forest","4 Counterspell""#,
        // v3: only a finish.
        r#""4 Baleful Strix (2X2) 155 *F*","20 Forest","4 Counterspell""#,
        // v4: only a printing.
        r#""4 Baleful Strix (PLC) 132 *F*","20 Forest","4 Counterspell""#,
    ];
    for cards in saves {
        let (status, body) = http(
            gateway.port,
            "PUT",
            &format!("/decks/{id}"),
            Some(&token),
            &save(cards),
        );
        assert_eq!(status, 200, "{body}");
    }

    let (status, history) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}/history"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{history}");
    let history: serde_json::Value = serde_json::from_str(&history).expect("json");
    let delta = |value: &serde_json::Value| {
        let d = &value["delta"];
        [
            "added", "removed", "count", "printing", "finish", "language", "note",
        ]
        .map(|k| d[k].as_u64().unwrap_or_else(|| panic!("{k} in {value}")))
    };
    // The head (v4) against v3: one printing change, nothing else.
    assert_eq!(history["version"], 4, "{history}");
    assert_eq!(delta(&history), [0, 0, 0, 1, 0, 0, 0], "{history}");
    assert_eq!(history["card_count"]["main"], 28, "{history}");
    assert_eq!(history["card_count"]["side"], 2, "{history}");

    let past = history["past"].as_array().expect("past");
    let versions: Vec<_> = past.iter().map(|v| v["version"].as_i64()).collect();
    assert_eq!(versions, [Some(3), Some(2), Some(1)], "{history}");
    // v3 against v2: only the finish, never four out and four in.
    assert_eq!(delta(&past[0]), [0, 0, 0, 0, 1, 0, 0], "{history}");
    // v2 against v1: four cards added.
    assert_eq!(delta(&past[1]), [4, 0, 0, 0, 0, 0, 0], "{history}");
    assert_eq!(past[1]["card_count"]["main"], 28, "{history}");
    // v1 has nothing before it.
    assert!(past[2]["delta"].is_null(), "{history}");
    assert_eq!(
        past[2]["card_count"]["main"], 24,
        "counts are copies, not rows: {history}"
    );
}

/// Putting an earlier state back is a change like any other.
///
/// Not a rewind: the deck's present is archived exactly as any save archives
/// it, and the old lists become the head one version higher — so a revert
/// can itself be reverted and nothing in the history is ever removed.
#[test]
fn going_back_is_a_change_and_not_an_erasure() {
    let gateway = spawn_gateway("revert");
    let token = login(gateway.port, "reverter", "Reverter");

    let first = r#"{"name":"Strixes","cards":["4 Baleful Strix","20 Forest"],
                    "commander":null,"description":"erster Wurf"}"#;
    let (status, saved) = http(gateway.port, "POST", "/decks", Some(&token), first);
    assert_eq!(status, 200, "{saved}");
    let id = json_field(&saved, "deck_id").to_string();

    let second = r#"{"name":"Strixes","cards":["4 Baleful Strix","4 Counterspell","20 Island"],
                     "commander":null,"summary":"Wald raus, Insel rein"}"#;
    let (status, body) = http(
        gateway.port,
        "PUT",
        &format!("/decks/{id}"),
        Some(&token),
        second,
    );
    assert_eq!(status, 200, "{body}");

    // Go back.
    let (status, reverted) = http(
        gateway.port,
        "POST",
        &format!("/decks/{id}/versions/1/revert"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{reverted}");
    assert!(
        reverted.contains("\"version\":3"),
        "a revert is the next version, not a rewind to the old number: {reverted}"
    );

    let (status, deck) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{deck}");
    assert!(deck.contains("20 Forest"), "the forests are back: {deck}");
    assert!(deck.contains("\"version\":3"), "{deck}");
    assert!(
        deck.contains("erster Wurf"),
        "a revert of the cards left the description alone: {deck}"
    );

    // The state the revert replaced is itself in the history now, so the
    // islands can be brought back. Nothing was erased.
    let (status, again) = http(
        gateway.port,
        "POST",
        &format!("/decks/{id}/versions/2/revert"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{again}");
    let (status, deck) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{deck}");
    assert!(deck.contains("20 Island"), "{deck}");
    assert!(deck.contains("\"version\":4"), "{deck}");

    // The counter-half: saving without touching the cards writes no version.
    let renamed = r#"{"name":"Strixes, second edition",
                      "cards":["4 Baleful Strix","4 Counterspell","20 Island"],
                      "commander":null}"#;
    let (status, body) = http(
        gateway.port,
        "PUT",
        &format!("/decks/{id}"),
        Some(&token),
        renamed,
    );
    assert_eq!(status, 200, "{body}");
    let (status, deck) = http(
        gateway.port,
        "GET",
        &format!("/decks/{id}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{deck}");
    assert!(
        deck.contains("\"version\":4"),
        "a rename is not an edit of the cards: {deck}"
    );
    assert!(deck.contains("second edition"), "{deck}");
}

/// The house decks are there to be played and to be copied.
#[test]
fn the_house_decks_belong_to_nobody_and_anybody_may_take_a_copy() {
    let gateway = spawn_gateway("house");
    let token = login(gateway.port, "copier", "Copier");

    let (status, shared) = http(gateway.port, "GET", "/decks/shared", Some(&token), "");
    assert_eq!(status, 200, "{shared}");
    assert!(shared.contains("\"kind\":\"house\""), "{shared}");
    assert!(shared.contains("Breya, Etherium Shaper"), "{shared}");
    assert!(shared.contains("Kenrith, the Returned King"), "{shared}");
    assert!(shared.contains("Kess, Dissident Mage"), "{shared}");
    assert!(shared.contains("Tayam, Luminous Enigma"), "{shared}");
    // And the five that came from a table rather than from the engine's
    // needs: two of the owner's, three of his friends'.
    assert!(shared.contains("Allytifact"), "{shared}");
    assert!(shared.contains("Victory"), "{shared}");
    assert!(shared.contains("Schwarzrand"), "{shared}");
    assert!(shared.contains("Weltenbaum"), "{shared}");
    assert!(shared.contains("Euro-Highlander"), "{shared}");
    // `cards` in this answer is the number of *rows*, not of cards: a deck
    // stores `"N Card Name"` lines, so a playset is one row. Every house deck
    // is a hundred cards and they run from 97 rows to 100, which is why the
    // assertion below is on a deck that is singleton throughout rather than
    // on a number every one of them shares.
    assert!(shared.contains("\"cards\":100"), "{shared}");
    // The commander is among the rows and named again, bare, beside them —
    // the shape `decks::by_name` can actually resolve.
    assert!(
        shared.contains("\"commanders\":[\"Kenrith, the Returned King\"]"),
        "{shared}"
    );
    // And what the player's own list says about a deck (WG-3b): copies,
    // identity, the commander's picture, what will not play.
    let list: serde_json::Value = serde_json::from_str(&shared).expect("json");
    let kenrith = list
        .as_array()
        .expect("a list")
        .iter()
        .find(|d| d["commanders"][0] == "Kenrith, the Returned King")
        .expect("Kenrith's deck");
    assert!(
        kenrith["copies"].as_u64().is_some_and(|n| n >= 99),
        "a hundred-card deck: {kenrith}"
    );
    assert_eq!(kenrith["identity"], "WUBRG", "{kenrith}");
    assert_eq!(
        kenrith["leaders"][0]["name"], "Kenrith, the Returned King",
        "{kenrith}"
    );
    assert!(kenrith["unplayable"].is_u64(), "{kenrith}");
    assert!(
        kenrith["leaders"][0].get("artist").is_none(),
        "no catalog, no artist: {kenrith}"
    );

    // A player's own list is still their own: the house decks are not in it.
    let (status, mine) = http(gateway.port, "GET", "/decks", Some(&token), "");
    assert_eq!(status, 200, "{mine}");
    assert_eq!(mine.trim(), "[]", "a new account owns no decks: {mine}");

    let id = json_field(&shared, "id").to_string();
    let (status, copied) = http(
        gateway.port,
        "POST",
        &format!("/decks/{id}/copy"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{copied}");
    let copy = json_field(&copied, "deck_id").to_string();

    let (status, deck) = http(
        gateway.port,
        "GET",
        &format!("/decks/{copy}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{deck}");
    assert!(
        deck.contains("\"kind\":\"account\""),
        "a copy is the copier's own deck: {deck}"
    );
    assert!(
        deck.contains(&format!("\"copied_from\":\"{id}\"")),
        "the copy remembers what it came from: {deck}"
    );
    assert!(
        deck.contains("\"copied_version\":1"),
        "and which state of it: {deck}"
    );
    assert!(
        deck.contains("\"version\":1"),
        "its own history starts over: {deck}"
    );

    // And now it is in the player's list, where the original never was.
    let (status, mine) = http(gateway.port, "GET", "/decks", Some(&token), "");
    assert_eq!(status, 200, "{mine}");
    // Against the deck that was copied, not against a number: the listing is
    // ordered by the database and the first house deck is whichever one that
    // is, so a literal here asserts the ordering and calls it a card count.
    let source_cards = json_number(&shared, "cards");
    assert_eq!(
        json_number(&mine, "cards"),
        source_cards,
        "the copy holds what the original held: {mine}"
    );
}

/// A precon the build stopped playing is withdrawn
/// (`docs/play/precons.md`): the listing no longer offers it and a copy of
/// it is refused, while the deck itself stays readable for the copies
/// already taken of it. One that is offered is taken like a house deck.
#[test]
fn a_withdrawn_precon_is_not_offered_and_not_copied() {
    let gateway = spawn_gateway("withdrawn");
    let token = login(gateway.port, "collector", "Collector");
    // Sources and names no real list has: the gateway seeds the precons this
    // build plays at start, and since E02's Sun Empire became one of them
    // (02.12.2026) a real key here broke `deck_by_source`, and a real name
    // would answer the listing for the seeded deck instead of this one.
    let (offered_name, withdrawn_name) = ("Synthetic Offered Precon", "Synthetic Withdrawn Precon");
    for (name, source, offered) in [
        (offered_name, "synthetic/offered-precon", true),
        (withdrawn_name, "synthetic/withdrawn-precon", false),
    ] {
        gateway.sql(&format!(
            "INSERT INTO deck (account_id, kind, name, format, description, cards, \
                               version, updated_at, source, offered) \
             VALUES (NULL, 'preconstructed', '{name}', 'freeform', 'Theme Deck', \
                     ARRAY['1 Sol Ring', '59 Plains'], 1, now(), '{source}', {offered})"
        ));
    }
    let id_of = |source: &str| {
        gateway.text(&format!(
            "SELECT id::text FROM deck WHERE source = '{source}'"
        ))
    };
    let (offered, withdrawn) = (
        id_of("synthetic/offered-precon"),
        id_of("synthetic/withdrawn-precon"),
    );

    let (status, shared) = http(gateway.port, "GET", "/decks/shared", Some(&token), "");
    assert_eq!(status, 200, "{shared}");
    assert!(shared.contains(offered_name), "{shared}");
    assert!(shared.contains("\"kind\":\"preconstructed\""), "{shared}");
    assert!(
        !shared.contains(withdrawn_name),
        "a withdrawn deck is offered: {shared}"
    );

    let (status, refused) = http(
        gateway.port,
        "POST",
        &format!("/decks/{withdrawn}/copy"),
        Some(&token),
        "",
    );
    assert_eq!(status, 410, "{refused}");
    let (status, deck) = http(
        gateway.port,
        "GET",
        &format!("/decks/{withdrawn}"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "a withdrawn deck is still read: {deck}");

    let (status, copied) = http(
        gateway.port,
        "POST",
        &format!("/decks/{offered}/copy"),
        Some(&token),
        "",
    );
    assert_eq!(status, 200, "{copied}");
    let (status, mine) = http(gateway.port, "GET", "/decks", Some(&token), "");
    assert_eq!(status, 200, "{mine}");
    assert!(mine.contains(offered_name), "{mine}");
    assert!(!mine.contains(withdrawn_name), "{mine}");
}

/// Two facts stood behind one refusal, and now the player is told which.
///
/// A name that is no card and a real card this build compiles nothing for
/// were both `unknown card`. That is the one answer that is wrong for the
/// second, and the second is the common case: this build holds 2716 of the
/// ledger's 33 694 cards, so 92 % of the real cards a player might type are
/// real and unavailable. The message sent them hunting a typo they had not
/// made.
///
/// The card is **derived rather than named**. The pool grows, so a
/// hard-coded `Black Lotus` becomes a card this build plays and the test
/// then passes for the wrong reason — it would be asserting about a card in
/// the pool. The first ledger row the pool cannot resolve by *either*
/// spelling is the one asked about, and the failure names it.
///
/// Both halves are asserted. Without the counter-half a gateway that said
/// the new sentence to everybody would pass, which is the same defect with a
/// different word in it.
#[test]
fn a_real_card_this_build_cannot_play_is_not_called_unknown() {
    let gateway = spawn_gateway("unplayable");
    let token = login(gateway.port, "importer", "Importer");

    // A deck row carries a printing, a language and a finish in brackets and
    // parentheses, so a name holding one would be refused for parsing rather
    // than for the pool — a different code path and not the one under test.
    // Two-faced names are left out too: which spellings a row may use is
    // #106's question, and a test that settled it here by accident would be
    // answering it in the wrong ticket.
    let candidates: Vec<&baylee_cards_index::Row> = baylee_cards_index::ROWS
        .iter()
        .filter(|row| {
            !row.name.contains(" // ")
                && row
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '\'' || c == ',')
                && baylee_cards::decks::by_name(row.name).is_none()
        })
        .collect();
    let outside_total = baylee_cards_index::ROWS
        .iter()
        .filter(|row| baylee_cards::decks::by_name(row.name).is_none())
        .count();
    assert!(
        !candidates.is_empty() && candidates.len() * 2 >= outside_total,
        "only {} of {} cards outside the pool are plainly-spelled — the filter is \
         doing the choosing rather than the ledger",
        candidates.len(),
        outside_total
    );
    let outside = candidates[0];

    let body = format!(
        r#"{{"name":"D","cards":["1 {}"],"sideboard":[],"commander":null}}"#,
        outside.name
    );
    let (status, answer) = http(gateway.port, "POST", "/decks", Some(&token), &body);
    assert_eq!(
        status, 400,
        "{} is a real card this build cannot play, and the deck is still \
         refused: {answer}",
        outside.name
    );
    assert!(
        answer.contains("this server cannot play it"),
        "{} is a real card and was called unknown: {answer}",
        outside.name
    );

    let (status, answer) = http(
        gateway.port,
        "POST",
        "/decks",
        Some(&token),
        r#"{"name":"D","cards":["1 Not A Real Card"],"sideboard":[],"commander":null}"#,
    );
    assert_eq!(status, 400, "{answer}");
    assert!(
        answer.contains("unknown card"),
        "a name that is no card at all is still unknown: {answer}"
    );
}

/// A deck row may be written either way the card is printed.
///
/// `data/card-pool.txt` writes 106 of its own names as `A // B`, which is
/// what Scryfall prints and what a deck site exports — and that spelling was
/// refused by the route that stores decks. Asserted through `POST /decks`
/// rather than against `by_name`, because the import path runs the name
/// through `deckrow::parse` first and a row is what a player actually sends.
///
/// The card is derived: the first pool card whose whole name differs from
/// what the pool calls it. Naming one would make this test a statement about
/// that card rather than about the spelling.
#[test]
fn a_deck_row_may_name_a_card_by_either_of_its_printed_spellings() {
    let gateway = spawn_gateway("two-spellings");
    let token = login(gateway.port, "importer2", "Importer");

    let (whole, index) = baylee_cards::generated_names::WHOLE_NAMES
        .iter()
        .copied()
        .find(|(_, index)| baylee_cards::by_index(*index).is_some())
        .expect("the pool holds a card with two faces");
    let front = baylee_cards::by_index(index).expect("compiled").name();
    assert_ne!(
        front, whole,
        "the two spellings differ, or this proves nothing"
    );

    for (why, spelling) in [("the pool's own", front), ("Scryfall's whole", whole)] {
        let body = format!(
            r#"{{"name":"D","cards":["1 {spelling}","20 Forest"],"sideboard":[],"commander":null}}"#
        );
        let (status, answer) = http(gateway.port, "POST", "/decks", Some(&token), &body);
        assert_eq!(
            status, 200,
            "{why} spelling {spelling:?} was refused: {answer}"
        );
    }

    // A name nobody prints is still refused, or the two above would pass on
    // a route that had simply stopped checking.
    let body = format!(
        r#"{{"name":"D","cards":["1 {front} // Not A Real Face","20 Forest"],"sideboard":[],"commander":null}}"#
    );
    let (status, answer) = http(gateway.port, "POST", "/decks", Some(&token), &body);
    assert_eq!(
        status, 400,
        "an invented second face was accepted: {answer}"
    );
}

/// `/pool` carries the whole spelling, so the builder's search box can find
/// what `POST /decks` will accept.
///
/// The two halves were apart: the route took `Agadeem's Awakening // Agadeem,
/// the Undercrypt` and the search box could not find it, which only shows up
/// when somebody uses both. Asserted over the wire rather than against
/// `pool::row`, because the field is `skip_serializing_if` empty and the
/// question is what a client receives.
#[test]
fn the_pool_carries_the_spelling_a_deck_row_may_use() {
    let gateway = spawn_gateway("pool-spellings");
    let token = login(gateway.port, "speller", "Speller");
    let (status, body) = http(gateway.port, "GET", "/pool", Some(&token), "");
    assert_eq!(status, 200, "{body}");

    let (whole, index) = baylee_cards::generated_names::WHOLE_NAMES
        .iter()
        .copied()
        .find(|(_, index)| baylee_cards::by_index(*index).is_some())
        .expect("the pool holds a card with two faces");
    assert!(
        body.contains(&format!("{whole:?}")),
        "{whole} is not in the pool answer"
    );

    // Without a catalog there are no translations, so this spelling is the
    // only thing in the field — which is the point of seeding it off the
    // registry rather than joining it on from an ingest.
    let front = baylee_cards::by_index(index).expect("compiled").name();
    assert!(
        body.contains(&format!("\"alt_names\":[{whole:?}]")),
        "{front} should carry exactly its whole spelling with no catalog"
    );
}

/// `/pool` answers "has a back" and "is double-faced" as two fields.
///
/// They were one bit — `two_faced`, computed as `def.faces.len() > 1` — and
/// it was wrong in both directions: twelve cards were offered a back they do
/// not have, and the count is what this build compiled rather than what the
/// printing shows (#115). The fields are checked against the registry's own
/// tables rather than against a card named here, so the test measures the
/// route and not a fact it restates.
#[test]
fn the_pool_says_which_cards_have_a_back_and_which_are_double_faced() {
    use baylee_cards::sides::{double_faced, has_back_image};

    let gateway = spawn_gateway("pool-sides");
    let token = login(gateway.port, "sider", "Sider");
    let (status, body) = http(gateway.port, "GET", "/pool", Some(&token), "");
    assert_eq!(status, 200, "{body}");
    let rows: serde_json::Value = serde_json::from_str(&body).expect("pool is json");
    let rows = rows["cards"].as_array().expect("cards is a list").clone();
    assert!(rows.len() > 2000, "only {} rows in the pool", rows.len());

    let mut with_back = 0;
    let mut dfc = 0;
    let mut only_dfc = Vec::new();
    for row in &rows {
        let index = baylee_core::ids::CardIndex::new(
            u32::try_from(row["index"].as_u64().expect("an index")).expect("a u32"),
        );
        // `skip_serializing_if` means the field is simply absent when false,
        // which is a `false` the client's `#[serde(default)]` restores.
        let back = row["has_back_image"].as_bool().unwrap_or(false);
        let both = row["double_faced"].as_bool().unwrap_or(false);
        assert_eq!(back, has_back_image(index), "back of {}", row["name"]);
        assert_eq!(both, double_faced(index), "sides of {}", row["name"]);
        with_back += usize::from(back);
        dfc += usize::from(both);
        if both && !back {
            only_dfc.push(row["english_name"].as_str().unwrap_or("?").to_string());
        }
    }
    assert!(
        with_back > 50 && dfc > 50,
        "only {with_back} with a back and {dfc} double-faced — the route is serving neither"
    );
    // The finding the two fields exist for: a meld card is double-faced under
    // CR 712.1 and Scryfall serves no back for it. One field could not have
    // said both, and a test that only counted would pass with them equal.
    assert!(
        !only_dfc.is_empty(),
        "every double-faced card is served a back, so the two fields are one field again"
    );
}
