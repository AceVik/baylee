//! What an update waits for, at a table, after one and after a start.

use super::*;
use crate::host::{DuelHost, HostMessage};
use baylee_client_core::lobby::gateway_info::GatewayInfo;
use baylee_client_core::lobby::{LobbyEvent, SeatHandover};
use baylee_core::ids::PlayerId;
use baylee_engine::choice::PlayerAction;
use baylee_update::apply::Install;
use baylee_update::plan::Os;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

const GAME: &str = "019e7e31-0000-7000-8000-000000000001";
const READY: &str = "99.0.0";

/// A table over a connection that stands as it is told.
struct Table(LinkState, bool);

impl DuelHost for Table {
    fn poll(&mut self) -> Vec<HostMessage> {
        Vec::new()
    }
    fn submit(&mut self, _: PlayerAction) {}
    fn ready(&mut self) {}
    fn seat(&self) -> PlayerId {
        PlayerId::new(0)
    }
    fn link(&self) -> LinkState {
        self.0
    }
    fn watching(&self) -> bool {
        self.1
    }
}

fn install() -> Install {
    static N: AtomicU32 = AtomicU32::new(0);
    let base = std::env::temp_dir().join(format!(
        "baylee-games-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&base).unwrap();
    Install {
        state: None,
        os: Os::Linux,
        base,
        program: "baylee-client".into(),
    }
}

/// A client signed in at `gateway` with an update ready.
fn client(install: &Install, gateway: &str) -> App {
    let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
    state.gateway = gateway.into();
    state.lobby.apply(LobbyEvent::LoggedIn {
        token: "fixture-session".into(),
        username: None,
    });
    let mut app = App::new();
    app.add_plugins((bevy::time::TimePlugin, bevy::state::app::StatesPlugin))
        .insert_state(DuelPhase::Closed)
        .insert_resource(state)
        .insert_resource(Games::beside(Some(install)))
        .insert_resource(UpdateNotice {
            shown: Some(Shown::Ready {
                version: READY.into(),
                page: String::new(),
            }),
            ..UpdateNotice::default()
        })
        .add_systems(Update, keep_the_games);
    app
}

/// Takes the seat at [`GAME`] over a connection that stands as `link`.
fn sit(app: &mut App, link: LinkState, watching: bool) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.enter_challenge(SeatHandover {
        game_id: GAME.into(),
        seat: 0,
        seat_token: "fixture-seat".into(),
        ..SeatHandover::default()
    });
    app.insert_resource(InstalledHost(Box::new(Table(link, watching))));
    phase(app, DuelPhase::Opening);
}

fn phase(app: &mut App, to: DuelPhase) {
    app.world_mut()
        .resource_mut::<NextState<DuelPhase>>()
        .set(to);
    app.update();
    app.update();
}

fn waits(app: &App) -> (bool, bool) {
    let world = app.world();
    let notice = world.resource::<UpdateNotice>().waits;
    assert_eq!(notice, world.resource::<Games>().waits());
    // What a client started now would make of the same folder.
    (notice, world.resource::<Games>().hold(|_| false))
}

/// A gateway that lists `running` as this account's seats, for as long as the
/// test runs, and counts how often it was asked.
fn gateway(running: &'static str) -> (String, Arc<AtomicU32>) {
    use std::io::{Read as _, Write as _};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let asked = Arc::new(AtomicU32::new(0));
    let count = Arc::clone(&asked);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = [0; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            assert!(request[..read].starts_with(b"GET /lobby/seats "));
            count.fetch_add(1, Ordering::SeqCst);
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{running}",
                running.len()
            );
        }
    });
    (address, asked)
}

fn until(app: &mut App, what: &str, done: impl Fn(&App) -> bool) {
    let end = std::time::Instant::now() + Duration::from_secs(60);
    while !done(app) {
        assert!(std::time::Instant::now() < end, "{what}");
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// From the opening table to the result, whatever the connection does, and
/// after a kill in the middle: the game is written down until it is over.
#[test]
fn a_networked_game_holds_the_update_until_its_result() {
    let install = install();
    let mut app = client(&install, "http://127.0.0.1:1");
    app.update();
    assert_eq!(waits(&app), (false, false));
    for link in [LinkState::Connecting, LinkState::Up, LinkState::Down] {
        sit(&mut app, link, false);
        assert_eq!(waits(&app), (true, true), "{link:?}");
        phase(&mut app, DuelPhase::Playing);
        assert_eq!(waits(&app), (true, true), "{link:?}");
    }
    // The client is killed there. The next one, at the front door, waits too.
    let again = Games::beside(Some(&install));
    assert!(again.waits());
    phase(&mut app, DuelPhase::Finished);
    assert_eq!(waits(&app), (false, false));
    phase(&mut app, DuelPhase::Closed);
    assert_eq!(waits(&app), (false, false));
    assert!(!Games::beside(Some(&install)).waits());
    let _ = std::fs::remove_dir_all(install.base);
}

/// A game against the house in this client resumes from its record, and who
/// only watches has no seat: neither holds anything back.
#[test]
fn a_house_game_and_a_spectator_hold_nothing() {
    let install = install();
    let mut app = client(&install, "http://127.0.0.1:1");
    for (link, watching) in [(LinkState::Local, false), (LinkState::Up, true)] {
        sit(&mut app, link, watching);
        assert_eq!(waits(&app), (false, false));
    }
    let _ = std::fs::remove_dir_all(install.base);
}

/// A table of another version than this client: the update may be what lets it
/// in, and waiting is not.
#[test]
fn a_table_that_refuses_this_version_holds_nothing() {
    let install = install();
    let mut app = client(&install, "http://127.0.0.1:1");
    sit(&mut app, LinkState::Refused { table: 9 }, false);
    assert_eq!(waits(&app), (false, false));
    let _ = std::fs::remove_dir_all(install.base);
}

/// Left at a running game, the client asks the gateway which seats it still
/// has, and the update waits for as long as this one is listed.
#[test]
fn the_gateway_says_when_a_game_this_client_left_is_over() {
    let install = install();
    let (address, asked) = gateway(
        r#"{"seats":[{"game_id":"019e7e31-0000-7000-8000-000000000001","seat":0,"playing":true},
        {"game_id":"019e7e31-0000-7000-8000-000000000002","seat":1,"playing":false}]}"#,
    );
    let mut app = client(&install, &address);
    until(&mut app, "the running game is heard of", |app| waits(app).0);
    assert_eq!(asked.load(Ordering::SeqCst), 1);
    // The gateway runs the update already and speaks this client's protocol:
    // the seat is there for the new version too.
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let info = |version: &str, protocol_version| {
        Probe::Known(GatewayInfo {
            version: version.into(),
            protocol_version,
            ..GatewayInfo::default()
        })
    };
    let ours = baylee_protocol::PROTOCOL_VERSION;
    state.probes.insert(address.clone(), info(READY, ours));
    app.update();
    assert_eq!(waits(&app), (false, true));
    // At the table itself nothing is installed all the same.
    sit(&mut app, LinkState::Up, false);
    assert!(waits(&app).0);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .probes
        .insert(address, info(READY, ours + 1));
    phase(&mut app, DuelPhase::Closed);
    assert!(waits(&app).0, "left in the middle of the game");
    until(&mut app, "asked again after the table", |_| {
        asked.load(Ordering::SeqCst) >= 2
    });

    // Another gateway says nothing about it, the same one that it is over.
    let (empty, _) = gateway(r#"{"seats":[]}"#);
    app.world_mut().resource::<Games>().change(|kept| {
        let games: Vec<_> = kept.games().to_vec();
        games.iter().fold(false, |_, sitting| {
            kept.over(&sitting.gateway, &sitting.game) && kept.sits(&empty, GAME, now())
        })
    });
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.gateway = empty;
    state.gateway_epoch += 1;
    until(&mut app, "nothing waits any more", |app| !waits(app).0);
    let _ = std::fs::remove_dir_all(install.base);
}

/// No update is ready: no gateway is asked, and a quit has nothing to say.
#[test]
fn without_an_update_nobody_is_asked() {
    let install = install();
    let (address, asked) = gateway(r#"{"seats":[]}"#);
    let mut app = client(&install, &address);
    app.world_mut().resource_mut::<UpdateNotice>().shown = None;
    for _ in 0..20 {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(asked.load(Ordering::SeqCst), 0);
    let _ = std::fs::remove_dir_all(install.base);
}

/// Two clients on one installation: the one that quits leaves the update for
/// the one at the table.
#[test]
fn a_game_of_another_client_on_this_installation_counts() {
    let install = install();
    let here = Games::beside(Some(&install));
    assert!(!here.at_exit());
    let there = Games::beside(Some(&install));
    there.change(|kept| kept.sits(RANKED, "m", now()));
    assert!(here.at_exit());
    there.change(|kept| kept.over(RANKED, "m"));
    assert!(!here.at_exit());
    let gone: PathBuf = install.base;
    let _ = std::fs::remove_dir_all(gone);
}
