//! End-to-end tests for rooms: a table whose seats are arranged in the open
//! before anyone plays.
//!
//! A room is a lobby game the host configures — how many chairs, which of
//! them are people and which are the AI, how hard each AI plays, and what
//! everyone brings. Every other player at the table sees all of it and sets
//! exactly one thing, the deck they themselves will play.
//!
//! Starting takes two different statements: guests say they are ready,
//! and the host says go. A room used to start
//! itself the moment the last chair had a deck, which meant picking a deck to
//! look at it put you in a game.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use common::{attach_agent, http, json_field, login, spawn_gateway};

/// A deck this account owns, and its id.
fn make_deck(port: u16, token: &str, name: &str) -> String {
    let body = format!("{{\"name\":\"{name}\",\"cards\":[\"40 Forest\",\"20 Swamp\"]}}");
    let (status, body) = http(port, "POST", "/decks", Some(token), &body);
    assert_eq!(status, 200, "create deck: {body}");
    json_field(&body, "deck_id").to_string()
}

/// How many seats the listed room has, and how many of them are ready.
fn seat_counts(body: &str) -> (usize, usize) {
    (
        body.matches("\"seat\":").count(),
        body.matches("\"ready\":true").count(),
    )
}

/// Says this player is ready, and asserts the gateway took it.
fn say_ready(port: u16, token: &str, game_id: &str) {
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/ready"),
        Some(token),
        "{}",
    );
    assert_eq!(status, 200, "ready: {body}");
}

#[tokio::test]
#[allow(clippy::too_many_lines)]
async fn seating_moves_require_consent_and_the_host_decides_positions() {
    use serde_json::{Value, json};
    let gw = spawn_gateway("seating");
    let port = gw.port;
    let host = login(port, "host", "host");
    let a = login(port, "alice", "alice");
    let b = login(port, "bob", "bob");
    let outsider = login(port, "outsider", "outsider");
    let (code, body) = http(port, "POST", "/lobby/games", Some(&host), r#"{"seats":4}"#);
    assert_eq!(code, 200);
    let base = format!("/lobby/games/{}", json_field(&body, "game_id"));
    let post = |token: &str, path: &str, data: Value| {
        let (code, body) = http(
            port,
            "POST",
            &format!("{base}/{path}"),
            Some(token),
            &data.to_string(),
        );
        assert_eq!(code, 200, "{path} {body}");
    };
    let read = |token: &str| {
        let (_, body) = http(port, "GET", "/lobby/games", Some(token), "");
        let v: Value = serde_json::from_str(&body).unwrap();
        v["games"][0].clone()
    };
    post(&a, "join", json!({"deck_id":make_deck(port,&a,"one")}));
    post(&b, "join", json!({"deck_id":make_deck(port,&b,"two")}));
    let act = |who: &str, from: u8, to: u8, action: &str, expected: u16| {
        let revision = read(&host)["places"]["revision"].clone();
        let (code, body) = http(
            port,
            "POST",
            &format!("{base}/seating"),
            Some(who),
            &json!({"revision":revision,"from":from,"to":to,"action":action}).to_string(),
        );
        assert_eq!(code, expected, "{action} {body}");
    };
    assert_eq!(read(&a)["seats"][1]["you"], true);
    assert_eq!(read(&b)["seats"][2]["you"], true);
    act(&a, 1, 3, "choose", 200);
    assert_eq!(read(&a)["seats"][3]["you"], true);
    act(&a, 3, 2, "choose", 200);
    let old = read(&b)["places"]["revision"].clone();
    assert!(read(&outsider).get("places").is_none());
    act(&outsider, 3, 2, "accept", 403);
    act(&host, 3, 2, "accept", 409);
    act(&b, 3, 2, "cancel", 200);
    act(&b, 3, 2, "accept", 409);
    assert_eq!(read(&a)["seats"][3]["you"], true);
    // Two disjoint pairs can negotiate independently. A participant in
    // one request cannot view or answer the other pair's request.
    post(
        &outsider,
        "join",
        json!({"deck_id":make_deck(port,&outsider,"third")}),
    );
    act(&a, 3, 2, "choose", 200);
    assert_eq!(read(&outsider)["places"]["offers"], json!([]));
    act(&outsider, 3, 2, "cancel", 409);
    act(&outsider, 1, 2, "choose", 409);
    act(&outsider, 1, 0, "choose", 200);
    assert_eq!(read(&host)["places"]["offers"].as_array().unwrap().len(), 2);
    assert_eq!(read(&b)["places"]["offers"].as_array().unwrap().len(), 1);
    act(&a, 3, 2, "cancel", 200);
    assert_eq!(read(&host)["places"]["offers"][0]["from"], 1);
    act(&outsider, 1, 0, "cancel", 200);
    let (status, _) = http(port, "POST", &format!("{base}/leave"), Some(&outsider), "");
    assert_eq!(status, 204);
    post(
        &host,
        "configure",
        json!({"name":"test","chairs":4,"setup":{
            "seats":[{},{},{"life":37,"permanents":["Forest"],"counters":[[{"kind":"charge","amount":2}]]},{"life":21}]
        }}),
    );
    post(&host, "seats/2", json!({"team":2}));
    say_ready(port, &a, &base["/lobby/games/".len()..]);
    act(&a, 3, 2, "choose", 200);
    // Neither a late acceptance nor a double-click on the first request
    // can approve the second request between exactly the same seats.
    let (status, _) = http(
        port,
        "POST",
        &format!("{base}/seating"),
        Some(&b),
        &json!({"revision":old,"from":3,"to":2,"action":"accept"}).to_string(),
    );
    assert_eq!(status, 409);
    act(&b, 3, 2, "accept", 200);
    assert_eq!(read(&host)["places"]["offers"][0]["setup"], true);
    assert_eq!(read(&a)["seats"][3]["you"], true);
    act(&b, 3, 2, "follow", 409);
    act(&host, 3, 2, "follow", 200);
    let moved = read(&a);
    assert_eq!(moved["seats"][2]["you"], true);
    assert_eq!(moved["seats"][2]["team"], 2);
    assert_eq!(moved["seats"][2]["deck"], "one");
    assert_eq!(moved["seats"][2]["ready"], false);
    assert_eq!(moved["setup"]["seats"][2]["life"], 21);
    assert_eq!(moved["setup"]["seats"][3]["counters"][0][0]["amount"], 2);
    act(&host, 2, 3, "swap_setup", 200);
    assert_eq!(read(&a)["seats"][2]["you"], true);
    assert_eq!(read(&a)["setup"]["seats"][2]["life"], 37);
    post(&host, "seats/1", json!({"kind":"ai"}));
    act(&a, 2, 1, "choose", 200);
    act(&host, 2, 1, "copy_from", 200);
    let copied = read(&a);
    assert_eq!(copied["seats"][1]["you"], true);
    assert_eq!(copied["setup"]["seats"][1], copied["setup"]["seats"][2]);
    act(&host, 2, 2, "lock", 200);
    act(&a, 1, 2, "choose", 409);
    act(&host, 2, 2, "unlock", 200);
    act(&host, 1, 2, "place", 200);
    act(&host, 1, 2, "keep", 200);
    assert_eq!(read(&a)["seats"][2]["you"], true);
    act(&a, 2, 1, "choose", 409);
    act(&a, 2, 2, "unlock", 409);
    act(&host, 2, 2, "unlock", 200);
    act(&a, 2, 1, "choose", 200);
    act(&host, 2, 1, "copy_to", 200);
    assert_eq!(read(&a)["seats"][1]["you"], true);
    act(&a, 1, 3, "choose", 200);
    let (status, _) = http(port, "POST", &format!("{base}/leave"), Some(&a), "");
    assert_eq!(status, 204);
    assert_eq!(read(&host)["places"]["offers"], json!([]));
    act(&b, 1, 3, "accept", 409);
}

#[tokio::test]
async fn a_room_is_arranged_in_the_open_and_starts_when_the_host_says_so() {
    let gw = spawn_gateway("rooms");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;

    let host = login(port, "host", "host");
    let guest = login(port, "guest", "guest");
    let host_deck = make_deck(port, &host, "host-deck");
    let guest_deck = make_deck(port, &guest, "guest-deck");

    // A three-seat table: the host, and two chairs to arrange.
    let create = format!("{{\"deck_id\":\"{host_deck}\",\"seats\":3,\"name\":\"Kitchen table\"}}");
    let (status, body) = http(port, "POST", "/lobby/games", Some(&host), &create);
    assert_eq!(status, 200, "create room: {body}");
    let game_id = json_field(&body, "game_id").to_string();

    // Everyone can see how it is arranged, before anyone has played anything.
    let (status, listing) = http(port, "GET", "/lobby/games", Some(&guest), "");
    assert_eq!(status, 200);
    assert!(listing.contains("Kitchen table"), "{listing}");
    let (seats, ready) = seat_counts(&listing);
    assert_eq!(seats, 3, "three chairs: {listing}");
    assert_eq!(
        ready, 1,
        "the host with a deck is implicitly ready: {listing}"
    );

    // The host hands the third chair to the AI. Two chairs are ready now, and
    // the table still waits — seat 1 is a person who has not arrived.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/2"),
        Some(&host),
        "{\"kind\":\"ai\",\"ai\":\"sharp\"}",
    );
    assert_eq!(status, 200, "arrange seat 2: {body}");
    assert!(body.contains("\"ai\":\"sharp\""), "{body}");
    let (status, listing) = http(port, "GET", "/lobby/games", Some(&guest), "");
    assert_eq!(status, 200);
    assert!(listing.contains("\"state\":\"waiting\""), "{listing}");

    // The guest takes the free chair. The table is full, and still waiting:
    // sitting down is not the same statement as being ready to play.
    let join = format!("{{\"deck_id\":\"{guest_deck}\"}}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/join"),
        Some(&guest),
        &join,
    );
    assert_eq!(status, 200, "join: {body}");
    assert!(body.contains("\"seat\":1"), "the open chair: {body}");
    assert!(!json_field(&body, "seat_token").is_empty());
    let (_, listing) = http(port, "GET", "/lobby/games", Some(&guest), "");
    assert!(listing.contains("\"state\":\"waiting\""), "{listing}");

    // The host cannot start a room that is not ready, however much they own
    // it.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/start"),
        Some(&host),
        "",
    );
    assert_eq!(status, 409, "nobody has said ready: {body}");

    // The host's Start action is its consent; only guests need Ready.
    // The AI chair is ready as soon as it is configured.
    say_ready(port, &guest, &game_id);
    let (_, listing) = http(port, "GET", "/lobby/games", Some(&guest), "");
    assert!(listing.contains("\"startable\":true"), "{listing}");
    assert!(
        listing.contains("\"state\":\"waiting\""),
        "ready is not the same as started: {listing}"
    );

    // A guest cannot start someone else's room.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/start"),
        Some(&guest),
        "",
    );
    assert_eq!(status, 403, "{body}");

    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/start"),
        Some(&host),
        "",
    );
    assert_eq!(status, 200, "start: {body}");
    let (_, listing) = http(port, "GET", "/lobby/games", Some(&guest), "");
    assert!(listing.contains("\"state\":\"playing\""), "{listing}");
}

#[tokio::test]
async fn a_locked_room_takes_a_password_and_the_listing_never_carries_it() {
    let gw = spawn_gateway("rooms-locked");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;

    let host = login(port, "h5-player", "hostfive");
    let guest = login(port, "g5-player", "guestfive");
    let host_deck = make_deck(port, &host, "hd");
    let guest_deck = make_deck(port, &guest, "gd");

    let create =
        format!("{{\"deck_id\":\"{host_deck}\",\"seats\":2,\"password\":\"kitchen-only\"}}");
    let (status, body) = http(port, "POST", "/lobby/games", Some(&host), &create);
    assert_eq!(status, 200, "{body}");
    let game_id = json_field(&body, "game_id").to_string();

    // The room says it is locked and nothing more than that.
    let (_, listing) = http(port, "GET", "/lobby/games", Some(&guest), "");
    assert!(listing.contains("\"locked\":true"), "{listing}");
    assert!(
        !listing.contains("kitchen-only"),
        "the password is on the listing: {listing}"
    );

    for (password, expected) in [
        (None, 403),
        (Some("kitchen-onl"), 403),
        (Some("kitchen-only"), 200),
    ] {
        let join = match password {
            Some(p) => format!("{{\"deck_id\":\"{guest_deck}\",\"password\":\"{p}\"}}"),
            None => format!("{{\"deck_id\":\"{guest_deck}\"}}"),
        };
        let (status, body) = http(
            port,
            "POST",
            &format!("/lobby/games/{game_id}/join"),
            Some(&guest),
            &join,
        );
        assert_eq!(status, expected, "password {password:?}: {body}");
    }
}

#[tokio::test]
async fn the_room_passes_to_whoever_has_been_there_longest() {
    let gw = spawn_gateway("rooms-host");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;

    let host = login(port, "h6-player", "hostsix");
    let early = login(port, "e6-player", "earlysix");
    let late = login(port, "l6-player", "latesix");
    let decks = [
        make_deck(port, &host, "hd"),
        make_deck(port, &early, "ed"),
        make_deck(port, &late, "ld"),
    ];

    let create = format!("{{\"deck_id\":\"{}\",\"seats\":4}}", decks[0]);
    let (_, body) = http(port, "POST", "/lobby/games", Some(&host), &create);
    let game_id = json_field(&body, "game_id").to_string();

    // The one who arrives first takes the *last* chair, so seat order and
    // arrival order disagree — which is the whole point of the rule.
    let join = format!("{{\"deck_id\":\"{}\",\"seat\":3}}", decks[1]);
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/join"),
        Some(&early),
        &join,
    );
    assert_eq!(status, 200, "{body}");
    let join = format!("{{\"deck_id\":\"{}\",\"seat\":1}}", decks[2]);
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/join"),
        Some(&late),
        &join,
    );
    assert_eq!(status, 200, "{body}");

    // A player cannot take the room, and a chair nobody is in cannot be
    // handed it.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/host"),
        Some(&late),
        "{\"seat\":1}",
    );
    assert_eq!(status, 403, "{body}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/host"),
        Some(&host),
        "{\"seat\":2}",
    );
    assert_eq!(status, 409, "an empty chair: {body}");

    // The host stands up. The room goes to the player who joined first, not
    // to the one in the next chair.
    let (status, _) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/leave"),
        Some(&host),
        "",
    );
    assert_eq!(status, 204);
    let (_, listing) = http(port, "GET", "/lobby/games", Some(&early), "");
    assert!(listing.contains(&game_id), "the room outlives its host");
    assert!(
        listing.contains("\"host\":\"earlysix#"),
        "arrival order, not seat order: {listing}"
    );

    // And the new host can hand it on deliberately.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/host"),
        Some(&early),
        "{\"seat\":1}",
    );
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("\"host\":\"latesix#"), "{body}");

    // Each hand-over has every deck of the table judged anew, so thirty a
    // minute are enough. The one refused above was the first of them.
    let answers: Vec<u16> = (0..30)
        .map(|_| {
            let path = format!("/lobby/games/{game_id}/host");
            http(port, "POST", &path, Some(&late), "{\"seat\":1}").0
        })
        .collect();
    assert_eq!((answers[0], answers[28], answers[29]), (200, 200, 429));
}

#[tokio::test]
async fn only_the_host_arranges_the_table_and_only_a_player_brings_their_own_deck() {
    let gw = spawn_gateway("rooms-authority");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;

    let host = login(port, "h2-player", "hosttwo");
    let guest = login(port, "g2-player", "guesttwo");
    let host_deck = make_deck(port, &host, "hd");
    let guest_deck = make_deck(port, &guest, "gd");

    let create = format!("{{\"deck_id\":\"{host_deck}\",\"seats\":4}}");
    let (status, body) = http(port, "POST", "/lobby/games", Some(&host), &create);
    assert_eq!(status, 200, "{body}");
    let game_id = json_field(&body, "game_id").to_string();

    // A guest who is not even at the table arranges nothing.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/3"),
        Some(&guest),
        "{\"kind\":\"ai\"}",
    );
    assert_eq!(status, 403, "not your seat: {body}");

    // Having sat down, the guest still arranges nothing but their own deck.
    let join = format!("{{\"deck_id\":\"{guest_deck}\",\"seat\":1}}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/join"),
        Some(&guest),
        &join,
    );
    assert_eq!(status, 200, "join seat 1: {body}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/2"),
        Some(&guest),
        "{\"kind\":\"ai\"}",
    );
    assert_eq!(status, 403, "only the host arranges seats: {body}");

    // And the host does not reach into an occupied chair.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/1"),
        Some(&host),
        "{\"kind\":\"ai\"}",
    );
    assert_eq!(status, 409, "someone is sitting there: {body}");

    // A deck that is not yours is not a deck you can seat anywhere.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/1"),
        Some(&guest),
        &format!("{{\"deck_id\":\"{host_deck}\"}}"),
    );
    assert_eq!(status, 403, "not your deck: {body}");

    // An AI difficulty that does not exist is refused rather than defaulted:
    // a table that quietly plays at another level than it advertises is worse
    // than one that says no.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/2"),
        Some(&host),
        "{\"kind\":\"ai\",\"ai\":\"unbeatable\"}",
    );
    assert_eq!(status, 400, "no such AI: {body}");
}

#[tokio::test]
async fn a_guest_leaving_frees_the_chair_and_the_last_player_out_closes_the_room() {
    let gw = spawn_gateway("rooms-leaving");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;

    let host = login(port, "h3-player", "hostthree");
    let guest = login(port, "g3-player", "guestthree");
    let host_deck = make_deck(port, &host, "hd");
    let guest_deck = make_deck(port, &guest, "gd");

    let create = format!("{{\"deck_id\":\"{host_deck}\",\"seats\":3}}");
    let (_, body) = http(port, "POST", "/lobby/games", Some(&host), &create);
    let game_id = json_field(&body, "game_id").to_string();

    let join = format!("{{\"deck_id\":\"{guest_deck}\"}}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/join"),
        Some(&guest),
        &join,
    );
    assert_eq!(status, 200, "{body}");

    let (status, _) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/leave"),
        Some(&guest),
        "",
    );
    assert_eq!(status, 204);
    let (_, listing) = http(port, "GET", "/lobby/games", Some(&host), "");
    let (seats, ready) = seat_counts(&listing);
    assert_eq!(seats, 3, "the chair is still there: {listing}");
    assert_eq!(ready, 1, "only the host remains ready: {listing}");
    assert!(
        listing.contains("\"player\":null"),
        "nothing of the guest is left in it: {listing}"
    );

    // The guest was the only other player, so with them gone the host's own
    // exit leaves nobody to arrange the table — and a room nobody is in is
    // closed rather than advertised.
    let (status, _) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/leave"),
        Some(&host),
        "",
    );
    assert_eq!(status, 204);
    let (_, listing) = http(port, "GET", "/lobby/games", Some(&guest), "");
    assert!(!listing.contains(&game_id), "room is gone: {listing}");
}

#[tokio::test]
async fn a_table_seats_between_two_and_eight() {
    let gw = spawn_gateway("rooms-size");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "h4-player", "hostfour");
    let deck = make_deck(port, &host, "d");

    // The gateway's bound is the engine's: `GamePreset::validate` takes two
    // to eight seats, so a room that the gateway opened must never be one the
    // engine would then refuse to build.
    for (chairs, expected) in [(1, 400), (2, 200), (4, 200), (8, 200), (9, 400)] {
        let create = format!("{{\"deck_id\":\"{deck}\",\"seats\":{chairs}}}");
        let (status, body) = http(port, "POST", "/lobby/games", Some(&host), &create);
        assert_eq!(status, expected, "{chairs} chairs: {body}");
    }
}

#[tokio::test]
async fn sides_are_the_hosts_to_arrange_and_a_table_needs_two_of_them() {
    let gw = spawn_gateway("rooms-teams");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "cap", "captain");
    let guest = login(port, "mate", "shipmate");
    let host_deck = make_deck(port, &host, "host-deck");
    let guest_deck = make_deck(port, &guest, "guest-deck");

    // Three chairs: the host, a guest, and one for the AI. 2v1 — teams do
    // not have to be balanced.
    let create = format!("{{\"deck_id\":\"{host_deck}\",\"seats\":3,\"name\":\"Teams\"}}");
    let (status, body) = http(port, "POST", "/lobby/games", Some(&host), &create);
    assert_eq!(status, 200, "create room: {body}");
    let game_id = json_field(&body, "game_id").to_string();
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/2"),
        Some(&host),
        "{\"kind\":\"ai\",\"team\":2}",
    );
    assert_eq!(status, 200, "the AI chair takes a side: {body}");
    assert!(
        body.contains("\"team\":2"),
        "the listing carries it: {body}"
    );

    let join = format!("{{\"deck_id\":\"{guest_deck}\"}}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/join"),
        Some(&guest),
        &join,
    );
    assert_eq!(status, 200, "join: {body}");

    // A player cannot pick their own side: it is the format, and one that
    // could be changed by the people at the table is not a format.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/1"),
        Some(&guest),
        "{\"team\":2}",
    );
    assert_eq!(status, 403, "only the host arranges sides: {body}");

    for seat in [0, 1] {
        let (status, body) = http(
            port,
            "POST",
            &format!("/lobby/games/{game_id}/seats/{seat}"),
            Some(&host),
            "{\"team\":1}",
        );
        assert_eq!(status, 200, "seat {seat} onto team 1: {body}");
    }

    // Being moved to another side is a change to the game you said yes to,
    // so it takes the ready flag with it — the same rule a swapped deck has.
    say_ready(port, &host, &game_id);
    say_ready(port, &guest, &game_id);
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/1"),
        Some(&host),
        "{\"team\":1}",
    );
    assert_eq!(status, 200, "the same side again: {body}");
    let (_, listing) = http(port, "GET", "/lobby/games", Some(&host), "");
    assert!(
        listing.contains("\"startable\":true"),
        "putting a chair back where it already was changes nothing: {listing}"
    );

    // Everyone on one team is not a game. The lobby refuses it here rather
    // than starting a table the engine would call over at once.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/2"),
        Some(&host),
        "{\"team\":1}",
    );
    assert_eq!(status, 200, "put the AI on team 1 too: {body}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/start"),
        Some(&host),
        "{}",
    );
    assert_eq!(status, 409, "one side is not a game: {body}");

    // Put it back on the other side and the same room starts.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seats/2"),
        Some(&host),
        "{\"team\":2}",
    );
    assert_eq!(status, 200, "back to team 2: {body}");
    say_ready(port, &host, &game_id);
    say_ready(port, &guest, &game_id);
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/start"),
        Some(&host),
        "{}",
    );
    assert_eq!(status, 200, "start: {body}");
}

#[tokio::test]
async fn a_player_who_lost_their_client_is_given_their_seat_back() {
    let gw = spawn_gateway("reseat");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;

    let host = login(port, "back-host", "host");
    let guest = login(port, "back-guest", "guest");
    let stranger = login(port, "back-nobody", "nobody");
    let host_deck = make_deck(port, &host, "host-deck");
    let guest_deck = make_deck(port, &guest, "guest-deck");

    let create = format!("{{\"deck_id\":\"{host_deck}\",\"seats\":2,\"name\":\"Friendly\"}}");
    let (status, body) = http(port, "POST", "/lobby/games", Some(&host), &create);
    assert_eq!(status, 200, "create room: {body}");
    let game_id = json_field(&body, "game_id").to_string();

    let join = format!("{{\"deck_id\":\"{guest_deck}\"}}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/join"),
        Some(&guest),
        &join,
    );
    assert_eq!(status, 200, "join: {body}");
    let first = json_field(&body, "seat_token").to_string();

    // The guest's client dies here. Everything it knew is gone, and asking to
    // join again is refused — which is how a player ended up watching their
    // own table run without them.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/join"),
        Some(&guest),
        &join,
    );
    assert_eq!(status, 409, "already at this table: {body}");

    // Asking for the chair they are already in answers a fresh ticket for the
    // same seat, and no deck is named anywhere in the asking.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seat"),
        Some(&guest),
        "{}",
    );
    assert_eq!(status, 200, "take seat: {body}");
    assert!(body.contains("\"seat\":1"), "the same chair: {body}");
    let second = json_field(&body, "seat_token").to_string();
    assert_ne!(second, first, "a fresh secret, not the old one again");

    // Somebody who is not at this table is not given a chair by asking.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seat"),
        Some(&stranger),
        "{}",
    );
    assert_eq!(status, 403, "not your table: {body}");

    say_ready(port, &host, &game_id);
    say_ready(port, &guest, &game_id);
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/start"),
        Some(&host),
        "",
    );
    assert_eq!(status, 200, "start: {body}");

    // And the whole point: a running game is exactly when this is needed, so
    // it answers there too.
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game_id}/seat"),
        Some(&guest),
        "{}",
    );
    assert_eq!(status, 200, "take seat while playing: {body}");
    let third = json_field(&body, "seat_token").to_string();
    assert_ne!(third, second);

    // The seat's secret is whatever was handed out last. `/cosmetics` is the
    // other route a seat token opens and is plain HTTP, so it is what this
    // asks: the newest ticket is admitted and every older one is not.
    let (status, body) = http(
        port,
        "GET",
        &format!("/games/{game_id}/cosmetics"),
        Some(&third),
        "",
    );
    assert_eq!(status, 200, "the ticket just issued: {body}");
    for stale in [&first, &second] {
        let (status, body) = http(
            port,
            "GET",
            &format!("/games/{game_id}/cosmetics"),
            Some(stale),
            "",
        );
        assert_eq!(status, 401, "a ticket that was replaced: {body}");
    }
}

/// A room that goes by its host's deck is read by another format's rules as
/// soon as it has another host, whichever way it got one: handed over,
/// left, or its account deleted. Each shows in the warning of the last
/// player's deck, which is too small for any of them.
#[tokio::test(flavor = "multi_thread")]
async fn every_change_of_the_host_judges_the_decks_again() {
    let gw = spawn_gateway("rooms_judged");
    let port = gw.port;
    let formats = ["standard", "legacy", "vintage", "pauper"];
    let players = formats.map(|format| {
        let token = login(port, &format!("j-{format}"), format);
        let body = serde_json::json!({ "name": "d", "cards": ["40 Forest"], "format": format });
        let (status, body) = http(port, "POST", "/decks", Some(&token), &body.to_string());
        assert_eq!(status, 200, "create deck: {body}");
        (token, json_field(&body, "deck_id").to_string())
    });
    let create = format!("{{\"deck_id\":\"{}\",\"seats\":4}}", players[0].1);
    let (_, body) = http(port, "POST", "/lobby/games", Some(&players[0].0), &create);
    let game = json_field(&body, "game_id").to_string();
    for (token, deck) in &players[1..] {
        let path = format!("/lobby/games/{game}/join");
        let body = format!("{{\"deck_id\":\"{deck}\"}}");
        let (status, body) = http(port, "POST", &path, Some(token), &body);
        assert_eq!(status, 200, "{body}");
    }
    let last = &players[3].0;
    let warned = |body: &str| {
        let page: serde_json::Value = serde_json::from_str(body).expect("a listing");
        let games = page["games"].as_array().expect("games").clone();
        let row = games.into_iter().find(|row| row["id"] == *game);
        row.expect("listed")["seats"][3]["deck_warning"]["format"].clone()
    };
    let listed = || warned(&http(port, "GET", "/lobby/games", Some(last), "").1);
    let soon = async |format: &str| {
        for _ in 0..100 {
            if listed() == format {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        panic!("{format}: {}", listed());
    };
    assert_eq!(listed(), "standard");

    let path = format!("/lobby/games/{game}/host");
    let (status, body) = http(port, "POST", &path, Some(&players[0].0), "{\"seat\":1}");
    assert_eq!(status, 200, "{body}");
    assert_eq!(listed(), "legacy", "the answer waits for it");

    // The one who joined first of those still there is the first host.
    let path = format!("/lobby/games/{game}/leave");
    let (status, body) = http(port, "POST", &path, Some(&players[0].0), "");
    assert_eq!(status, 204, "{body}");
    let (status, body) = http(port, "POST", &path, Some(&players[1].0), "");
    assert_eq!(status, 204, "{body}");
    soon("vintage").await;

    let (status, body) = http(port, "DELETE", "/account", Some(&players[2].0), "{}");
    assert!(status == 200 || status == 204, "{status}: {body}");
    soon("pauper").await;
}
