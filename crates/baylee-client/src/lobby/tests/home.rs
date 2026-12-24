//! The painted home as the lobby has it: which windows show it, what the keys
//! walk, what can be pressed, and how one comes back to it.

use super::front_keys::{focused_id, press_key, tab};
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::lobby::header::HeaderPress;
use crate::lobby::home;
use crate::lobby::play::StepPage;
use crate::shellkit::focus::Stop;
use baylee_client_core::lobby::home::{Page, Place, Says, Stand, Why};
use baylee_client_core::lobby::play::Chip;
use bevy::input_focus::InputFocus;
use bevy::window::PrimaryWindow;

/// Everything on the table, and somebody to play.
fn everything() -> Says {
    Says {
        stands: [Stand::Open; 6],
        kinds: [Stand::Open; 3],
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
    app.insert_resource(home::Staged {
        says,
        ..home::Staged::default()
    });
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

/// The home's stops as they stand.
fn stops(app: &mut App) -> Vec<&'static str> {
    stops_of(app, &orders::HOME)
}

/// The stops of one table. What hangs there and is not laid out now, like
/// the calendar out of its season, is none.
fn stops_of(app: &mut App, table: &crate::shellkit::focus::TabOrder) -> Vec<&'static str> {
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
        .filter(|(entity, stop)| stop.table == table.name && laid_out(*entity))
        .map(|(_, stop)| stop.id)
        .collect();
    ids.sort_by_key(|id| table.stops.iter().position(|at| at == id));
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

fn in_step(app: &App) -> bool {
    home::in_step(app.world().resource::<LobbyState>())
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
    let state = app.world().resource::<LobbyState>();
    assert_eq!((state.hub, state.play.page), (Hub::Tables, StepPage::Step));
    assert!(state.play.unfolded, "the sheet has the search");
    assert_eq!(
        state.lobby.focus(),
        Field::Search,
        "the caret is in the search"
    );
    for _ in 0..4 {
        if in_front(&app) {
            break;
        }
        press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    }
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
    assert!(in_step(&app));
    assert!(presses(&mut app).contains(&Press::Play(PlayPress::CreateTable)));
    let left = stops(&mut app);
    assert!(left.is_empty(), "the page has its own stops: {left:?}");
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert_eq!(hub(&app), Hub::Play);
    assert!(in_front(&app));
    assert_eq!(focused_id(&app), Some("play"));
}

/// Tables that wait for a player, by name and chairs taken of four.
fn waiting(app: &mut App, tables: &[(&str, usize)]) {
    let games: Vec<GameSummary> = tables
        .iter()
        .map(|(name, taken)| GameSummary {
            id: format!("id-{name}"),
            name: (*name).to_owned(),
            state: "waiting".to_owned(),
            seats: (0..4)
                .map(|chair| GameSeat {
                    seat: chair,
                    taken: (chair as usize) < *taken,
                    ..GameSeat::default()
                })
                .collect(),
            ..GameSummary::default()
        })
        .collect();
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
    app.update();
    app.update();
}

/// The sheet's lines, as what their press leads to.
fn lines(app: &mut App) -> Vec<(u16, Press)> {
    let mut query = app.world_mut().query::<(&Stop, &Press)>();
    let mut lines: Vec<_> = query
        .iter(app.world())
        .filter(|(stop, _)| stop.table == orders::STEP.name && stop.id == "open")
        .map(|(stop, press)| (stop.item, *press))
        .collect();
    lines.sort_by_key(|(item, _)| *item);
    lines
}

fn step(app: &mut App) {
    press(app, Press::Hub(HubPress::Tab(Hub::Tables)));
    app.update();
    app.update();
    assert!(in_step(app));
}

/// A line for every table, the fullest first, and the whole line is the
/// press. They go with the step.
#[test]
fn the_sheet_has_a_line_for_every_open_table() {
    let mut app = lobby((1280.0, 720.0), everything());
    step(&mut app);
    assert!(lines(&mut app).is_empty(), "nobody waits");
    waiting(&mut app, &[("One", 1), ("Three", 3), ("Two", 2)]);
    assert_eq!(
        lines(&mut app),
        [(0, 1), (1, 2), (2, 0)].map(|(line, at)| (line, Press::Play(PlayPress::Join(at))))
    );
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    app.update();
    assert!(in_front(&app));
    assert!(lines(&mut app).is_empty(), "the sheet stayed on the home");
}

/// The keys start on the table, walk the three things, the lines and the
/// beam, and find the same things with the arrows.
#[test]
fn the_keys_walk_the_step() {
    let mut app = lobby((1280.0, 720.0), everything());
    waiting(&mut app, &[("One", 1), ("Two", 2)]);
    press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    app.update();
    assert_eq!(focused_id(&app), Some("table"));
    // The stop the keys are on, and its place among its like.
    let on = |app: &App| {
        let at = app.world().resource::<InputFocus>().get();
        at.and_then(|at| app.world().get::<Stop>(at))
            .map(|stop| (stop.id, stop.item))
    };
    let there = stops_of(&mut app, &orders::STEP);
    assert_eq!(
        there[..6],
        ["table", "draft", "house", "open", "open", "all"]
    );
    assert!(there.contains(&"back"), "{there:?}");
    for (code, key, to) in [
        (KeyCode::ArrowRight, Key::ArrowRight, ("draft", 0)),
        (KeyCode::ArrowRight, Key::ArrowRight, ("house", 0)),
        (KeyCode::ArrowDown, Key::ArrowDown, ("open", 0)),
        (KeyCode::ArrowDown, Key::ArrowDown, ("open", 1)),
        (KeyCode::ArrowDown, Key::ArrowDown, ("all", 0)),
        (KeyCode::ArrowUp, Key::ArrowUp, ("open", 1)),
        (KeyCode::ArrowUp, Key::ArrowUp, ("open", 0)),
        (KeyCode::ArrowUp, Key::ArrowUp, ("table", 0)),
        (KeyCode::ArrowUp, Key::ArrowUp, ("back", 0)),
        (KeyCode::ArrowDown, Key::ArrowDown, ("table", 0)),
    ] {
        press_key(&mut app, code, key, &[]);
        assert_eq!(on(&app), Some(to), "{code:?}");
    }
}

/// The bell leads to a page, and Escape goes back one table at a time.
#[test]
fn the_page_behind_the_step_leads_back_to_it() {
    let mut app = lobby((1280.0, 720.0), everything());
    step(&mut app);
    press(&mut app, Press::Play(PlayPress::House));
    app.update();
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!((state.hub, state.play.page), (Hub::Tables, StepPage::House));
    assert!(presses(&mut app).contains(&Press::Play(PlayPress::PlayHouse)));
    assert!(stops_of(&mut app, &orders::STEP).is_empty());
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(in_step(&app));
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(in_front(&app));
}

/// The last line unfolds the sheet where it lies to every table with its
/// search, order and chips; the same line and Escape fold it again, and only
/// then does Escape leave the step.
#[test]
fn the_sheet_unfolds_to_every_table_and_folds_again() {
    let mut app = lobby((1280.0, 720.0), everything());
    app.world_mut().remove_resource::<home::Staged>();
    step(&mut app);
    waiting(&mut app, &[("One", 1), ("Two", 2)]);
    for escape in [false, true] {
        press(&mut app, Press::Play(PlayPress::AllTables));
        app.update();
        app.update();
        assert!(in_step(&app), "the table from close stays");
        let there = stops_of(&mut app, &orders::STEP);
        for id in ["find", "sort", "chips", "all"] {
            assert!(there.contains(&id), "{id}: {there:?}");
        }
        let there = presses(&mut app);
        assert!(there.contains(&Press::Play(PlayPress::Chip(Chip::Commander))));
        if escape {
            press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
        } else {
            press(&mut app, Press::Play(PlayPress::AllTables));
        }
        app.update();
        app.update();
        assert!(in_step(&app), "folded, not left");
        assert!(!app.world().resource::<LobbyState>().play.unfolded);
        assert!(!stops_of(&mut app, &orders::STEP).contains(&"find"));
    }
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    assert!(in_front(&app));
}

/// A newer version stands in the book as soon as the client knows of it, and
/// not while it is still being fetched.
#[test]
fn the_book_tells_of_a_newer_version() {
    use crate::update::{Shown, UpdateNotice, Why};
    use baylee_client_core::lobby::home::News;
    let mut app = lobby((1280.0, 720.0), everything());
    app.world_mut().remove_resource::<home::Staged>();
    let mut news = |shown: Option<Shown>| {
        app.world_mut().insert_resource(UpdateNotice {
            shown,
            ..UpdateNotice::default()
        });
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "tok".to_owned(),
            username: Some("Wanderer".to_owned()),
        });
        app.update();
        let said = app.world().resource::<home::Said>();
        said.0.page.clone().expect("the player's page").news
    };
    let newer = News::Version("9.9.9".to_owned());
    assert_ne!(news(None), Some(newer.clone()));
    let available = Shown::Available {
        version: "9.9.9".to_owned(),
        page: String::new(),
        why: Why::Off,
    };
    assert_eq!(news(Some(available)), Some(newer.clone()));
    let fetching = Shown::Fetching {
        version: "9.9.9".to_owned(),
        page: String::new(),
        stage: crate::update::Fetch::Downloading,
    };
    assert_ne!(news(Some(fetching)), Some(newer));
}

/// Where the keys are on the paper is drawn in ink, on one line at a time.
#[test]
fn a_line_with_the_keys_on_it_is_framed_in_ink() {
    let mut app = lobby((1280.0, 720.0), everything());
    waiting(&mut app, &[("One", 1), ("Two", 2)]);
    press_key(&mut app, KeyCode::Enter, Key::Enter, &[]);
    app.update();
    let framed = |app: &mut App| {
        let mut query = app.world_mut().query::<(&Stop, &BorderColor)>();
        let on_paper = query.iter(app.world()).filter(|(stop, _)| {
            stop.table == orders::STEP.name && ["open", "all"].contains(&stop.id)
        });
        on_paper
            .filter(|(_, edge)| edge.left.alpha() > 0.5)
            .map(|(stop, _)| (stop.id, stop.item))
            .collect::<Vec<_>>()
    };
    assert_eq!(framed(&mut app), []);
    for to in [("open", 0), ("open", 1), ("all", 0)] {
        press_key(&mut app, KeyCode::ArrowDown, Key::ArrowDown, &[]);
        app.update();
        assert_eq!(framed(&mut app), [to]);
    }
}

fn in_book(app: &App) -> bool {
    home::in_book(app.world().resource::<LobbyState>())
}

/// The table with the player's book opened on it, as somebody has it who is
/// signed in at a gateway.
fn opened() -> App {
    let mut app = lobby((1280.0, 720.0), everything());
    assert_eq!(
        press_on(&mut app, Place::Profile),
        Some(Press::Hub(HubPress::Book(home::BookPress::Open)))
    );
    press(&mut app, Press::Hub(HubPress::Book(home::BookPress::Open)));
    app.update();
    app.update();
    assert!(in_book(&app) && !in_front(&app));
    app
}

/// What the book's stop of this name does.
fn line_of(app: &mut App, id: &str) -> Option<Press> {
    let mut query = app.world_mut().query::<(&Stop, &Press)>();
    query
        .iter(app.world())
        .find(|(stop, _)| stop.table == orders::BOOK.name && stop.id == id)
        .map(|(_, press)| *press)
}

/// The book opens from the table and goes back to it, by the plate on the
/// beam and by Escape.
#[test]
fn the_book_opens_and_closes() {
    for by_key in [true, false] {
        let mut app = opened();
        assert!(stops(&mut app).is_empty(), "the table's stops stayed");
        let there = stops_of(&mut app, &orders::BOOK);
        for id in ["mark-1", "mark-6", "right-01", "back", "bell"] {
            assert!(there.contains(&id), "{id} is missing: {there:?}");
        }
        if by_key {
            press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
        } else {
            let back = line_of(&mut app, "back").expect("the way back");
            press(&mut app, back);
        }
        app.update();
        app.update();
        assert!(in_front(&app), "by the keys: {by_key}");
        assert!(stops_of(&mut app, &orders::BOOK).is_empty());
        assert_eq!(focused_id(&app), Some("profile"));
    }
}

/// The header's words turn the open book to their chapter, and what is opened
/// from a chapter leads back to it.
#[test]
fn a_page_out_of_the_book_leads_back_to_it() {
    let mut app = opened();
    hands_out_decks(&mut app);
    press_key(&mut app, KeyCode::Digit2, Key::Character("2".into()), &[]);
    app.update();
    assert!(
        in_book(&app),
        "a digit is a bookmark here, not the lobby's own"
    );
    press_key(&mut app, KeyCode::Digit3, Key::Character("3".into()), &[]);
    looked_at(&mut app);
    app.update();
    app.update();
    assert!(in_book(&app), "it is a chapter, not another page");
    press(&mut app, Press::Decks(DecksPress::Edit(0)));
    app.update();
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(*state.lobby.screen() == Screen::Build && state.reads(Chapter::Decks));
    press(&mut app, Press::Build(BuildPress::CloseBuilder));
    app.update();
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert!(*state.lobby.screen() == Screen::Table && state.reads(Chapter::Decks));
    assert!(in_book(&app), "the editor leads back to it");
    press_key(&mut app, KeyCode::Escape, Key::Escape, &[]);
    app.update();
    app.update();
    assert!(in_front(&app), "and from the book to the table");
}

/// The deck is chosen over the open book, which is there again afterwards.
#[test]
fn another_deck_is_chosen_over_the_book() {
    let mut app = opened();
    let choose = Press::Play(PlayPress::ChangeDeck);
    assert!(presses(&mut app).contains(&choose));
    press(&mut app, choose);
    app.update();
    app.update();
    assert!(presses(&mut app).contains(&Press::Play(PlayPress::PickDeck(0))));
    press(&mut app, Press::Play(PlayPress::PickDeck(0)));
    app.update();
    app.update();
    assert!(in_book(&app));
    assert!(!presses(&mut app).contains(&Press::Play(PlayPress::PickDeck(0))));
}

/// Tab finds every line, the beam above them too, and a digit turns to a
/// bookmark.
#[test]
fn the_keys_walk_the_book() {
    let mut app = opened();
    let there = stops_of(&mut app, &orders::BOOK);
    let first = focused_id(&app).expect("a line");
    assert_eq!(first, "mark-1", "the open bookmark");
    let mut walked = vec![first];
    for _ in 1..there.len() {
        tab(&mut app, false);
        walked.push(focused_id(&app).expect("a stop"));
    }
    walked.sort_by_key(|id| there.iter().position(|at| at == id));
    assert_eq!(walked, there, "Tab reaches every stop once");
    tab(&mut app, false);
    assert_eq!(focused_id(&app), Some(first));
    for (code, key, to) in [
        (KeyCode::Digit3, Key::Character("3".into()), "mark-3"),
        (KeyCode::PageDown, Key::PageDown, "mark-4"),
        (KeyCode::BracketLeft, Key::Character("[".into()), "mark-3"),
        (KeyCode::Digit1, Key::Character("1".into()), "mark-1"),
    ] {
        press_key(&mut app, code, key, &[]);
        app.update();
        app.update();
        assert_eq!(focused_id(&app), Some(to), "{code:?}");
    }
}

/// Without a connection the book has the chapters of what is on this device,
/// and leads to a gateway.
#[test]
fn the_book_without_an_account() {
    let mut app = lobby((1280.0, 720.0), everything());
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let _ = state.lobby.play_offline();
    }
    app.update();
    press(&mut app, Press::Hub(HubPress::Book(home::BookPress::Open)));
    app.update();
    app.update();
    assert!(in_book(&app));
    assert!(presses(&mut app).contains(&Press::Hub(HubPress::SignOut)));
    let there = stops_of(&mut app, &orders::BOOK);
    let marks = there.iter().filter(|id| id.starts_with("mark"));
    assert_eq!(marks.count(), 3, "{there:?}");
}

/// The harness can send the home away, so that what it costs is read against
/// the lobby of panels in the same window and run.
#[test]
fn the_home_can_be_sent_away() {
    let mut app = lobby((1920.0, 1080.0), everything());
    assert!(in_front(&app));
    app.insert_resource(home::Away);
    app.update();
    app.update();
    assert!(!in_front(&app));
    assert!(stops(&mut app).is_empty());
    app.world_mut().remove_resource::<home::Away>();
    app.update();
    app.update();
    assert!(in_front(&app));
}
