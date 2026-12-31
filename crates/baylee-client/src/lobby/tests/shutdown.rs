//! Real plugin shutdown must not turn a disconnected seat into a departure.

#[allow(clippy::wildcard_imports)] // the lobby's own test vocabulary
use super::*;
use std::io::{Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use web_time::Instant;

/// A private, bounded HTTP recorder. No GUI, external service or real session.
struct Gateway {
    base: String,
    stop: Arc<AtomicBool>,
    lines: Arc<Mutex<Vec<String>>>,
    worker: Option<JoinHandle<()>>,
}

impl Gateway {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let stop = Arc::new(AtomicBool::new(false));
        let lines = Arc::new(Mutex::new(Vec::new()));
        let stopping = Arc::clone(&stop);
        let observed = Arc::clone(&lines);
        let worker = thread::spawn(move || {
            while !stopping.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => Self::answer(stream, &observed),
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            base,
            stop,
            lines,
            worker: Some(worker),
        }
    }

    fn answer(mut stream: TcpStream, lines: &Mutex<Vec<String>>) {
        // An accepted socket inherits the listener's non-blocking mode on
        // macOS and the BSDs: a read before the request arrived returned
        // `WouldBlock`, and the connection was closed unanswered.
        if stream.set_nonblocking(false).is_err()
            || stream
                .set_write_timeout(Some(Duration::from_millis(250)))
                .is_err()
        {
            return;
        }
        let until = Instant::now() + Duration::from_secs(1);
        let mut bytes = Vec::new();
        let mut buffer = [0u8; 1024];
        while bytes.len() < 16 * 1024 {
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() || stream.set_read_timeout(Some(remaining)).is_err() {
                return;
            }
            let Ok(count) = stream.read(&mut buffer) else {
                return;
            };
            if count == 0 {
                return;
            }
            bytes.extend_from_slice(&buffer[..count]);
            if bytes.windows(4).any(|part| part == b"\r\n\r\n") {
                break;
            }
        }
        let first = String::from_utf8_lossy(&bytes)
            .lines()
            .next()
            .unwrap_or_default()
            .to_owned();
        lines.lock().unwrap().push(first);
        let _ = stream.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
        );
    }

    /// A round trip proves the recorder is alive before and after teardown.
    fn probe(&self, path: &str) {
        let response =
            crate::transport::fetch_blocking(&ehttp::Request::get(format!("{}{path}", self.base)))
                .unwrap();
        assert_eq!(response.status, 200);
        assert!(
            self.lines
                .lock()
                .unwrap()
                .iter()
                .any(|line| line.starts_with(&format!("GET {path} ")))
        );
    }

    fn assert_no_departure(&self) {
        self.probe("/after-shutdown");
        let lines = self.lines.lock().unwrap();
        assert!(
            !lines
                .iter()
                .any(|line| line.starts_with("POST /lobby/depart ")),
            "closing the app must preserve its hosted chair: {lines:?}"
        );
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let result = worker.join();
            if !thread::panicking() {
                result.expect("the owned HTTP recorder exited cleanly");
            }
        }
    }
}

fn seated_app(gateway: &Gateway) -> App {
    let mut app = headless();
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.gateway.clone_from(&gateway.base);
        state.lobby.apply(LobbyEvent::Seated(SeatHandover {
            game_id: "shutdown-game".to_owned(),
            seat: 0,
            seat_token: "synthetic-seat".to_owned(),
            local: false,
        }));
        // A real host would dial this handover. This test needs only the
        // signed-in lobby and its actual plugin lifecycle, not a game server.
        state.connected = true;
    }
    phase(&mut app, DuelPhase::Playing);
    assert_eq!(
        app.world().resource::<LobbyState>().lobby.token(),
        Some("tok")
    );
    gateway.probe("/before-shutdown");
    app
}

#[test]
fn closing_the_native_window_does_not_depart_the_hosted_game() {
    let gateway = Gateway::new();
    let mut app = seated_app(&gateway);
    // WindowPlugin's real close/exit systems, without Winit or an OS window.
    app.add_plugins(bevy::window::WindowPlugin::default());
    let window = app
        .world_mut()
        .query_filtered::<Entity, With<bevy::window::PrimaryWindow>>()
        .single(app.world())
        .unwrap();
    app.world_mut()
        .write_message(bevy::window::WindowCloseRequested { window });
    app.update();
    assert!(
        app.world()
            .entity(window)
            .contains::<bevy::window::ClosingWindow>()
    );
    // Bevy marks ClosingWindow first and despawns it on the following frame.
    app.update();
    assert_eq!(app.should_exit(), Some(AppExit::Success));
    drop(app);
    gateway.assert_no_departure();
}

#[test]
fn clearing_the_world_without_an_exit_message_preserves_the_hosted_game() {
    let gateway = Gateway::new();
    let mut app = seated_app(&gateway);
    assert!(app.world().resource::<Messages<AppExit>>().is_empty());
    // This is exactly Winit's exiting callback, including macOS Quit where
    // no AppExit message need reach a schedule before resources are dropped.
    app.world_mut().clear_all();
    assert!(!app.world().contains_resource::<LobbyState>());
    drop(app);
    gateway.assert_no_departure();
}

/// The chat's state waits two seconds for the next change. A phone may end
/// the client before they are over, once it is off the screen.
#[test]
fn the_chats_state_is_written_before_the_client_can_end() {
    let mut app = headless();
    let written = |app: &mut App| {
        app.update();
        app.world_mut()
            .resource_mut::<crate::social::SocialHost>()
            .state_file_for_test()
    };
    assert_eq!(written(&mut app), None);
    assert_eq!(written(&mut app), None, "it waits");
    app.world_mut()
        .write_message(bevy::window::AppLifecycle::Suspended);
    assert_eq!(written(&mut app).as_deref(), Some(&b"state"[..]));
}

/// A deleted deck waits six seconds for its Undo. The client's last frame
/// does not wait with it, and is not over before the gateway has heard.
#[test]
fn a_deletion_is_sent_before_the_client_can_end() {
    type Leave = fn(&mut World);
    let ways: [Leave; 2] = [
        |world| {
            world.write_message(AppExit::Success);
        },
        |world| {
            world.write_message(bevy::window::AppLifecycle::WillSuspend);
            world.write_message(bevy::window::AppLifecycle::Suspended);
        },
    ];
    for leave in ways {
        let gateway = Gateway::new();
        let deletions = || {
            let lines = gateway.lines.lock().unwrap();
            let gone = |line: &&String| line.starts_with("DELETE /decks/d1 ");
            lines.iter().filter(gone).count()
        };
        let mut app = headless();
        stocked(&mut app);
        app.update();
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.gateway.clone_from(&gateway.base);
        }
        to_decks(&mut app);
        press(&mut app, Press::Decks(DecksPress::Delete(0)));
        app.update();
        assert_eq!(deletions(), 0, "it has its Undo");

        leave(app.world_mut());
        app.update();
        assert_eq!(deletions(), 1);
        let state = app.world().resource::<LobbyState>();
        assert!(state.undo.is_none());
        assert_eq!(state.lobby.staged_delete(), None);
        // A phone's player may come back.
        app.update();
        app.update();
        assert_eq!(deletions(), 1);
    }
}

/// Off a phone's screen the wait ends with the answer about that deck and with
/// no other, at Central's account too. One that comes after the wait is over
/// is heard when the client is back.
#[test]
fn leaving_the_screen_waits_for_the_deletion_s_own_answer() {
    let answers = |mailbox: &Mailbox| {
        let replies = mailbox.0.lock().unwrap();
        let about_the_library = |reply: &&Reply| matches!(reply, Reply::LibrarySession(..));
        replies.iter().filter(about_the_library).count()
    };
    for (takes, in_time) in [(300, true), (1300, false)] {
        let mut app = headless();
        stocked(&mut app);
        let jobs = {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            super::central::queued_for_test(&mut state)
        };
        stocked(&mut app);
        to_decks(&mut app);
        press(&mut app, Press::Decks(DecksPress::Delete(0)));
        app.update();
        while jobs.try_recv().is_ok() {}
        let mailbox = app.world().resource::<Mailbox>().clone();
        mailbox.0.lock().unwrap().clear();

        let other = mailbox.clone();
        let account = thread::spawn(move || {
            let mut asked = jobs.recv_timeout(Duration::from_secs(5)).ok();
            let seats = LobbyEvent::Seats(baylee_client_core::lobby::resume::Listing::default());
            other.0.lock().unwrap().push(Reply::Event(seats));
            thread::sleep(Duration::from_millis(takes));
            // It knows no such deck, and says so without asking Central. What
            // asks Central gets no answer.
            let mut clerk = baylee_account::clerk::far::Far::new(|_| {}).clerk();
            while let Some(job) = asked {
                bevy::tasks::block_on(bevy::tasks::poll_once(job(&mut clerk)));
                asked = jobs.recv_timeout(Duration::from_millis(50)).ok();
            }
        });
        app.world_mut()
            .write_message(bevy::window::AppLifecycle::WillSuspend);
        let left = Instant::now();
        app.update();
        assert!(left.elapsed() >= Duration::from_millis(takes.min(1000)));
        assert_eq!(answers(&mailbox), usize::from(in_time));
        account.join().unwrap();
        let late = |app: &App| app.world().resource::<LobbyState>().late_mail.len();
        assert_eq!(late(&app), usize::from(!in_time));

        // What a gateway that is not there answered in the meantime would be
        // said over it.
        mailbox
            .0
            .lock()
            .unwrap()
            .retain(|reply| matches!(reply, Reply::LibrarySession(..)));
        app.world_mut()
            .resource_mut::<LobbyState>()
            .lobby
            .clear_status();
        app.update();
        assert_eq!((late(&app), answers(&mailbox)), (0, 0));
        let said = app.world().resource::<LobbyState>().lobby.status();
        assert_eq!(said, Phrase::LibraryReadFailed.text(Lang::En));
    }
}
