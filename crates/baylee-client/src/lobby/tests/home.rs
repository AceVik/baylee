//! The painted home as the lobby has it: which windows show it, what the keys
//! walk, what can be pressed, and how one comes back to it.

use super::front_keys::{focused_id, press_key, tab};
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::header::HeaderPress;
use crate::lobby::home;
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::home::{Page, Place, Says, Stand, Why};
use bevy::window::PrimaryWindow;

/// Everything on the table, and somebody to play.
fn everything() -> Says {
    Says {
        stands: [Stand::Open; 6],
        tables: 2,
        page: Some(Page {
            name: "Wanderer".to_owned(),
            ..Page::default()
        }),
        ..Says::default()
    }
}

/// An account's lobby in a window of this size, with this on the table.
fn lobby(size: (f32, f32), says: Says) -> App {
    let mut app = headless();
    let mut window = Window::default();
    window.resolution.set(size.0, size.1);
    app.world_mut().spawn((window, PrimaryWindow));
    app.insert_resource(home::Staged(says));
    let film = app.world_mut().spawn(Node::default()).id();
    home::scene::stage(&mut app.world_mut().commands(), film);
    app.world_mut().flush();
    stocked(&mut app);
    settle(&mut app);
    app.update();
    app
}

fn resize(app: &mut App, size: (f32, f32)) {
    let mut windows = app.world_mut().query::<&mut Window>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution.set(size.0, size.1);
    }
    app.update();
    app.update();
}

/// The home's stops as they stand. What hangs there and is not laid out now,
/// like the calendar out of its season, is none.
fn stops(app: &mut App) -> Vec<&'static str> {
    let mut query = app.world_mut().query::<(Entity, &Stop)>();
    let world = app.world();
    let laid_out = |entity: Entity| {
        std::iter::successors(Some(entity), |e| {
            world.get::<ChildOf>(*e).map(ChildOf::parent)
        })
        .all(|e| {
            world
                .get::<Node>(e)
                .is_none_or(|n| n.display != Display::None)
        })
    };
    let mut ids: Vec<_> = query
        .iter(world)
        .filter(|(entity, stop)| stop.table == orders::HOME.name && laid_out(*entity))
        .map(|(_, stop)| stop.id)
        .collect();
    ids.sort_by_key(|id| orders::HOME.stops.iter().position(|at| at == id));
    ids
}

/// What pressing each place does now.
fn press_on(app: &mut App, place: Place) -> Option<Press> {
    let mut query = app.world_mut().query::<(&Stop, Option<&Press>)>();
    query
        .iter(app.world())
        .find(|(stop, _)| stop.table == orders::HOME.name && stop.id == place.id())
        .and_then(|(_, press)| press.copied())
}

fn hub(app: &App) -> Hub {
    app.world().resource::<LobbyState>().hub
}

fn in_front(app: &App) -> bool {
    home::in_front(app.world().resource::<LobbyState>())
}

#[test]
fn the_home_stands_in_large_windows_and_the_panels_in_small_ones() {
    let mut app = lobby((1280.0, 720.0), everything());
    assert!(in_front(&app));
    assert!(!presses(&mut app).contains(&Press::Play(PlayPress::CreateTable)));
    resize(&mut app, (1100.0, 700.0));
    assert!(!in_front(&app));
    assert!(stops(&mut app).is_empty(), "nothing of the home is left");
    assert!(presses(&mut app).contains(&Press::Play(PlayPress::CreateTable)));
    resize(&mut app, (1920.0, 1080.0));
    assert!(in_front(&app));
    assert!(!presses(&mut app).contains(&Press::Play(PlayPress::CreateTable)));
}

#[test]
fn the_keys_start_on_play_and_walk_the_table_and_then_the_beam() {
    let mut app = lobby((1280.0, 720.0), everything());
    let there = stops(&mut app);
    assert_eq!(
        there[..6],
        Place::ALL.map(Place::id),
        "every place, and the table before the beam"
    );
    for id in ["lobby", "decks", "gateway", "bell", "settings"] {
        assert!(there.contains(&id), "{id} is not on the beam: {there:?}");
    }
    assert_eq!(focused_id(&app), Some("play"));
    let mut walked = vec!["play"];
    for _ in 1..there.len() {
        tab(&mut app, false);
        walked.push(focused_id(&app).expect("a stop"));
    }
    assert_eq!(walked, there);
    tab(&mut app, false);
    assert_eq!(focused_id(&app), Some("play"), "and round again");
}

#[test]
fn the_arrows_go_over_the_table_and_up_onto_the_beam() {
    let mut app = lobby((1280.0, 720.0), everything());
    for (code, key, to) in [
        (KeyCode::ArrowRight, Key::ArrowRight, "tower"),
        (KeyCode::ArrowUp, Key::ArrowUp, "bell"),
        (KeyCode::ArrowRight, Key::ArrowRight, "settings"),
        (KeyCode::ArrowDown, Key::ArrowDown, "tower"),
        (KeyCode::ArrowRight, Key::ArrowRight, "tasks"),
        (KeyCode::ArrowLeft, Key::ArrowLeft, "tower"),
        (KeyCode::ArrowDown, Key::ArrowDown, "profile"),
        (KeyCode::ArrowLeft, Key::ArrowLeft, "adventure"),
        (KeyCode::ArrowUp, Key::ArrowUp, "ranked"),
        (KeyCode::ArrowUp, Key::ArrowUp, "lobby"),
        (KeyCode::ArrowDown, Key::ArrowDown, "play"),
    ] {
        press_key(&mut app, code, key, &[]);
        assert_eq!(focused_id(&app), Some(to), "{code:?}");
    }
}

#[test]
fn what_cannot_be_entered_is_read_but_not_pressed() {
    let mut says = everything();
    says.stands[Place::Ranked as usize] = Stand::Barred(Why::SignIn);
    says.stands[Place::Tower as usize] = Stand::Closed;
    says.stands[Place::Tasks as usize] = Stand::Barred(Why::Unreachable);
    says.stands[Place::Adventure as usize] = Stand::Missing;
    let mut app = lobby((1280.0, 720.0), says);
    let there = stops(&mut app);
    for place in [Place::Ranked, Place::Tasks] {
        assert!(there.contains(&place.id()), "{place:?} says why");
        assert_eq!(press_on(&mut app, place), None, "{place:?}");
    }
    // A closed tower stands dark, and its page can still be read.
    assert!(press_on(&mut app, Place::Tower).is_some());
    assert!(!there.contains(&Place::Adventure.id()), "it is not there");
    assert!(press_on(&mut app, Place::Play).is_some());
    // The keys do no more than the pointer does.
    tab(&mut app, false);
    assert_eq!(focused_id(&app), Some("ranked"));
    press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    assert!(in_front(&app), "Enter opened a place that is closed");
}

#[test]
fn a_press_beside_an_open_menu_only_closes_the_menu() {
    let mut app = lobby((1280.0, 720.0), everything());
    assert!(press_on(&mut app, Place::Play).is_some());
    press(&mut app, Press::Header(HeaderPress::Gateway));
    app.update();
    assert!(app.world().resource::<LobbyState>().header_menu.is_some());
    for place in Place::ALL {
        assert_eq!(press_on(&mut app, place), None, "{place:?} under a menu");
    }
}

/// The tables' own keys work from the home: they go to the page first.
#[test]
fn the_tables_keys_lead_from_the_home_to_the_tables() {
    let mut app = lobby((1280.0, 720.0), everything());
    press_key(&mut app, KeyCode::Slash, Key::Character("/".into()), &[]);
    assert_eq!(hub(&app), Hub::Tables);
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(in_front(&app));
    press_key(&mut app, KeyCode::KeyC, Key::Character("c".into()), &[]);
    assert_eq!(hub(&app), Hub::Tables);
    assert!(
        presses(&mut app).contains(&Press::Play(PlayPress::Open)),
        "the sheet that opens a table"
    );
}

#[test]
fn play_opens_the_tables_and_escape_comes_back_to_it() {
    let mut app = lobby((1280.0, 720.0), everything());
    press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    assert_eq!(hub(&app), Hub::Tables);
    assert!(!in_front(&app));
    assert!(presses(&mut app).contains(&Press::Play(PlayPress::CreateTable)));
    let left = stops(&mut app);
    assert!(left.is_empty(), "the page has its own stops: {left:?}");
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert_eq!(hub(&app), Hub::Play);
    assert!(in_front(&app));
    assert_eq!(focused_id(&app), Some("play"));
}
