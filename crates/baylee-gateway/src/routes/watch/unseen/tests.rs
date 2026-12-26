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
    // Another pairing of the draft they play in: its players are their next
    // opponents.
    assert_eq!(
        why(&|game| game.pod = vec!["player".into(), ADMIN.into()]),
        Some(Barred::Seated)
    );
    assert_eq!(why(&|game| game.pod = vec!["player".into()]), None);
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

/// Hidden cards are asked for only where the operator switched them on and the
/// engine can send them, and only for those who want them: elsewhere the game is
/// followed as a spectator sees it.
#[test]
fn an_engine_is_asked_for_everything_only_when_it_can_send_it() {
    let watcher = |account: &str, everything| UnseenWatcher {
        account: account.into(),
        everything,
    };
    let (link, mut asked) = tokio::sync::mpsc::unbounded_channel();
    let mut game = running();
    game.engine = Some(link);
    assert_eq!(withheld(&game, true), None);
    assert_eq!(withheld(&game, false), Some(Withheld::SwitchedOff));
    game.engine_link = EVERYTHING - 1;
    assert_eq!(barred(&game, ADMIN), None, "it is still followed");
    assert_eq!(withheld(&game, true), Some(Withheld::BeforeUpdate));
    assert_eq!(withheld(&game, false), Some(Withheld::SwitchedOff));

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

/// `game` as the gateway holds it, on an engine whose link the test reads.
fn hosted(
    mut game: LobbyGame,
) -> (
    Arc<Mutex<lobby::Lobby>>,
    tokio::sync::mpsc::UnboundedReceiver<baylee_protocol::v1::Envelope>,
) {
    let (link, told) = tokio::sync::mpsc::unbounded_channel();
    game.engine = Some(link);
    game.ready.send_replace(true);
    let mut lobby = lobby::Lobby::default();
    lobby.games.insert(GAME.into(), game);
    (Arc::new(Mutex::new(lobby)), told)
}

const GAME: &str = "unseen-fixture";

/// [`ADMIN`] as Central vouched for them a moment ago.
fn administrator() -> crate::central::Administrator {
    let now = crate::sessions::now();
    let signed = crate::sessions::Signed::new([1; 16], true, None);
    signed.vouch(now);
    let live = crate::sessions::Book::default()
        .open(vec![1; 32], ADMIN, now + 3600, now, signed)
        .expect("room for one");
    crate::central::Administrator {
        live,
        central: "central".into(),
    }
}

/// A frame waits for a watcher who does not read no longer than for the session.
#[tokio::test(start_paused = true)]
async fn a_hidden_frame_goes_to_who_reads_it_and_waits_for_nobody() {
    let live = session();
    // A `Vec` is a socket that takes everything at once.
    let mut socket: Vec<Message> = Vec::new();
    assert!(show(&mut socket, hidden(), &live, || true).await);
    assert_eq!(socket.len(), 1, "shown");
    assert!(!show(&mut socket, hidden(), &live, || false).await);
    assert_eq!(socket.len(), 1, "kept");
    assert!(!show(&mut Stalled, hidden(), &live, || true).await);
}

/// What the operator did not switch on is not taken either, whatever the socket
/// asks for, and nobody is remembered for it.
#[test]
fn a_place_shows_everything_only_where_the_operator_says_so() {
    let taken = |asks, switched_on| {
        let (tables, _engine) = hosted(running());
        let place = Place::take(&tables, GAME, ADMIN, asks, switched_on)
            .unwrap_or_else(|_| panic!("a place"));
        let lobby = tables.lock();
        let game = &lobby.games[GAME];
        let known = game.saw_everything.contains(ADMIN);
        assert_eq!(game.unseen[0].everything, place.watcher.everything);
        assert_eq!(u32::from(known), everything(game));
        drop(lobby);
        known
    };
    assert!(taken(true, true));
    assert!(!taken(true, false), "not switched on");
    assert!(!taken(false, true), "not asked for");
}

/// Whoever was shown everything is out of the table for good: no chair for
/// them or for a model of theirs, in a rematch neither and in the one after it
/// neither.
#[test]
fn whoever_saw_the_cards_takes_no_chair_at_the_table_afterwards() {
    let (tables, _engine) = hosted(running());
    let place = Place::take(&tables, GAME, ADMIN, true, true).unwrap_or_else(|_| panic!("a place"));
    drop(place);
    let game = tables.lock().games.remove(GAME).expect("the game");
    assert!(game.unseen.is_empty(), "their socket is gone");
    let again = LobbyGame::rematch_of(&game, "again".into(), 1);
    let once_more = LobbyGame::rematch_of(&again, "once-more".into(), 2);
    let refused = |game: &LobbyGame, account: &str| {
        game.refuse_who_saw(account).err().map(|(status, _)| status)
    };
    for game in [&game, &again, &once_more] {
        assert_eq!(refused(game, ADMIN), Some(StatusCode::CONFLICT));
        assert_eq!(refused(game, "player"), None);
    }
    // The chairs a seat bridge or a hosted model is given in their name.
    let open = |by: &str| crate::chair::open_chair(&again, 1, by).is_ok();
    assert!(open("player") && !open(ADMIN));
}

type Client =
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// `place` served to `admin` as the gateway serves it, [`run`] on a real
/// socket, and the watcher's end of it.
async fn followed(place: Place, admin: crate::central::Administrator) -> Client {
    let place = Arc::new(Mutex::new(Some((place, admin))));
    let door = move |ws: WebSocketUpgrade| {
        let (place, admin) = place.lock().take().expect("one watcher");
        async move { ws.on_upgrade(move |socket| run(place, admin, socket)) }
    };
    let app = axum::Router::new().route("/", axum::routing::get(door));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port");
    let url = format!("ws://{}/", listener.local_addr().expect("an address"));
    tokio::spawn(async move { axum::serve(listener, app).await });
    let (client, _) = tokio_tungstenite::connect_async(url)
        .await
        .expect("the watcher's socket");
    client
}

/// The next frame of the watcher's, or `None` once their socket is closed.
async fn next_frame(client: &mut Client) -> Option<bytes::Bytes> {
    use futures_util::StreamExt as _;
    use tokio_tungstenite::tungstenite::Message;
    loop {
        let next = tokio::time::timeout(std::time::Duration::from_secs(20), client.next());
        match next.await.expect("a frame or the end") {
            Some(Ok(Message::Binary(bytes))) => return Some(bytes),
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
            Some(Ok(Message::Close(_)) | Err(_)) | None => return None,
            Some(Ok(other)) => panic!("{other:?}"),
        }
    }
}

/// A watcher who gets a chair while they watch is shown nothing more and their
/// socket closes, whether a frame of hidden cards was on its way (looked at
/// before each) or the table was still (looked at every five seconds).
///
/// No route seats anybody in a running game, so no test against the gateway's
/// process can do this. It is the socket's own loop, on a real socket, with the
/// chair taken in the lobby it reads.
#[tokio::test(flavor = "multi_thread")]
async fn a_chair_taken_while_watching_ends_the_hidden_cards_and_the_socket() {
    for frame_on_its_way in [true, false] {
        let (tables, mut engine) = hosted(running());
        let place =
            Place::take(&tables, GAME, ADMIN, true, true).unwrap_or_else(|_| panic!("a place"));
        let mut client = followed(place, administrator()).await;
        // The engine hears of them once they listen.
        let asked = tokio::time::timeout(std::time::Duration::from_secs(20), engine.recv());
        let Some(baylee_protocol::v1::envelope::Msg::SpectatorsChanged(asked)) =
            asked.await.expect("asked").and_then(|asked| asked.msg)
        else {
            panic!("the engine is told who watches");
        };
        assert_eq!(asked.unseen_everything, 1);
        let send = |game: &LobbyGame| {
            assert!(game.hidden_outbox.send(hidden()).is_ok(), "they listen");
        };
        send(&tables.lock().games[GAME]);
        let shown = next_frame(&mut client).await.expect("shown");
        assert!(baylee_protocol::is_administrator_table(&shown));
        // Past the look the socket begins with, so that the next one is seconds
        // away and a frame on its way is judged by itself.
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        let taken = std::time::Instant::now();

        {
            let mut lobby = tables.lock();
            let game = lobby.games.get_mut(GAME).expect("the game");
            game.seats[1].account_id = Some(ADMIN.into());
            if frame_on_its_way {
                send(game);
            }
        }
        let shown = next_frame(&mut client).await;
        assert!(shown.is_none(), "shown to a player: {frame_on_its_way}");
        let at_once = taken.elapsed() < std::time::Duration::from_secs(3);
        assert_eq!(at_once, frame_on_its_way, "{:?}", taken.elapsed());
        assert!(tables.lock().games[GAME].unseen.is_empty());
    }
}
