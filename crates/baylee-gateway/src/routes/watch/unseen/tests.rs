//! Whom the door of an unseen watcher lets in: which games, and how many at
//! once.

use super::*;
use crate::lobby::{Delegate, LobbyGame, LobbySeat};

const ADMIN: &str = "admin";

/// A running game of two strangers on an engine of today.
fn running() -> LobbyGame {
    let mut game = LobbyGame::blank("unseen-fixture".into(), 0);
    game.state = LobbyState::Playing;
    game.allow_spectators = false;
    game.engine = Some(tokio::sync::mpsc::unbounded_channel().0);
    game.engine_link = baylee_protocol::ENGINE_LINK;
    let mut seat = LobbySeat::open(0);
    seat.account_id = Some("player".into());
    game.seats = vec![seat, LobbySeat::open(1)];
    game
}

#[test]
fn a_running_game_of_others_is_followed_even_when_closed_to_spectators() {
    assert_eq!(barred(&running(), ADMIN), None);
}

#[test]
fn what_is_not_followed_says_why() {
    let why = |change: &dyn Fn(&mut LobbyGame)| {
        let mut game = running();
        change(&mut game);
        barred(&game, ADMIN)
    };
    assert_eq!(
        why(&|game| game.state = LobbyState::Waiting),
        Some(Barred::NotPlaying)
    );
    assert_eq!(why(&|game| game.engine = None), Some(Barred::Starting));
    // An engine of before would count them among the spectators.
    for link in 0..LINK {
        assert_eq!(
            why(&|game| game.engine_link = link),
            Some(Barred::BeforeUpdate)
        );
    }
    assert_eq!(
        why(&|game| game.challenge = Some([1; 16])),
        Some(Barred::OwnRules)
    );
    let sits = |game: &mut LobbyGame| game.seats[1].account_id = Some(ADMIN.into());
    assert_eq!(why(&sits), Some(Barred::Seated));
    // Out of the game and still at the table.
    assert_eq!(
        why(&|game| {
            sits(game);
            game.seats[1].participation_ended = true;
        }),
        Some(Barred::Seated)
    );
    // A model that plays for them sits there for them.
    assert_eq!(
        why(&|game| {
            game.seats[1].delegate = Some(Delegate {
                mcp: false,
                by: ADMIN.into(),
                name: "LLM-test".into(),
                ready: true,
                reported: false,
            });
        }),
        Some(Barred::Seated)
    );
}

#[test]
fn there_is_room_for_two_at_a_game_two_of_one_and_eight_in_all() {
    let mut lobby = lobby::Lobby::default();
    for n in 0..9 {
        lobby.games.insert(format!("g{n}"), running());
    }
    let refused = |lobby: &lobby::Lobby, game: &str, account: &str| {
        room(lobby, game, account).err().map(|(status, _)| status)
    };
    let full = Some(StatusCode::TOO_MANY_REQUESTS);
    let follow = |lobby: &mut lobby::Lobby, game: &str, account: &str| {
        let game = lobby.games.get_mut(game).expect("a game");
        game.unseen.push(UnseenWatcher {
            account: account.into(),
            everything: false,
        });
    };
    assert_eq!(refused(&lobby, "none", ADMIN), Some(StatusCode::NOT_FOUND));
    follow(&mut lobby, "g0", ADMIN);
    assert_eq!(refused(&lobby, "g1", ADMIN), None);
    follow(&mut lobby, "g1", ADMIN);
    assert_eq!(refused(&lobby, "g2", ADMIN), full, "two of one");
    assert_eq!(refused(&lobby, "g0", "second"), None);
    follow(&mut lobby, "g0", "second");
    assert_eq!(refused(&lobby, "g0", "third"), full, "two at a game");
    for n in 2..7 {
        follow(&mut lobby, &format!("g{n}"), &format!("other-{n}"));
    }
    assert_eq!(refused(&lobby, "g8", "ninth"), full, "eight in all");
}

/// A watcher who has stopped reading: their socket takes nothing.
struct Stalled;

impl futures_util::Sink<Message> for Stalled {
    type Error = axum::Error;
    fn poll_ready(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), axum::Error>> {
        std::task::Poll::Pending
    }
    fn start_send(self: std::pin::Pin<&mut Self>, _: Message) -> Result<(), axum::Error> {
        panic!("it was never ready")
    }
    fn poll_flush(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), axum::Error>> {
        std::task::Poll::Pending
    }
    fn poll_close(
        self: std::pin::Pin<&mut Self>,
        _: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), axum::Error>> {
        std::task::Poll::Pending
    }
}

fn session() -> std::sync::Arc<crate::sessions::Live> {
    crate::sessions::Book::default()
        .open_local(vec![1; 32], ADMIN, 0)
        .expect("room for one")
}

/// Who does not read holds neither the place nor the right open: the frame
/// waits [`SEND_WITHIN`], and not a moment past the end of the session.
#[tokio::test(start_paused = true)]
async fn a_watcher_who_stops_reading_does_not_outlast_the_right() {
    let frame = || bytes::Bytes::from_static(b"frame");
    let (send, mut rx) = tokio::sync::broadcast::channel(4);
    let live = session();

    let began = tokio::time::Instant::now();
    assert_eq!(hand_over(&mut Stalled, frame(), &mut rx, &live).await, None);
    assert_eq!(began.elapsed(), SEND_WITHIN);

    let began = tokio::time::Instant::now();
    let ends = async {
        tokio::time::sleep(SEND_WITHIN / 5).await;
        live.end(crate::sessions::Ended::Revoked);
    };
    let mut stalled = Stalled;
    let (handed, ()) = tokio::join!(hand_over(&mut stalled, frame(), &mut rx, &live), ends);
    assert_eq!(handed, None);
    assert_eq!(began.elapsed(), SEND_WITHIN / 5, "at once");

    // One who reads is sent what waits, and is told apart when they fell behind.
    let live = session();
    let mut reads = futures_util::sink::drain::<Message>();
    send.send(frame()).expect("somebody listens");
    assert_eq!(
        hand_over(&mut reads, frame(), &mut rx, &live).await,
        Some(false)
    );
    for _ in 0..6 {
        send.send(frame()).expect("somebody listens");
    }
    assert_eq!(
        hand_over(&mut reads, frame(), &mut rx, &live).await,
        Some(true)
    );
}

/// Hidden cards are asked for only where the engine can send them, and only for
/// those who want them: a game that began before the update is followed as a
/// spectator sees it.
#[test]
fn an_engine_is_asked_for_everything_only_when_it_can_send_it() {
    let watcher = |account: &str, everything| UnseenWatcher {
        account: account.into(),
        everything,
    };
    let (link, mut asked) = tokio::sync::mpsc::unbounded_channel();
    let mut game = running();
    game.engine = Some(link);
    assert!(shows_everything(&game));
    game.engine_link = EVERYTHING - 1;
    assert_eq!(barred(&game, ADMIN), None, "it is still followed");
    assert!(!shows_everything(&game));

    game.unseen = vec![watcher(ADMIN, true), watcher("second", false)];
    tell_engine(&game, false, true);
    let Some(baylee_protocol::v1::Envelope {
        msg: Some(baylee_protocol::v1::envelope::Msg::SpectatorsChanged(changed)),
    }) = asked.try_recv().ok()
    else {
        panic!("the engine is told who watches");
    };
    assert_eq!((changed.count, changed.unseen), (0, 2));
    assert_eq!(changed.unseen_everything, 1);
}

/// A frame of hidden cards.
fn hidden() -> Hidden {
    use prost::Message as _;
    let table = baylee_protocol::v1::AdministratorTable::default();
    let msg = Some(baylee_protocol::v1::envelope::Msg::AdministratorTable(
        table,
    ));
    let bytes = baylee_protocol::v1::Envelope { msg }.encode_to_vec();
    Hidden::of(bytes.into()).expect("an administrator's table")
}

/// The right is looked at for every frame of hidden cards: one that waited while
/// the administrator took a chair in the game goes nowhere, and neither does one
/// the watcher does not read before the session ends.
#[tokio::test(start_paused = true)]
async fn hidden_cards_are_shown_only_while_the_right_stands() {
    let live = session();
    // A `Vec` is a socket that takes everything at once.
    let mut socket: Vec<Message> = Vec::new();
    assert!(show(&mut socket, hidden(), &live, || true).await);
    assert_eq!(socket.len(), 1, "shown");

    let mut game = running();
    game.seats[1].account_id = Some(ADMIN.into());
    let allowed = || !seated(&game, ADMIN);
    assert!(!show(&mut socket, hidden(), &live, allowed).await);
    assert_eq!(socket.len(), 1, "a chair ends it before the frame");

    assert!(!show(&mut Stalled, hidden(), &live, || true).await);
}
