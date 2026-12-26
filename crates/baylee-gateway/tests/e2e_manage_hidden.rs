//! What an administrator who follows a game unseen is shown beside the public
//! table (`docs/protocol.md` §"What the administrator sees"): every hand and
//! library, on their socket and on no other.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;
use crate::e2e_manage::{ADMIN, House, PLAYER, SPECTATOR, public_table, waits_for_the_player};
use crate::stub_central::linked;

use baylee_core::ids::PlayerId;
use baylee_engine::choice::{Pending, timeout_answer};
use baylee_protocol::{administrator_socket_path, v1};
use baylee_view::{AdministratorReader, AdministratorView, HiddenCard, ViewReader};
use common::Socket;
use futures_util::StreamExt as _;
use prost::Message as _;
use std::collections::BTreeSet;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

/// The house's seat, whose cards nobody but the administrator may read.
const HOUSE: PlayerId = PlayerId::new(1);

/// Everything that comes on `ws` until it falls quiet.
async fn heard(ws: &mut Socket) -> Vec<bytes::Bytes> {
    let mut frames = Vec::new();
    while let Ok(next) = tokio::time::timeout(Duration::from_millis(400), ws.next()).await {
        match next {
            Some(Ok(Message::Binary(bytes))) => frames.push(bytes),
            Some(Ok(Message::Text(text))) => frames.push(text.into()),
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
            other => panic!("the socket closed: {other:?}"),
        }
    }
    frames
}

/// Reads the administrator's frames among `frames`.
fn read_hidden(reader: &mut AdministratorReader, frames: &[bytes::Bytes]) -> usize {
    let mut read = 0;
    for frame in frames {
        if baylee_protocol::is_administrator_table(frame) {
            let Some(v1::envelope::Msg::AdministratorTable(table)) =
                v1::Envelope::decode(frame.clone()).expect("a frame").msg
            else {
                panic!("not an administrator's table");
            };
            let told = reader.read(table.layout, &table.frame).expect("it reads");
            read += usize::from(told.is_some());
        }
    }
    read
}

fn names<'a>(cards: impl IntoIterator<Item = &'a HiddenCard>) -> BTreeSet<String> {
    cards.into_iter().map(|c| c.name.to_string()).collect()
}

/// What the house holds and will draw, by name.
fn hidden_of_the_house(view: &AdministratorView) -> BTreeSet<String> {
    let seat = view.seat(HOUSE).expect("the house sits at seat 1");
    names(seat.hand.iter().chain(&seat.library))
}

fn holds(frame: &[u8], name: &str) -> bool {
    frame
        .windows(name.len())
        .any(|window| window == name.as_bytes())
}

/// Answers the open question among `frames` as the player's clock would. `true`
/// when there was one.
async fn answer(ws: &mut Socket, frames: &[bytes::Bytes], views: &mut ViewReader) -> bool {
    let mut open = None;
    for frame in frames {
        match v1::Envelope::decode(frame.clone()).expect("a frame").msg {
            Some(v1::envelope::Msg::ChoiceRequest(asked)) => {
                open = baylee_core::wire::decode::<Pending>(&asked.pending).ok();
            }
            Some(v1::envelope::Msg::StateDelta(delta)) => {
                views.read(&delta.view_frame).expect("a view");
            }
            _ => {}
        }
    }
    let Some(action) = open.as_ref().and_then(timeout_answer) else {
        return false;
    };
    let action = v1::PlayerActionMsg {
        game_id: String::new(),
        seat_token: String::new(),
        action: baylee_core::wire::encode(&action),
    };
    let msg = Some(v1::envelope::Msg::PlayerAction(action));
    common::send(ws, &v1::Envelope { msg }).await;
    true
}

/// The house's hand and library, by the names the administrator reads, are in no
/// message to the player at the table, to a spectator or to the lobby's feed:
/// not when the administrator comes and not while the game goes on.
#[tokio::test(flavor = "multi_thread")]
async fn the_houses_hand_reaches_the_administrator_and_no_other_socket() {
    let house = House::new("manage_hidden");
    let _agent = common::attach_agent_seeded(&house.gw, 11).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let friend = linked(&house.gw, &house.stub, SPECTATOR);
    let (game, seat) = house.game(&player, "");
    let mut seat = common::dial_seat(house.port(), &game, &seat).await;
    let mut public = house.spectator(&friend, &game).await;
    let feed = common::lobby_url(house.port(), &friend, "");
    let mut feed = common::dial(&feed).await.expect("the lobby's feed");
    let ready = Some(v1::envelope::Msg::SeatReady(v1::SeatReady {}));
    common::send(&mut seat, &v1::Envelope { msg: ready }).await;

    let admin = house.admin();
    let (status, body) = house.follow(&admin, &game, ADMIN, 0);
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("\"everything\":true"), "{body}");
    let mut unseen = house
        .unseen_socket(&admin, ADMIN, &game, administrator_socket_path)
        .await;

    let mut reader = AdministratorReader::default();
    let (mut views, mut watched) = (ViewReader::default(), ViewReader::default());
    let mut others: Vec<(&str, bytes::Bytes)> = Vec::new();
    let mut public_names: BTreeSet<String> = BTreeSet::new();
    let (mut frames_read, mut answers) = (0, 0);
    let deadline = tokio::time::Instant::now() + common::WAIT_BUDGET;
    while answers < 14 {
        assert!(tokio::time::Instant::now() < deadline, "{answers} answers");
        let told = heard(&mut seat).await;
        answers += usize::from(answer(&mut seat, &told, &mut views).await);
        others.extend(told.into_iter().map(|frame| ("the player", frame)));
        let told = heard(&mut public).await;
        for frame in &told {
            let msg = v1::Envelope::decode(frame.clone()).expect("a frame").msg;
            if let Some(v1::envelope::Msg::StateDelta(delta)) = msg
                && let Ok(Some(view)) = watched.read(&delta.view_frame)
            {
                assert!(view.hand.is_empty() && view.shared_hands.is_empty());
                let open = view.battlefield.iter().chain(&view.stack);
                let piles = view.graveyards.iter().chain(&view.exile).flatten();
                public_names.extend(open.chain(piles).map(|o| o.name.to_string()));
            }
        }
        others.extend(told.into_iter().map(|frame| ("a spectator", frame)));
        let told = heard(&mut feed).await;
        others.extend(told.into_iter().map(|frame| ("the lobby", frame)));
        frames_read += read_hidden(&mut reader, &heard(&mut unseen).await);
    }

    let view = reader.view().expect("the administrator is shown the table");
    let sat = view.seat(HOUSE).expect("the house");
    assert!(!sat.hand.is_empty() && sat.library.len() > 30);
    assert!(frames_read > 5, "{frames_read} frames as the game went on");
    let own = view.seat(PlayerId::new(0)).expect("the player");
    let mut secret = hidden_of_the_house(view);
    for known in names(own.hand.iter().chain(&own.library))
        .iter()
        .chain(&public_names)
    {
        secret.remove(known);
    }
    assert!(secret.len() > 10, "{} names to look for", secret.len());
    for who in ["the player", "a spectator", "the lobby"] {
        assert!(others.iter().any(|(told, _)| *told == who), "{who}");
    }
    for (who, frame) in &others {
        assert!(!baylee_protocol::is_administrator_table(frame), "{who}");
        for name in &secret {
            assert!(!holds(frame, name), "{who} was told of {name}");
        }
    }
    for name in &secret {
        assert!(!house.gw.logs().contains(name), "the log names {name}");
    }
}

/// The word is worth nothing without the ticket: a spectator who asks for
/// everything is sent the public table, and an administrator who does not ask
/// is sent no hidden card.
#[tokio::test(flavor = "multi_thread")]
async fn only_an_administrators_ticket_that_asks_is_shown_everything() {
    let house = House::new("manage_asks");
    let _agent = common::attach_agent(&house.gw).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let friend = linked(&house.gw, &house.stub, SPECTATOR);
    let (game, seat) = house.game(&player, "");
    let _seat = common::dial_seat(house.port(), &game, &seat).await;
    let asked = format!("{{\"socket\":\"watch\",\"game\":\"{game}\"}}");
    let (status, body) = common::ask_ticket(house.port(), &friend, &asked);
    assert_eq!(status, 200, "{body}");
    let path = administrator_socket_path(&game, common::json_field(&body, "ticket"));
    let url = format!("ws://127.0.0.1:{}{path}", house.port());
    let mut spectator = common::dial(&url).await.expect("the spectator's socket");
    let admin = house.admin();
    let mut everything = house
        .unseen_socket(&admin, ADMIN, &game, administrator_socket_path)
        .await;
    let mut plain = house
        .unseen_socket(&admin, ADMIN, &game, baylee_protocol::watch_socket_path)
        .await;
    let hidden = |frames: Vec<bytes::Bytes>| {
        frames
            .iter()
            .filter(|frame| baylee_protocol::is_administrator_table(frame))
            .count()
    };
    assert!(hidden(heard(&mut everything).await) > 0);
    let told = heard(&mut spectator).await;
    assert!(!told.is_empty());
    assert_eq!(hidden(told), 0, "a spectator asked");
    let told = heard(&mut plain).await;
    assert!(!told.is_empty());
    assert_eq!(hidden(told), 0, "an administrator did not ask");
}

/// A game that began before the update runs on an engine that cannot send the
/// hidden cards: it is followed as a spectator sees it, and the ticket says so.
#[tokio::test(flavor = "multi_thread")]
async fn a_game_of_before_the_update_is_followed_as_a_spectator_sees_it() {
    let house = House::new("manage_older");
    let _agent = common::attach_agent_of_link(&house.gw, 2).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (game, seat) = house.game(&player, "");
    let _seat = common::dial_seat(house.port(), &game, &seat).await;
    let admin = house.admin();
    let mut first = house
        .unseen_socket(&admin, ADMIN, &game, administrator_socket_path)
        .await;
    let view = public_table(&mut first).await;
    assert_eq!(view.seats.len(), 2);
    waits_for_the_player(&mut first).await;
    let (status, body) = house.follow(&admin, &game, ADMIN, 0);
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("\"everything\":false"), "{body}");
}
