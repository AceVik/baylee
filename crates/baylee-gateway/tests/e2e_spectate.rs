//! Spectators (`docs/protocol/watching.md` §"Spectators (protocol 26)"): a
//! signed-in player watches a running table on its public view, the seats
//! are told how many watch, the listing counts them, and a table that
//! allows none gives the same answer as a missing table.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;

use baylee_protocol::v1::{self, Envelope};
use baylee_view::{PlayerView, ViewFrame};
use common::{Socket, attach_agent, http, json_field, login, spawn_gateway};

fn deck(port: u16, token: &str) -> String {
    let body = r#"{"name":"d","cards":["40 Forest","20 Swamp"]}"#;
    let (status, body) = http(port, "POST", "/decks", Some(token), body);
    assert_eq!(status, 200, "create deck: {body}");
    json_field(&body, "deck_id").to_string()
}

fn ai_game(port: u16, player: &str, extra: &str) -> (String, String) {
    let create = format!(
        "{{\"deck_id\":\"{}\",\"mode\":\"ai\"{extra}}}",
        deck(port, player)
    );
    let (status, body) = http(port, "POST", "/lobby/games", Some(player), &create);
    assert_eq!(status, 200, "a game against the house: {body}");
    (
        json_field(&body, "game_id").to_string(),
        json_field(&body, "seat_token").to_string(),
    )
}

fn watch_ticket(port: u16, session: &str, game: &str) -> (u16, String) {
    common::ask_ticket(
        port,
        session,
        &format!("{{\"socket\":\"watch\",\"game\":\"{game}\"}}"),
    )
}

async fn dial_watch(port: u16, session: &str, game: &str) -> Socket {
    for _ in 0..100 {
        let (status, body) = watch_ticket(port, session, game);
        if status == 200 {
            let url = format!(
                "ws://127.0.0.1:{port}{}",
                baylee_protocol::watch_socket_path(game, json_field(&body, "ticket"))
            );
            if let Some(ws) = common::dial(&url).await {
                return ws;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    panic!("the watch socket never opened");
}

/// Reads until the spectator holds a payload, a view and the curtain.
pub(crate) async fn spectator_table(ws: &mut Socket) -> PlayerView {
    tokio::time::timeout(common::WAIT_BUDGET, async {
        let (mut statics, mut view) = (false, None);
        loop {
            match common::next_msg(ws).await {
                Some(v1::envelope::Msg::GameStatic(_)) => statics = true,
                Some(v1::envelope::Msg::StateDelta(delta)) => {
                    view = ViewFrame::whole(&delta.view_frame).or(view);
                }
                Some(v1::envelope::Msg::Curtain(_)) => {
                    assert!(statics, "the payload comes first");
                    return view.expect("a view before the curtain");
                }
                Some(v1::envelope::Msg::ChoiceRequest(_)) => panic!("a spectator was asked"),
                Some(_) => {}
                None => panic!("the watch socket closed"),
            }
        }
    })
    .await
    .expect("the spectator was shown the table")
}

async fn told_watchers(ws: &mut Socket, count: u32) {
    tokio::time::timeout(common::WAIT_BUDGET, async {
        loop {
            match common::next_msg(ws).await {
                Some(v1::envelope::Msg::Spectators(s)) if s.count == count => return,
                Some(_) => {}
                None => panic!("the seat socket closed"),
            }
        }
    })
    .await
    .expect("the seat was told how many watch");
}

fn listed_spectators(port: u16, session: &str, game: &str) -> String {
    let (status, body) = http(port, "GET", "/lobby/games", Some(session), "");
    assert_eq!(status, 200, "{body}");
    let listing: serde_json::Value = serde_json::from_str(&body).expect("json");
    let games = listing
        .get("games")
        .and_then(|g| g.as_array())
        .cloned()
        .or_else(|| listing.as_array().cloned())
        .expect("a list");
    let row = games
        .iter()
        .find(|g| g["id"] == game)
        .expect("the game is listed");
    format!("{}/{}", row["spectators_allowed"], row["spectators"])
}

#[tokio::test]
async fn a_player_watches_a_running_table_and_leaves() {
    let gw = spawn_gateway("spectate-watch");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let player = login(port, "spectate-player", "Player");
    let watcher = login(port, "spectate-watcher", "Watcher");
    let (game, seat_token) = ai_game(port, &player, "");
    let mut seat = common::dial_seat(port, &game, &seat_token).await;

    let mut ws = dial_watch(port, &watcher, &game).await;
    let view = spectator_table(&mut ws).await;
    let me = view.seats.first().expect("seat 0");
    assert_eq!(me.hand_count, 7, "a hand is a count to a spectator");
    told_watchers(&mut seat, 1).await;
    assert_eq!(listed_spectators(port, &player, &game), "true/1");

    // Whatever a spectator sends is dropped; it is still watching.
    common::send(
        &mut ws,
        &Envelope {
            msg: Some(v1::envelope::Msg::SeatReady(v1::SeatReady {})),
        },
    )
    .await;

    drop(ws);
    told_watchers(&mut seat, 0).await;
    assert_eq!(listed_spectators(port, &player, &game), "true/0");
}

#[tokio::test]
async fn a_table_that_allows_no_spectators_refuses_one() {
    let gw = spawn_gateway("spectate-closed");
    let port = gw.port;
    let _agent = attach_agent(&gw).await;
    let player = login(port, "spectate-host", "Host");
    let watcher = login(port, "spectate-peek", "Peek");
    let (game, _) = ai_game(port, &player, ",\"allow_spectators\":false");
    let (status, body) = watch_ticket(port, &watcher, &game);
    assert_eq!(status, 404, "{body}");
    assert_eq!((status, body), watch_ticket(port, &watcher, "not-a-table"));
    assert_eq!(listed_spectators(port, &player, &game), "false/0");
}

#[tokio::test]
async fn a_room_with_a_password_is_closed_even_if_its_host_allowed_spectators() {
    let gw = spawn_gateway("spectate-locked");
    let port = gw.port;
    let host = login(port, "spectate-host", "Host");
    let room = |password: &str, said: Option<bool>| {
        let mut body = serde_json::json!({ "name": "Kitchen", "password": password });
        if let Some(said) = said {
            body["allow_spectators"] = said.into();
        }
        let (status, answer) = http(port, "POST", "/lobby/games", Some(&host), &body.to_string());
        assert_eq!(status, 200, "{answer}");
        json_field(&answer, "game_id").to_owned()
    };
    let configure = |game: &str, password: &str| {
        let body = serde_json::json!({
            "name": "Kitchen", "chairs": 2, "password": password, "setup": {}
        });
        let path = format!("/lobby/games/{game}/configure");
        http(port, "POST", &path, Some(&host), &body.to_string())
    };
    let watched = |game: &str| listed_spectators(port, &host, game);
    let open = room("", None);
    assert_eq!(watched(&open), "true/0");
    assert_eq!(watched(&room("word", None)), "false/0");
    assert_eq!(watched(&room("word", Some(true))), "false/0");
    assert_eq!(watched(&room("", Some(false))), "false/0");
    for (password, expected) in [("word", "false/0"), ("", "true/0")] {
        let (status, body) = configure(&open, password);
        assert_eq!(status, 200, "{body}");
        assert_eq!(watched(&open), expected);
    }
    let long = "x".repeat(129);
    assert_eq!(configure(&open, &long).0, 400);
    let body = serde_json::json!({ "password": long }).to_string();
    let (status, _) = http(port, "POST", "/lobby/games", Some(&host), &body);
    assert_eq!(status, 400);
}
