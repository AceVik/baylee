//! A loopback gateway exercises the same worker, authentication headers and
//! Bevy transitions as the desktop client without a renderer or a real login.
mod upgrade;

use super::{Destination, EncounterPresentation, Fault, LobbyShown, Visit, install_bridge, link};
use crate::{DuelCommand, DuelPhase, InstalledHost, LobbyState, OpeningFormat};
use baylee_client_core::lobby::LobbyEvent;
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::{
    Actor, Appearance, Character, ChatChannel, ChatMessage, Command, Event, Exit, Hero, MAX_FRAME,
    Point, Rival, Snapshot, VERSION, Words, Zone, wire,
};
use bevy::prelude::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};
use tungstenite::Message;

const TIMEOUT: Duration = Duration::from_secs(5);

#[test]
fn adventure_asks_the_existing_report_desk_once() {
    use crate::report::ReportDesk;
    use baylee_client_world_ui::RequestReport;
    let mut app = App::new();
    app.init_resource::<ReportDesk>()
        .add_message::<RequestReport>()
        .add_systems(Update, super::request_report);
    app.world_mut().write_message(RequestReport);
    app.update();
    assert!(app.world().resource::<ReportDesk>().asked);
    app.world_mut().resource_mut::<ReportDesk>().asked = false;
    app.update();
    assert!(!app.world().resource::<ReportDesk>().asked);
}

fn accept(listener: &TcpListener) -> TcpStream {
    let start = Instant::now();
    loop {
        match listener.accept() {
            Ok((socket, _)) => {
                socket.set_nonblocking(false).unwrap();
                socket.set_read_timeout(Some(TIMEOUT)).unwrap();
                socket.set_write_timeout(Some(TIMEOUT)).unwrap();
                return socket;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(start.elapsed() < TIMEOUT, "expected a local connection");
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(error) => panic!("loopback: {error}"),
        }
    }
}

fn request(listener: &TcpListener, path: &str, credential: &str) -> (TcpStream, Vec<u8>) {
    let socket = accept(listener);
    let mut request = BufReader::new(&socket);
    let mut line = String::new();
    request.read_line(&mut line).unwrap();
    assert!(line.starts_with(path));
    let expected = format!("Authorization: Bearer {credential}");
    let mut authorized = false;
    let mut length = 0;
    loop {
        line.clear();
        assert_ne!(request.read_line(&mut line).unwrap(), 0);
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        authorized |= line.eq_ignore_ascii_case(&expected);
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("Content-Length")
        {
            length = value.trim().parse().unwrap();
        }
    }
    assert!(authorized);
    let mut body = vec![0; length];
    request.read_exact(&mut body).unwrap();
    (socket, body)
}

fn respond(mut socket: TcpStream, status: &str, body: &[u8]) {
    write!(
        socket,
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        body.len()
    )
    .unwrap();
    socket.write_all(body).unwrap();
}

fn response(listener: &TcpListener, path: &str, credential: &str, body: &[u8]) {
    let (socket, _) = request(listener, path, credential);
    respond(socket, "200 OK", body);
}

fn step_until(app: &mut App, done: impl Fn(&World) -> bool) {
    let start = Instant::now();
    while !done(app.world()) {
        assert!(start.elapsed() < TIMEOUT, "Adventure transition timed out");
        app.update();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn desktop(listener: &TcpListener) -> App {
    let mut app = App::new();
    let mut lobby = LobbyState::from_settings(crate::settings::ClientSettings::default());
    lobby.gateway = format!("http://{}/", listener.local_addr().unwrap());
    lobby.lobby.set_gateway_ready(true);
    lobby.lobby.apply(LobbyEvent::LoggedIn {
        token: "fixture".into(),
        username: None,
    });
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .init_state::<DuelPhase>()
        .init_state::<Destination>()
        .add_computed_state::<LobbyShown>()
        .add_message::<DuelCommand>()
        .add_message::<OpeningFormat>()
        .init_resource::<crate::lobby::Mailbox>()
        .insert_resource(lobby);
    install_bridge(&mut app);
    app
}

fn dial(app: &mut App, listener: &TcpListener) {
    app.update();
    assert!(!app.world().resource::<LobbyState>().can_adventure());
    let status = baylee_world_protocol::Status {
        version: VERSION,
        online: true,
    };
    response(
        listener,
        "GET /world/status HTTP/",
        "fixture",
        &baylee_world_protocol::wire::encode(&status).unwrap(),
    );
    step_until(app, |world| world.resource::<LobbyState>().can_adventure());
    app.world_mut()
        .resource_mut::<LobbyState>()
        .adventure
        .requested = true;
    app.update();
    app.update();
    assert!(!app.world().contains_resource::<State<LobbyShown>>());
}

#[allow(clippy::result_large_err)] // tungstenite's callback signature
fn connected_desktop() -> (App, TcpListener, tungstenite::WebSocket<TcpStream>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut app = desktop(&listener);
    dial(&mut app, &listener);
    let peer = tungstenite::accept_hdr(
        accept(&listener),
        |request: &tungstenite::handshake::server::Request, reply| {
            let expected = format!("/world/ws?version={VERSION}");
            assert_eq!(request.uri(), expected.as_str());
            assert!(request.headers()["Authorization"] == "Bearer fixture");
            Ok(reply)
        },
    )
    .unwrap();
    (app, listener, peer)
}

fn saved_hero() -> Hero {
    Hero {
        id: uuid::Uuid::now_v7(),
        name: "Sivra".into(),
        appearance: Appearance::default(),
        starter: 1,
        zone: Zone::Dungeon,
    }
}

fn send_event(peer: &mut tungstenite::WebSocket<TcpStream>, event: &Event) {
    peer.send(Message::Binary(wire::encode(event).unwrap().into()))
        .unwrap();
}

fn read_command(peer: &mut tungstenite::WebSocket<TcpStream>) -> Command {
    let Message::Binary(payload) = peer.read().unwrap() else {
        panic!("expected a binary Adventure command");
    };
    wire::decode(&payload).unwrap()
}

#[test]
fn returning_player_can_select_a_hero_from_the_first_socket_event() {
    let (mut app, _, mut peer) = connected_desktop();
    let hero = saved_hero();
    let roster = Event::Roster(vec![hero.clone()]);
    app.world_mut().resource_mut::<Visit>().attempts = 2;
    send_event(&mut peer, &roster);
    step_until(&mut app, |world| {
        world.resource::<WorldClient>().phase == Phase::Editor
    });
    assert_eq!(app.world().resource::<Visit>().attempts, 0);
    let mut client = app.world_mut().resource_mut::<WorldClient>();
    let id = hero.id;
    assert_eq!(client.selected, Some(id));
    assert_eq!(client.roster, [hero]);
    client.send(Command::Select(id));
    app.update();
    assert_eq!(read_command(&mut peer), Command::Select(id));
}

#[test]
fn discovered_gateway_handles_editor_then_logout_revokes_the_socket() {
    let (mut app, _, mut peer) = connected_desktop();
    send_event(&mut peer, &Event::Create);
    step_until(&mut app, |world| {
        world.resource::<WorldClient>().phase == Phase::Editor
    });
    let create = Command::CreateNamed {
        name: "Runa".into(),
        appearance: Appearance::default(),
        starter: 1,
    };
    app.world_mut()
        .resource_mut::<WorldClient>()
        .send(create.clone());
    app.update();
    assert_eq!(read_command(&mut peer), create);
    live_chat(&mut app, &mut peer);
    app.world_mut()
        .resource_mut::<WorldClient>()
        .send(Command::Travel);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .lobby
        .sign_out();
    app.update();
    app.update();
    assert!(app.world().contains_resource::<State<LobbyShown>>());
    assert!(app.world().resource::<Visit>().link.is_none());
    assert!(!app.world().resource::<LobbyState>().can_adventure());
    let client = app.world().resource::<WorldClient>();
    assert_eq!(client.phase, Phase::Off);
    assert!(client.outbox.is_empty() && client.view.is_none());
    assert!(client.chat.is_empty() && client.log.is_empty());
    assert!(matches!(peer.read(), Ok(Message::Close(_))));
}

fn live_chat(app: &mut App, peer: &mut tungstenite::WebSocket<TcpStream>) {
    let view = settlement();
    send_event(peer, &view);
    step_until(app, |world| {
        world.resource::<WorldClient>().phase == Phase::Exploring
    });
    let channel = ChatChannel::Zone;
    let text = "Wo ist das Tor?";
    let mut client = app.world_mut().resource_mut::<WorldClient>();
    let author = client.view.as_ref().unwrap().me.id;
    client.send(Command::Chat {
        channel,
        text: text.into(),
    });
    app.update();
    assert!(matches!(read_command(peer),
        Command::Chat { channel: ChatChannel::Zone, text: line } if line == text));
    assert!(app.world().resource::<WorldClient>().chat.is_empty());
    let event = Event::Chat(ChatMessage {
        channel,
        author,
        name: "Rin".into(),
        tag: "0001".into(),
        text: text.into(),
    });
    send_event(peer, &event);
    step_until(app, |world| {
        world.resource::<WorldClient>().chat_received == 1
    });
    let client = app.world().resource::<WorldClient>();
    assert_eq!(client.chat[0].text, text);
    assert_eq!(client.log.len(), 1);
}

#[test]
fn a_late_ordinary_chair_returns_control_to_the_lobby_without_changing_account() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    for playing in [true, false] {
        let mut app = desktop(&listener);
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let visit = Visit {
            session: state.world_session(),
            ..default()
        };
        assert!(visit.current(&state));
        let game_id = uuid::Uuid::now_v7().to_string();
        state.lobby.resume_seat(&game_id, playing);
        state.lobby.apply(LobbyEvent::Seated(
            baylee_client_core::lobby::SeatHandover {
                game_id,
                seat: 0,
                seat_token: "fixture".into(),
                local: false,
            },
        ));
        assert_eq!(visit.session, state.world_session());
        assert!(!visit.current(&state));
    }
}

fn bellkeeper_ticket(game: &str, token: &str, seat: u8) -> Event {
    Event::Seat {
        game: game.into(),
        token: token.into(),
        seat,
        reinforcements: Vec::new(),
        rival: Rival {
            zone: Zone::Dungeon,
            name: Words {
                de: "Glockenhüter".into(),
                en: "Bellkeeper".into(),
            },
        },
    }
}

#[test]
fn malformed_events_and_untrusted_route_ids_are_rejected_before_handoff() {
    let check = |event: Event| link::decode(&wire::encode(&event).unwrap());
    assert!(check(Event::Dialogue(0)).is_err());
    assert!(check(Event::Roster(vec![])).is_err());
    assert!(link::decode(br#""Create""#).is_err());
    assert!(link::decode(&vec![0; MAX_FRAME + 1]).is_err());
    let ticket = |game: &str, token: &str, seat: u8| check(bellkeeper_ticket(game, token, seat));
    let game = uuid::Uuid::now_v7().to_string();
    let token = "a".repeat(64);
    assert!(ticket(&game, &token, 3).is_ok());
    assert!(ticket("../other", &token, 0).is_err());
    assert!(ticket(&game, &token, 4).is_err());
    assert!(ticket(&game, "invalid", 0).is_err());
    assert!(check(Event::Watch { game }).is_ok());
    assert!(
        check(Event::Watch {
            game: "../other".into()
        })
        .is_err()
    );
}

fn settlement() -> Event {
    let id = uuid::Uuid::now_v7();
    let appearance = Appearance::default();
    let at = Point::default();
    Event::View(Box::new(Snapshot {
        routes: baylee_world_protocol::RegionMap::new([
            (Zone::Town, Zone::Forest),
            (Zone::Forest, Zone::Town),
        ]),
        me: Character {
            name: String::new(),
            rpg: baylee_world_protocol::rpg::Rpg::default(),
            decks: default(),
            archived_decks: default(),
            met: vec![],
            tale: vec![],
            id,
            revision: 8,
            appearance,
            starter: 1,
            zone: Zone::Forest,
            at,
            gold: 42,
            inventory: vec![],
            bag: vec![],
            cards: vec![],
            drops: vec![],
            portal: None,
            equipped: vec![],
            completed: vec![],
            active: Some(2),
            won: true,
            earned: false,
            victories: 3,
        },
        actors: vec![Actor {
            id,
            name: "Rin".into(),
            appearance,
            equipped: vec![],
            at,
            busy: false,
        }],
        obstacles: vec![],
        scenery: vec![],
        exits: vec![Exit {
            at,
            edge: at,
            to: Zone::Town,
        }],
        exit: at,
        npcs: vec![],
        enemy_setup: vec![],
        enemy_rpg: vec![],
        quest_zone: None,
        quest: None,
        party: vec![],
        arenas: vec![],
        invitation: None,
        proposal: None,
        trade: None,
        battling: false,
        paused: false,
    }))
}

#[test]
fn scoped_builder_saves_to_the_same_world_socket_and_preserves_a_later_edit() {
    use crate::lobby::BuildPress;
    use baylee_client_core::deckbuilder::Zone as List;

    let (mut app, _, mut peer) = connected_desktop();
    let mut event = settlement();
    send_event(&mut peer, &event);
    step_until(&mut app, |world| {
        world.resource::<WorldClient>().phase == Phase::Exploring
    });
    let position = |app: &App| app.world().resource::<crate::quality::WorldPosition>().0;
    assert!(position(&app).is_some());
    app.world_mut().resource_mut::<WorldClient>().deck_builder = true;
    step_until(&mut app, |world| {
        world.contains_resource::<State<LobbyShown>>()
    });
    assert!(position(&app).is_none());
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert!(super::decks::active(&state));
    let deck = state.lobby.builder_mut();
    let forest = deck
        .pool()
        .iter()
        .position(|row| row.name == "Forest")
        .unwrap();
    assert!(deck.add(forest, List::Main));
    assert!(super::decks::press(&mut state, BuildPress::SaveDeck));
    app.update();
    let Command::SaveDeck { slot, counts } = read_command(&mut peer) else {
        panic!("expected an Adventure save")
    };
    assert_eq!(slot, 1);
    assert_eq!(counts[0], 1);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert!(state.lobby.builder_mut().add(forest, List::Main));
    assert!(super::decks::press(&mut state, BuildPress::CloseBuilder));
    let Event::View(ref mut view) = event else {
        unreachable!()
    };
    view.me.decks[1] = counts;
    view.me.revision += 1;
    send_event(&mut peer, &event);
    step_until(&mut app, |world| {
        world
            .resource::<WorldClient>()
            .view
            .as_ref()
            .is_some_and(|v| v.me.revision == 9)
    });
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    assert!(state.lobby.builder().dirty());
    assert_eq!(state.lobby.builder().count_of(forest, List::Main), 2);
    assert!(super::decks::press(&mut state, BuildPress::CloseBuilder));
    assert!(state.confirm_leave);
    assert!(super::decks::press(&mut state, BuildPress::DiscardAndLeave));
    step_until(&mut app, |world| {
        !world.contains_resource::<State<LobbyShown>>()
    });
    let state = app.world().resource::<LobbyState>();
    assert!(!state.lobby.scoped_builder());
    assert!(state.lobby.builder().entries(List::Main).is_empty());
    let client = app.world().resource::<WorldClient>();
    assert!(!client.deck_builder);
    assert_eq!(client.view.as_ref().unwrap().me.decks[1][0], 1);
}

#[test]
fn expedition_builder_saves_the_full_fixed_size_list_with_its_commander() {
    use crate::lobby::BuildPress;
    use baylee_client_core::deckbuilder::Zone as List;
    use baylee_world_protocol::decks::expedition as ex;

    let (mut app, _, mut peer) = connected_desktop();
    let mut event = settlement();
    let Event::View(ref mut view) = event else {
        unreachable!()
    };
    let slot = 0;
    let initial = ex::starter(slot, 40).unwrap();
    view.me.starter = slot;
    view.me.decks = [0, 1, 2].map(|index| ex::starter(index, 40).unwrap().to_vec());
    assert!(view.valid(), "the realm converts all three slots together");
    send_event(&mut peer, &event);
    step_until(&mut app, |world| {
        world.resource::<WorldClient>().phase == Phase::Exploring
    });
    app.world_mut().resource_mut::<WorldClient>().deck_builder = true;
    step_until(&mut app, |world| {
        world.contains_resource::<State<LobbyShown>>()
    });
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let deck = state.lobby.builder_mut();
    assert!(deck.expedition() && deck.saveable());
    assert_eq!(deck.counts().main, 40);
    let leader = usize::from(ex::commander(slot).unwrap());
    let fixed = deck.slot_of(ex::CARDS[leader]).unwrap();
    assert!(!deck.remove(fixed, List::Main));
    let land = usize::from(ex::basic(slot).unwrap());
    let basic = deck.slot_of(ex::CARDS[land]).unwrap();
    assert!(deck.remove(basic, List::Main));
    assert!(!deck.saveable());
    let alternative = (0..deck.pool().len())
        .find(|&at| deck.count_of(at, List::Main) == 0 && deck.can_add(at, List::Main))
        .expect("an unlocked legal spell outside the starter");
    assert!(deck.add(alternative, List::Main));
    assert!(super::decks::press(&mut state, BuildPress::SaveDeck));
    app.update();
    let Command::SaveDeck { slot: sent, counts } = read_command(&mut peer) else {
        panic!("expected an Expedition save")
    };
    assert_eq!(sent, slot);
    assert_eq!(counts.len(), ex::CARDS.len());
    assert_eq!(ex::size(&counts), Some(40));
    assert_eq!(counts[leader], 1);
    assert_eq!(counts[land], initial[land] - 1);
}

#[test]
fn roster_on_reconnect_waits_for_the_open_table_to_close() {
    use bevy::ecs::system::RunSystemOnce as _;
    let mut app = App::new();
    let mut visit = Visit {
        battling: true,
        ..default()
    };
    let mut client = WorldClient {
        phase: Phase::Duel,
        ..default()
    };
    let hero = saved_hero();
    let id = hero.id;
    visit.project(
        &mut client,
        &mut app.world_mut().commands(),
        "",
        "",
        Event::Roster(vec![hero]),
    );
    assert_eq!(client.phase, Phase::Duel);
    assert!(!visit.battling);
    app.insert_resource(client).insert_resource(visit);
    app.world_mut()
        .run_system_once(super::return_from_table)
        .unwrap();
    let client = app.world().resource::<WorldClient>();
    assert_eq!(client.phase, Phase::Editor);
    assert_eq!(client.selected, Some(id));
}

#[test]
fn each_encounter_opens_its_local_stage_only_once() {
    use crate::feltmat::{ActiveTableTheme, Landscape, TableTheme};
    use bevy::ecs::system::RunSystemOnce as _;
    for (zone, place) in [
        (Zone::Town, Landscape::Town),
        (Zone::Forest, Landscape::Forest),
        (Zone::Dungeon, Landscape::Vault),
    ] {
        let mut world = World::new();
        world.insert_resource(Visit {
            last_game: Some(uuid::Uuid::now_v7().to_string()),
            presentation: Some(EncounterPresentation {
                rival: Rival {
                    zone,
                    name: Words {
                        de: "Eule".into(),
                        en: "Owl".into(),
                    },
                },
                reinforcements: Vec::new(),
            }),
            ..default()
        });
        world.insert_resource(WorldClient {
            phase: Phase::Duel,
            german: true,
            ..default()
        });
        world.init_resource::<crate::Duel>();
        world.init_resource::<ActiveTableTheme>();
        world.run_system_once(super::encounter_table).unwrap();
        assert_eq!(
            world.resource::<ActiveTableTheme>().0,
            TableTheme::Adventure(place)
        );
        assert!(world.resource::<Visit>().presentation.is_none());
        world
            .run_system_once(crate::feltmat::reset_table_theme)
            .unwrap();
        world.run_system_once(super::encounter_table).unwrap();
        assert_eq!(world.resource::<ActiveTableTheme>().0, TableTheme::Standard);
    }
}

#[test]
fn a_seat_opens_the_real_table_host_only_once_and_uses_its_own_credential() {
    use bevy::ecs::system::RunSystemOnce as _;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut app = desktop(&listener);
    let gateway = app.world().resource::<LobbyState>().gateway.clone();
    let mut visit = Visit::default();
    let mut client = WorldClient {
        phase: Phase::Exploring,
        ..default()
    };
    let token = "b".repeat(64);
    let ticket = bellkeeper_ticket(&uuid::Uuid::now_v7().to_string(), &token, 1);
    visit.project(
        &mut client,
        &mut app.world_mut().commands(),
        &gateway,
        "fixture",
        ticket.clone(),
    );
    app.world_mut().flush();
    assert_eq!(client.phase, Phase::Duel);
    assert!(app.world().contains_resource::<InstalledHost>());
    assert_eq!(
        visit.presentation.as_ref().unwrap().rival.zone,
        Zone::Dungeon
    );
    response(
        &listener,
        &format!("POST {} HTTP/", baylee_protocol::WS_TICKET_PATH),
        &token,
        b"{}",
    );
    visit.project(
        &mut client,
        &mut app.world_mut().commands(),
        &gateway,
        "fixture",
        settlement(),
    );
    assert_eq!(
        client.phase,
        Phase::Duel,
        "the table holds the result screen"
    );
    app.insert_resource(client).insert_resource(visit);
    app.world_mut()
        .run_system_once(super::return_from_table)
        .unwrap();
    let mut client = app.world_mut().remove_resource::<WorldClient>().unwrap();
    let mut visit = app.world_mut().remove_resource::<Visit>().unwrap();
    assert_eq!(client.phase, Phase::Exploring);
    assert_eq!(client.view.as_ref().unwrap().me.gold, 42);
    assert!(!visit.battling);
    visit.project(
        &mut client,
        &mut app.world_mut().commands(),
        &gateway,
        "fixture",
        ticket,
    );
    app.world_mut().flush();
    assert_eq!(client.phase, Phase::Exploring);
    assert_eq!(app.world().resource::<Messages<DuelCommand>>().len(), 1);
}

fn begin_watching(
    app: &mut App,
    listener: &TcpListener,
    peer: &mut tungstenite::WebSocket<TcpStream>,
    game: &str,
) -> TcpStream {
    app.init_resource::<crate::Duel>()
        .init_resource::<crate::feltmat::ActiveTableTheme>()
        .add_systems(Update, |host: Option<ResMut<InstalledHost>>| {
            if let Some(mut host) = host {
                drop(host.0.poll());
            }
        });
    send_event(peer, &settlement());
    step_until(app, |world| {
        world.resource::<WorldClient>().phase == Phase::Exploring
    });
    send_event(peer, &Event::Watch { game: game.into() });
    step_until(app, World::contains_resource::<InstalledHost>);
    let world = app.world_mut();
    assert!(world.resource::<InstalledHost>().0.watching());
    assert_eq!(world.resource::<WorldClient>().phase, Phase::Duel);
    assert!(!world.resource::<Visit>().battling);
    assert!(world.resource::<Visit>().presentation.is_none());
    world
        .resource_mut::<NextState<DuelPhase>>()
        .set(DuelPhase::Opening);
    app.update();

    let (socket, body) = request(
        listener,
        &format!("POST {} HTTP/", baylee_protocol::WS_TICKET_PATH),
        "fixture",
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({"socket": "watch", "game": game})
    );
    socket
}

#[test]
#[allow(clippy::result_large_err)] // tungstenite's callback signature
fn watching_uses_the_gallery_and_returns_to_the_live_adventure_visit() {
    use bevy::ecs::system::RunSystemOnce as _;
    let (mut app, listener, mut peer) = connected_desktop();
    let game = uuid::Uuid::now_v7().to_string();
    let ticket = begin_watching(&mut app, &listener, &mut peer, &game);
    respond(ticket, "200 OK", br#"{"ticket":"adventure-fixture"}"#);

    let gallery = std::thread::scope(|scope| {
        let accepted = scope.spawn(|| {
            tungstenite::accept_hdr(
                accept(&listener),
                |request: &tungstenite::handshake::server::Request, reply| {
                    let path = baylee_protocol::watch_socket_path(&game, "adventure-fixture");
                    let path = baylee_protocol::with_game_types(&path);
                    assert_eq!(request.uri(), path.as_str());
                    assert!(!request.headers().contains_key("Authorization"));
                    Ok(reply)
                },
            )
            .unwrap()
        });
        step_until(&mut app, |_| accepted.is_finished());
        accepted.join().unwrap()
    });
    let mut latest = settlement();
    if let Event::View(view) = &mut latest {
        view.me.gold = 127;
    }
    send_event(&mut peer, &latest);
    step_until(&mut app, |world| {
        world
            .resource::<WorldClient>()
            .view
            .as_ref()
            .unwrap()
            .me
            .gold
            == 127
    });

    let world = app.world_mut();
    let mut duel = world.resource_mut::<crate::Duel>();
    duel.watching = true;
    crate::input::menu_click(&mut duel, crate::hud::MenuAction::Concede, false);
    world
        .run_system_once(crate::hud::spectators::leave_watching)
        .unwrap();
    let messages = world.resource::<Messages<DuelCommand>>();
    assert!(
        messages
            .get_cursor()
            .read(messages)
            .any(|msg| matches!(msg, DuelCommand::Close))
    );
    world
        .resource_mut::<NextState<DuelPhase>>()
        .set(DuelPhase::Closed);
    app.update();
    let mut client = app.world_mut().resource_mut::<WorldClient>();
    assert_eq!(client.phase, Phase::Exploring);
    assert_eq!(client.view.as_ref().unwrap().me.gold, 127);
    client.send(Command::Travel);
    app.update();
    assert_eq!(read_command(&mut peer), Command::Travel);
    drop(gallery);
}

#[test]
fn an_expired_gallery_grant_closes_the_opening_table() {
    let (mut app, listener, mut peer) = connected_desktop();
    let game = uuid::Uuid::now_v7().to_string();
    let ticket = begin_watching(&mut app, &listener, &mut peer, &game);
    respond(ticket, "409 Conflict", b"{}");
    step_until(&mut app, |world| {
        world.resource::<WorldClient>().notice
            == Some(baylee_world_protocol::Notice::WatchUnavailable)
    });
    let messages = app.world().resource::<Messages<DuelCommand>>();
    assert!(
        messages
            .get_cursor()
            .read(messages)
            .any(|msg| matches!(msg, DuelCommand::Close))
    );
}

#[test]
fn an_assigned_seat_takes_over_an_open_gallery() {
    let (mut app, listener, mut peer) = connected_desktop();
    let watched = uuid::Uuid::now_v7().to_string();
    let watch_request = begin_watching(&mut app, &listener, &mut peer, &watched);
    let played = uuid::Uuid::now_v7().to_string();
    let token = "c".repeat(64);
    send_event(&mut peer, &bellkeeper_ticket(&played, &token, 0));
    step_until(&mut app, |world| {
        let messages = world.resource::<Messages<DuelCommand>>();
        messages
            .get_cursor()
            .read(messages)
            .any(|msg| matches!(msg, DuelCommand::Close))
    });
    assert!(app.world().resource::<InstalledHost>().0.watching());
    app.world_mut()
        .resource_mut::<NextState<DuelPhase>>()
        .set(DuelPhase::Closed);
    step_until(&mut app, |world| {
        !world.resource::<InstalledHost>().0.watching()
    });
    let (seat_request, body) = request(
        &listener,
        &format!("POST {} HTTP/", baylee_protocol::WS_TICKET_PATH),
        &token,
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
        serde_json::json!({"socket": "seat", "game": played})
    );
    respond(seat_request, "200 OK", b"{}");
    respond(watch_request, "409 Conflict", b"{}");
}

#[test]
fn interruption_drops_pending_intents_backs_off_and_preserves_a_running_table() {
    let mut visit = Visit::default();
    let mut client = WorldClient {
        phase: Phase::Duel,
        ..default()
    };
    client.send(Command::Travel);
    for delay in [1, 2, 4, 8, 16, 16] {
        visit.interrupt(&mut client, Duration::ZERO, Fault::Silent);
        assert_eq!(visit.next, Duration::from_secs(delay));
        assert_eq!(client.phase, Phase::Duel);
        assert!(client.outbox.is_empty());
    }
    visit.interrupt(
        &mut client,
        Duration::ZERO,
        Fault::Expired(baylee_client_core::Phrase::RefusalSessionEnded),
    );
    assert!(client.exit);
}
