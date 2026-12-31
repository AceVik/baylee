//! What an administrator who follows a game unseen is shown beside the public
//! table (`docs/protocol.md` §"What the administrator sees"): every hand and
//! library, on their socket and on no other, where the operator switched it on,
//! and never to somebody who plays at that table again.

#![allow(clippy::missing_docs_in_private_items)]

use crate::common;
use crate::e2e_manage::{ADMIN, COLLEAGUE, House, PLAYER, SPECTATOR};
use crate::stub_central::linked;

use baylee_core::ids::{PlayerId, PrintRef};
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

/// What a seat holds and will draw.
fn hand_and_library(view: &AdministratorView, seat: PlayerId) -> Vec<&HiddenCard> {
    let seat = view.seat(seat).expect("a seat of the game");
    seat.hand.iter().chain(&seat.library).collect()
}

fn prints<'a>(cards: impl IntoIterator<Item = &'a HiddenCard>) -> BTreeSet<PrintRef> {
    let cards = cards.into_iter().filter_map(|card| card.card);
    cards.map(|card| card.print).collect()
}

fn holds(frame: &[u8], words: &str) -> bool {
    frame
        .windows(words.len())
        .any(|window| window == words.as_bytes())
}

/// Which frames among `frames` are an administrator's alone.
fn hidden(frames: &[bytes::Bytes]) -> Vec<&bytes::Bytes> {
    let theirs = |frame: &&bytes::Bytes| baylee_protocol::is_administrator_table(frame);
    frames.iter().filter(theirs).collect()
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

/// The house's hand and library, by the names and the printings the administrator
/// reads, are in no message to the player at the table, to a spectator or to the
/// lobby's feed: not when the administrator comes and not while the game goes on.
/// The same search finds every one of them in what the administrator was sent.
#[tokio::test(flavor = "multi_thread")]
#[allow(clippy::too_many_lines)] // one game, heard on four sockets
async fn the_houses_hand_reaches_the_administrator_and_no_other_socket() {
    let house = House::everything("manage_hidden");
    let _agent = common::attach_agent_seeded(&house.gw, 11).await;
    let player = linked(&house.gw, &house.stub, PLAYER);
    let friend = linked(&house.gw, &house.stub, SPECTATOR);
    // A mirror has no private card names left after subtracting our list.
    let deck = common::commander_deck(house.port(), &player);
    let (game, seat) = house.game_with_deck(&player, &deck, "");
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
    assert!(body.contains("\"withheld\":null"), "{body}");
    let mut unseen = house
        .unseen_socket(&admin, ADMIN, &game, administrator_socket_path)
        .await;

    let mut reader = AdministratorReader::default();
    let (mut views, mut watched) = (ViewReader::default(), ViewReader::default());
    let mut others: Vec<(&str, bytes::Bytes)> = Vec::new();
    let mut to_the_administrator: Vec<bytes::Bytes> = Vec::new();
    let mut public_names: BTreeSet<String> = BTreeSet::new();
    let mut public_prints: BTreeSet<PrintRef> = BTreeSet::new();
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
                for object in open.chain(piles) {
                    public_names.insert(object.name.to_string());
                    public_prints.extend(object.card.map(|card| card.print));
                }
            }
        }
        others.extend(told.into_iter().map(|frame| ("a spectator", frame)));
        let told = heard(&mut feed).await;
        others.extend(told.into_iter().map(|frame| ("the lobby", frame)));
        let told = heard(&mut unseen).await;
        frames_read += read_hidden(&mut reader, &told);
        to_the_administrator.extend(hidden(&told).into_iter().cloned());
    }

    let view = reader.view().expect("the administrator is shown the table");
    let sat = view.seat(HOUSE).expect("the house");
    assert!(!sat.hand.is_empty() && sat.library.len() > 30);
    assert!(frames_read > 5, "{frames_read} frames as the game went on");
    // What nobody but the house may know: neither the player's own cards nor what
    // lay open. The printings are those of the pictures, as every view and every
    // opening payload writes them.
    let theirs = hand_and_library(view, HOUSE);
    let own = hand_and_library(view, PlayerId::new(0));
    let open = names(own.iter().copied());
    let mut secret = names(theirs.iter().copied());
    secret.retain(|name| !open.contains(name) && !public_names.contains(name));
    assert!(secret.len() > 10, "{} names to look for", secret.len());
    let open = prints(own);
    let mut pictures: BTreeSet<String> = prints(theirs)
        .into_iter()
        .filter(|print| !open.contains(print) && !public_prints.contains(print))
        .map(|print| reader.prints()[&print].scryfall_id.clone())
        .collect();
    assert!(pictures.len() > 10, "{} printings", pictures.len());
    assert!(pictures.iter().all(|id| id.len() == 36), "{pictures:?}");
    secret.append(&mut pictures);
    for words in &secret {
        let mut told = to_the_administrator.iter();
        assert!(told.any(|frame| holds(frame, words)), "never told {words}");
    }
    for who in ["the player", "a spectator", "the lobby"] {
        assert!(others.iter().any(|(told, _)| *told == who), "{who}");
    }
    for (who, frame) in &others {
        assert!(!baylee_protocol::is_administrator_table(frame), "{who}");
        for words in &secret {
            assert!(!holds(frame, words), "{who} was told of {words}");
        }
    }
    let log = house.gw.logs();
    for words in &secret {
        assert!(!log.contains(words), "the log names {words}");
    }
}

/// The word is worth nothing without the ticket: a spectator who asks for
/// everything is sent the public table, and an administrator who does not ask
/// is sent no hidden card.
#[tokio::test(flavor = "multi_thread")]
async fn only_an_administrators_ticket_that_asks_is_shown_everything() {
    let house = House::everything("manage_asks");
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
    assert!(!hidden(&heard(&mut everything).await).is_empty());
    let told = heard(&mut spectator).await;
    assert!(!told.is_empty());
    assert!(hidden(&told).is_empty(), "a spectator asked");
    let told = heard(&mut plain).await;
    assert!(!told.is_empty());
    assert!(hidden(&told).is_empty(), "an administrator did not ask");
}

/// Follows a game of the house, asking for everything where the ticket says
/// `withheld`: the public table comes, it goes on as the player answers, and no
/// hidden card is on that socket from the first frame to the last.
async fn followed_as_a_spectator(house: &House, withheld: &str) {
    let player = linked(&house.gw, &house.stub, PLAYER);
    let (game, seat) = house.game(&player, "");
    let mut seat = common::dial_seat(house.port(), &game, &seat).await;
    let ready = Some(v1::envelope::Msg::SeatReady(v1::SeatReady {}));
    common::send(&mut seat, &v1::Envelope { msg: ready }).await;
    let admin = house.admin();
    let (status, body) = house.follow(&admin, &game, ADMIN, 0);
    assert_eq!(status, 200, "{body}");
    assert!(body.contains("\"everything\":false"), "{body}");
    let why = format!("\"withheld\":\"{withheld}\"");
    assert!(body.contains(&why), "{body}");
    let mut unseen = house
        .unseen_socket(&admin, ADMIN, &game, administrator_socket_path)
        .await;
    let (mut views, mut watched) = (ViewReader::default(), ViewReader::default());
    let (mut public, mut answers) = (0, 0);
    let deadline = tokio::time::Instant::now() + common::WAIT_BUDGET;
    while answers < 4 || public < 4 {
        assert!(tokio::time::Instant::now() < deadline, "{answers} answers");
        let told = heard(&mut seat).await;
        answers += usize::from(answer(&mut seat, &told, &mut views).await);
        let told = heard(&mut unseen).await;
        assert!(hidden(&told).is_empty(), "a hidden card was sent");
        for frame in told {
            let msg = v1::Envelope::decode(frame).expect("a frame").msg;
            if let Some(v1::envelope::Msg::StateDelta(delta)) = msg
                && let Ok(Some(view)) = watched.read(&delta.view_frame)
            {
                assert_eq!(view.seats.len(), 2);
                assert!(view.hand.is_empty() && view.shared_hands.is_empty());
                public += 1;
            }
        }
    }
}

/// A game that began before the update runs on an engine that cannot send the
/// hidden cards: it is followed as a spectator sees it, and the ticket says so.
#[tokio::test(flavor = "multi_thread")]
async fn a_game_of_before_the_update_is_followed_as_a_spectator_sees_it() {
    let house = House::everything("manage_older");
    let _agent = common::attach_agent_of_link(&house.gw, 2).await;
    Box::pin(followed_as_a_spectator(&house, "before_update")).await;
}

/// An operator who said nothing shows nobody a hidden card, whatever a socket
/// asks for, on an engine that could send every one.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_hidden_is_shown_until_the_operator_switches_it_on() {
    let house = House::new("manage_public_only");
    let _agent = common::attach_agent(&house.gw).await;
    Box::pin(followed_as_a_spectator(&house, "switched_off")).await;
}

/// Whoever was shown the hidden cards takes no chair where the same decks are
/// played again, and nobody else is kept from it.
#[tokio::test(flavor = "multi_thread")]
async fn whoever_saw_the_cards_takes_no_chair_in_the_rematch() {
    let house = House::everything("manage_rematch");
    let port = house.port();
    let _agent = common::attach_agent(&house.gw).await;
    let people = [PLAYER, SPECTATOR].map(|key| linked(&house.gw, &house.stub, key));
    // The administrator plays here too, with the same account.
    let watcher = linked(&house.gw, &house.stub, ADMIN);
    let post =
        |who: &str, path: &str, body: &str| common::http(port, "POST", path, Some(who), body);
    let deck = |who: &str| format!("{{\"deck_id\":\"{}\"}}", house.deck(who));
    let create = format!(
        "{{\"deck_id\":\"{}\",\"mode\":\"open\"}}",
        house.deck(&people[0])
    );
    let (status, body) = post(&people[0], "/lobby/games", &create);
    assert_eq!(status, 200, "{body}");
    let game = common::json_field(&body, "game_id").to_owned();
    let mut chairs = vec![common::json_field(&body, "seat_token").to_owned()];
    let join = format!("/lobby/games/{game}/join");
    let (status, body) = post(&people[1], &join, &deck(&people[1]));
    assert_eq!(status, 200, "{body}");
    chairs.push(common::json_field(&body, "seat_token").to_owned());
    for who in &people {
        let (status, body) = post(who, &format!("/lobby/games/{game}/ready"), "{}");
        assert_eq!(status, 200, "{body}");
    }
    let (status, body) = post(&people[0], &format!("/lobby/games/{game}/start"), "{}");
    assert_eq!(status, 200, "{body}");
    let mut first = common::dial_seat(port, &game, &chairs[0]).await;
    let mut second = common::dial_seat(port, &game, &chairs[1]).await;
    for seat in [&mut first, &mut second] {
        let ready = Some(v1::envelope::Msg::SeatReady(v1::SeatReady {}));
        common::send(seat, &v1::Envelope { msg: ready }).await;
    }

    let admin = house.admin();
    let mut unseen = house
        .unseen_socket(&admin, ADMIN, &game, administrator_socket_path)
        .await;
    assert!(!hidden(&heard(&mut unseen).await).is_empty(), "shown");
    drop(unseen);
    Box::pin(crate::e2e_rematch::concede(&mut first)).await;
    let body = crate::e2e_rematch::rematch_when_over(port, &people[0], &game).await;
    let again = common::json_field(&body, "game_id").to_owned();
    let (status, body) = post(&people[1], &format!("/lobby/games/{again}/leave"), "{}");
    assert!(status < 300, "a free chair: {status} {body}");

    let join = format!("/lobby/games/{again}/join");
    let (status, body) = post(&watcher, &join, &deck(&watcher));
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("hidden cards"), "{body}");
    let other = linked(&house.gw, &house.stub, COLLEAGUE);
    let (status, body) = post(&other, &join, &deck(&other));
    assert_eq!(status, 200, "{body}");
}
