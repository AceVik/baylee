//! Every frame of a player's socket counts, whatever it is a piece of
//! (`docs/protocol/watching.md` §"A teammate's hand (view version 34)"): its
//! bytes are read at a pace, and too many frames close it. The seat's own frame
//! count is `e2e_seat_rate`.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common::{self, Socket, http, json_field, login, spawn_gateway};
use futures_util::{SinkExt as _, StreamExt as _};
use std::time::{Duration, Instant};
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt as _};
use tokio_tungstenite::{WebSocketStream, tungstenite::Message};

/// How a socket is read: kibibytes a second, and at once before that.
pub(crate) type Pace = (usize, usize);
const SEAT: Pace = (512, 4096);
const LISTENER: Pace = (16, 256);
const SOCIAL: Pace = (256, 2048);
pub(crate) const WORLD: Pace = (128, 256);
/// A link of the operator's before its hello.
const STRANGER: Pace = (64, 64);

/// A game against the house: its id and the player's seat token.
fn game(port: u16, player: &str) -> (String, String) {
    let deck = r#"{"name":"d","cards":["40 Forest","20 Swamp"]}"#;
    let (status, body) = http(port, "POST", "/decks", Some(player), deck);
    assert_eq!(status, 200, "a deck: {body}");
    let create = serde_json::json!({ "deck_id": json_field(&body, "deck_id"), "mode": "ai" });
    let (status, body) = http(
        port,
        "POST",
        "/lobby/games",
        Some(player),
        &create.to_string(),
    );
    assert_eq!(status, 200, "a game: {body}");
    (
        json_field(&body, "game_id").to_owned(),
        json_field(&body, "seat_token").to_owned(),
    )
}

/// A pong nobody asked for, as it is on its way.
pub(crate) const PONG: [u8; 6] = [0x8A, 0x80, 0, 0, 0, 0];

fn ticket(port: u16, session: &str, wanted: &serde_json::Value) -> String {
    let (status, body) = common::ask_ticket(port, session, &wanted.to_string());
    assert_eq!(status, 200, "a ticket: {body}");
    json_field(&body, "ticket").to_owned()
}

async fn watch(port: u16, session: &str, game: &str) -> Socket {
    let ticket = ticket(
        port,
        session,
        &serde_json::json!({ "socket": "watch", "game": game }),
    );
    let path = baylee_protocol::watch_socket_path(game, &ticket);
    dial(&format!("ws://127.0.0.1:{port}{path}")).await
}

async fn dial(url: &str) -> Socket {
    common::dial(url).await.expect("the socket opens")
}

/// Sends one message in pieces without content, `kib` of them and no end, and
/// returns once the gateway has read them all: it answers the ping after them.
async fn in_pieces<S>(socket: &mut WebSocketStream<S>, kib: usize)
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    const FIRST: [u8; 6] = [0x02, 0x80, 0, 0, 0, 0];
    const NEXT: [u8; 6] = [0x00, 0x80, 0, 0, 0, 0];
    let mut pieces = FIRST.to_vec();
    pieces.extend(NEXT.repeat(kib * 1024 / NEXT.len()));
    socket
        .get_mut()
        .write_all(&pieces)
        .await
        .expect("a socket is not closed over its pieces");
    let last = Message::Ping(b"last"[..].into());
    socket.send(last).await.expect("a ping");
    loop {
        match socket.next().await {
            Some(Ok(Message::Pong(data))) if &data[..] == b"last" => return,
            Some(Ok(Message::Close(why))) => panic!("closed: {why:?}"),
            Some(Ok(_)) => {}
            gone => panic!("the socket went: {gone:?}"),
        }
    }
}

/// What is sent past the burst takes its time: seven seconds of it take more
/// than six, for the last read may be ahead. Unpaced all of it takes a third
/// of that for the seat, whose burst is by far the greatest, on a busy machine.
/// The Adventure's socket is asked in `e2e_world`.
pub(crate) async fn keeps_the_pace<S>(
    name: &str,
    mut socket: WebSocketStream<S>,
    (rate, burst): Pace,
) where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let began = Instant::now();
    let read = in_pieces(&mut socket, burst + 7 * rate);
    let read = tokio::time::timeout(common::WAIT_BUDGET, read).await;
    assert!(read.is_ok(), "the {name} socket stopped being read");
    let took = began.elapsed();
    assert!(took >= Duration::from_secs(6), "{name}: {took:?}");
}

#[tokio::test]
async fn every_player_socket_is_read_at_the_pace_in_whatever_pieces_a_message_comes() {
    let gateway = spawn_gateway("frames-pace");
    let port = gateway.port;
    let _agent = common::attach_agent(&gateway).await;
    let ada = login(port, "ada", "ada");
    let (game, seat_token) = game(port, &ada);
    let seat = common::dial_seat(port, &game, &seat_token).await;
    let watcher = watch(port, &ada, &game).await;
    let lobby = dial(&common::lobby_url(port, &ada, "")).await;
    let social = ticket(port, &ada, &serde_json::json!({ "socket": "social" }));
    let path = baylee_protocol::social::social_socket_path(&social);
    let social = dial(&format!("ws://127.0.0.1:{port}{path}")).await;

    tokio::join!(
        keeps_the_pace("seat", seat, SEAT),
        keeps_the_pace("watcher", watcher, LISTENER),
        keeps_the_pace("lobby", lobby, LISTENER),
        keeps_the_pace("social", social, SOCIAL),
    );
}

/// A proxy on this machine may come in here.
#[cfg(unix)]
#[tokio::test]
async fn a_player_who_comes_over_the_unix_socket_is_read_at_the_same_pace() {
    let path = std::env::temp_dir().join(format!("baylee-frames-{}.sock", std::process::id()));
    let gateway = common::spawn_gateway_with(
        "frames-unix",
        &[("BAYLEE_UNIX_SOCKET", path.display().to_string())],
    );
    let ada = login(gateway.port, "ada", "ada");
    let url = common::lobby_url(gateway.port, &ada, "");
    let stream = tokio::net::UnixStream::connect(&path)
        .await
        .expect("the unix socket is there");
    let (lobby, _) = tokio_tungstenite::client_async(url, stream)
        .await
        .expect("the lobby over it");
    keeps_the_pace("unix", lobby, LISTENER).await;
    let _ = std::fs::remove_file(&path);
}

/// Little is taken in of whoever has not said who they are, and a link of the
/// operator's is read as it comes once it has.
#[tokio::test]
async fn an_operators_link_is_read_at_a_pace_until_its_hello() {
    use baylee_protocol::v1::{self, envelope::Msg};
    let gateway = spawn_gateway("frames-hello");
    let engine = dial(&format!("ws://127.0.0.1:{}/engine/ws", gateway.port)).await;
    keeps_the_pace("engine's", engine, STRANGER).await;

    let mut agent = dial(&format!("ws://127.0.0.1:{}/agent/ws", gateway.port)).await;
    let hello = v1::AgentHello {
        engines: vec![common::standard_execution().to_metadata()],
        token: gateway.agent_token.clone(),
        name: "agent".into(),
        protocol_version: baylee_protocol::PROTOCOL_VERSION,
        ..Default::default()
    };
    let hello = v1::Envelope {
        msg: Some(Msg::AgentHello(hello)),
    };
    common::send(&mut agent, &hello).await;
    let welcome = common::next_msg(&mut agent).await;
    assert!(matches!(welcome, Some(Msg::AgentWelcome(_))), "{welcome:?}");
    // A quarter of a minute at a stranger's pace.
    let began = Instant::now();
    in_pieces(&mut agent, 1024).await;
    let took = began.elapsed();
    assert!(took < Duration::from_secs(8), "{took:?}");
}

/// What a socket is closed with; `None` if its connection just went.
async fn closed(socket: &mut Socket) -> Option<u16> {
    let end = async {
        loop {
            match socket.next().await {
                Some(Ok(Message::Close(why))) => return why.map(|why| why.code.into()),
                Some(Ok(_)) => {}
                Some(Err(_)) | None => return None,
            }
        }
    };
    tokio::time::timeout(common::WAIT_BUDGET, end)
        .await
        .expect("a socket over its frame allowance stayed open")
}

/// Holds that every frame `socket` is sent counts, and that too many end it.
pub async fn counted(socket: &mut Socket, name: &str) {
    // A burst passes.
    for _ in 0..400 {
        let pong = Message::Pong(Vec::new().into());
        socket.feed(pong).await.expect("within the allowance");
    }
    let still = Message::Ping(b"here"[..].into());
    socket.send(still).await.expect("within the allowance");
    loop {
        match socket.next().await {
            Some(Ok(Message::Pong(_))) => break,
            Some(Ok(Message::Close(why))) => panic!("{name}: {why:?}"),
            Some(Ok(_)) => {}
            gone => panic!("{name}: {gone:?}"),
        }
    }
    let pongs = PONG.repeat(10_000);
    socket.get_mut().write_all(&pongs).await.expect("sent");
    assert_eq!(closed(socket).await, Some(1008), "{name}");
}

#[tokio::test]
async fn frames_nobody_answers_count_for_a_watcher_and_in_the_lobby() {
    let gateway = spawn_gateway("frames-count");
    let port = gateway.port;
    let _agent = common::attach_agent(&gateway).await;
    let ada = login(port, "ada", "ada");
    let (game, seat_token) = game(port, &ada);
    let _seat = common::dial_seat(port, &game, &seat_token).await;
    for name in ["watcher", "lobby"] {
        let mut socket = match name {
            "watcher" => watch(port, &ada, &game).await,
            _ => dial(&common::lobby_url(port, &ada, "")).await,
        };
        counted(&mut socket, name).await;
    }
}
