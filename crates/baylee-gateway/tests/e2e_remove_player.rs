//! The host removes a player from their waiting room
//! (`docs/protocol/lobby.md` §"The host removes a player").

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use common::{attach_agent, http, json_field, login, spawn_gateway};
use futures_util::StreamExt;
use serde_json::{Value, json};

fn deck(port: u16, token: &str) -> String {
    let body = json!({ "name": "mine", "cards": ["60 Swamp"] }).to_string();
    let (status, body) = http(port, "POST", "/decks", Some(token), &body);
    assert_eq!(status, 200, "create deck: {body}");
    json_field(&body, "deck_id").to_string()
}

fn open(port: u16, host: &str, seats: usize) -> String {
    let create = json!({ "deck_id": deck(port, host), "seats": seats, "name": "Attic" });
    let (status, body) = http(
        port,
        "POST",
        "/lobby/games",
        Some(host),
        &create.to_string(),
    );
    assert_eq!(status, 200, "create room: {body}");
    json_field(&body, "game_id").to_string()
}

fn sit(port: u16, who: &str, game: &str, seat: usize) -> String {
    let body = json!({ "deck_id": deck(port, who), "seat": seat }).to_string();
    let path = format!("/lobby/games/{game}/join");
    let (status, body) = http(port, "POST", &path, Some(who), &body);
    assert_eq!(status, 200, "sit down: {body}");
    json_field(&body, "seat_token").to_string()
}

fn remove(port: u16, by: &str, game: &str, seat: usize, player: &str) -> (u16, String) {
    let body = json!({ "seat": seat, "player": player }).to_string();
    let path = format!("/lobby/games/{game}/remove");
    http(port, "POST", &path, Some(by), &body)
}

fn row(listing: &str, game: &str) -> Value {
    let listing: Value = serde_json::from_str(listing).unwrap();
    listing["games"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == game)
        .cloned()
        .expect("the room is listed")
}

fn seen(port: u16, who: &str, game: &str) -> Value {
    let (status, body) = http(port, "GET", "/lobby/games", Some(who), "");
    assert_eq!(status, 200, "{body}");
    row(&body, game)
}

/// The handle the listing gives for the player in `seat`.
fn handle(row: &Value, seat: usize) -> String {
    row["seats"][seat]["player"].as_str().unwrap().to_owned()
}

#[tokio::test]
#[allow(clippy::too_many_lines)] // one room, from sitting down to sitting down again
async fn the_host_frees_a_players_chair_and_only_that_player_is_told() {
    let gw = spawn_gateway("remove-player");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "rm-host", "Hosting");
    let one = login(port, "rm-one", "Oneplayer");
    let two = login(port, "rm-two", "Twoplayer");
    let far = login(port, "rm-far", "Farplayer");
    let game = open(port, &host, 4);
    let token = sit(port, &one, &game, 1);
    sit(port, &two, &game, 2);

    let (mut socket, _) = tokio_tungstenite::connect_async(&common::lobby_url(port, &one, ""))
        .await
        .expect("open the lobby socket");
    let mut page = async || {
        let frame = tokio::time::timeout(std::time::Duration::from_secs(10), async {
            loop {
                if let Some(Ok(tokio_tungstenite::tungstenite::Message::Text(text))) =
                    socket.next().await
                {
                    return text.to_string();
                }
            }
        })
        .await
        .expect("a page");
        row(&frame, &game)
    };
    assert!(page().await.get("removed").is_none());

    let before = seen(port, &host, &game);
    let name = handle(&before, 1);
    let may = |row: &Value| -> Vec<bool> {
        (0..4)
            .map(|seat| row["seats"][seat]["removable"] == true)
            .collect()
    };
    assert_eq!(may(&before), [false, true, true, false]);
    assert_eq!(may(&seen(port, &two, &game)), [false; 4]);

    // Nobody but the host, and nobody but the player who is named.
    for (by, seat, who, want) in [
        (&two, 1, name.as_str(), 403),
        (&one, 1, name.as_str(), 403),
        (&far, 1, name.as_str(), 403),
        (&host, 2, name.as_str(), 409),
        (&host, 3, name.as_str(), 409),
        (&host, 0, "Hosting", 409),
        (&host, 9, name.as_str(), 404),
        (&host, 1, "Oneplayer", 409),
    ] {
        let (status, body) = remove(port, by, &game, seat, who);
        assert_eq!(status, want, "{seat} {who}: {body}");
    }
    let (status, _) = remove(port, &host, "no-such-room", 1, &name);
    assert_eq!(status, 404);
    let path = format!("/lobby/games/{game}/remove");
    let (status, _) = http(port, "POST", &path, None, "{\"seat\":1,\"player\":\"x\"}");
    assert_eq!(status, 401);
    let long = json!({ "seat": 1, "player": "x".repeat(2000) }).to_string();
    let (status, _) = http(port, "POST", &path, Some(&host), &long);
    assert_eq!(status, 413);
    assert_eq!(handle(&seen(port, &host, &game), 1), name, "still there");

    // The host's answer is the room as it is now.
    let (status, body) = remove(port, &host, &game, 1, &name);
    assert_eq!(status, 200, "{body}");
    let after = row(&body, &game);
    assert_eq!(after["seats"][1]["taken"], false);
    assert_eq!(after["seats"][2]["taken"], true);
    assert!(after.get("removed").is_none());

    // The player's own feed says it, and nobody else's listing does.
    let first = loop {
        let row = page().await;
        if let Some(number) = row["removed"].as_u64() {
            assert_eq!(row["seats"][1]["taken"], false);
            break number;
        }
    };
    for who in [&host, &two, &far] {
        let row = seen(port, who, &game);
        assert!(row.get("removed").is_none(), "{row}");
        assert!(!row.to_string().contains(&name), "{row}");
    }
    // Their seat token opens nothing any more.
    let (status, _) = http(
        port,
        "GET",
        &format!("/games/{game}/cosmetics"),
        Some(&token),
        "",
    );
    assert!(status == 401 || status == 403 || status == 404, "{status}");
    let (status, body) = http(
        port,
        "POST",
        &format!("/lobby/games/{game}/seat"),
        Some(&one),
        "",
    );
    assert_eq!(status, 403, "{body}");

    // There is no list of people kept out.
    sit(port, &one, &game, 1);
    assert!(seen(port, &one, &game).get("removed").is_none());
    let (status, body) = remove(port, &host, &game, 1, &name);
    assert_eq!(status, 200, "{body}");
    assert!(seen(port, &one, &game)["removed"].as_u64().unwrap() > first);
}

/// Removing a player who sits down again each time is bounded by the limit
/// every other chair action has.
#[tokio::test]
async fn a_host_who_keeps_removing_is_stopped_and_the_player_stays() {
    let gw = spawn_gateway("remove-player-loop");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let host = login(port, "rl-host", "Hosting");
    let one = login(port, "rl-one", "Oneplayer");
    let game = open(port, &host, 2);
    sit(port, &one, &game, 1);
    let name = handle(&seen(port, &host, &game), 1);
    let again = json!({ "seat": 1 }).to_string();
    let join = format!("/lobby/games/{game}/join");
    for _ in 0..30 {
        let (status, body) = remove(port, &host, &game, 1, &name);
        assert_eq!(status, 200, "{body}");
        let (status, body) = http(port, "POST", &join, Some(&one), &again);
        assert_eq!(status, 200, "{body}");
    }
    let (status, body) = remove(port, &host, &game, 1, &name);
    assert_eq!(status, 429, "{body}");
    assert_eq!(handle(&seen(port, &host, &game), 1), name);
}
