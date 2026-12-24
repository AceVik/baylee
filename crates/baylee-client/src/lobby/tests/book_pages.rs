//! The player's own book over the other pages: it belongs to the page it was
//! opened on. Whatever else comes up is seen, the book is gone for good, and
//! while it lies open nothing under it answers a key or a press.

use super::front_keys::press_key;
#[allow(clippy::wildcard_imports)]
use super::*;

use super::way_back::{At, DESKTOP, PAGES, PHONE, Page, go, lobby};
use crate::lobby::header::HeaderPress;
use crate::lobby::{over, profilebook, shortcuts};
use crate::shellkit::focus::Stop;
use baylee_client_core::shellkeys::ShellAction;

/// A lobby in a window of this size with the book open.
fn with_the_book(size: (f32, f32), chapter: Chapter) -> App {
    let mut app = lobby(At::Chair, size);
    app.world_mut()
        .resource_mut::<LobbyState>()
        .read_book(chapter);
    looked_at(&mut app);
    assert!(open(&app), "{chapter:?} at {size:?}");
    app
}

fn open(app: &App) -> bool {
    app.world().resource::<LobbyState>().book_open()
}

/// Goes to every page there is, and lays everything over it there is, once
/// from the lobby and once from the open book: the same controls have to come
/// up. The list is `way_back`'s, which has to reach every entry of
/// [`over::OVER`], and an entry there cannot be written without saying what
/// it is to the book.
fn every_page_is_seen(size: (f32, f32)) {
    let before = presses(&mut lobby(At::Chair, size));
    // A deck's history has the lobby's plain page behind it, whatever the
    // window: that is not its own.
    let list = presses(&mut lobby(At::Chair, (1000.0, 760.0)));
    let in_the_book = presses(&mut with_the_book(size, Chapter::Decks));
    let mut wrong = Vec::new();
    for page in PAGES {
        // The lobby itself is no page to go to, and the book is the book.
        if matches!(page, Page::Home | Page::Book | Page::Decks | Page::Replays) {
            continue;
        }
        // Where the book lies over the header too, nobody opens its menus.
        let owner = match page {
            Page::MenuGateway => Some(HeaderPress::Gateway),
            Page::MenuBell => Some(HeaderPress::Bell),
            Page::MenuAccount => Some(HeaderPress::Account),
            _ => None,
        };
        if owner.is_some_and(|owner| !in_the_book.contains(&Press::Header(owner))) {
            continue;
        }
        let mut plain = lobby(At::Chair, size);
        go(&mut plain, page);
        let mut app = with_the_book(size, Chapter::Decks);
        go(&mut app, page);
        let there = presses(&mut app);
        let another = over::pages(plain.world().resource::<LobbyState>()) != 0;
        let behind = |press: &Press| before.contains(press) || !another && list.contains(press);
        let missing: Vec<Press> = presses(&mut plain)
            .into_iter()
            .filter(|press| !behind(press) && !there.contains(press))
            .collect();
        if !missing.is_empty() {
            wrong.push(format!("{page:?}: {missing:?} are not seen"));
        }
        if another == open(&app) {
            wrong.push(format!("{page:?}: the book is open: {}", open(&app)));
        }
    }
    assert!(wrong.is_empty(), "at {size:?}:\n{}", wrong.join("\n"));
}

#[test]
fn every_page_is_seen_from_the_open_book() {
    every_page_is_seen(DESKTOP);
}

#[test]
fn every_page_is_seen_from_the_open_book_on_a_phone() {
    every_page_is_seen(PHONE);
}

/// The lobby's pages one after another. A new one does not compile before it
/// has its place here.
fn after(hub: Hub) -> Option<Hub> {
    Some(match hub {
        Hub::Play => Hub::Tables,
        Hub::Tables => Hub::Gateways,
        Hub::Gateways => Hub::Challenges,
        #[cfg(not(target_arch = "wasm32"))]
        Hub::Challenges => Hub::Ranked,
        #[cfg(not(target_arch = "wasm32"))]
        Hub::Ranked => return None,
        #[cfg(target_arch = "wasm32")]
        Hub::Challenges => return None,
    })
}

/// The page is turned by whoever writes it, without a word to the book, and
/// the book does not come back when the page is turned back.
#[test]
fn whoever_turns_the_page_closes_the_book() {
    for hub in std::iter::successors(after(Hub::Play), |hub| after(*hub)) {
        let mut app = with_the_book(DESKTOP, Chapter::Games);
        app.world_mut().resource_mut::<LobbyState>().hub = hub;
        assert!(!open(&app), "{hub:?}: at once, before any frame");
        app.update();
        app.world_mut().resource_mut::<LobbyState>().hub = Hub::Play;
        app.update();
        assert!(!open(&app), "{hub:?}: it came back");
    }
}

/// The waiting room is a page too: stepping away from it leads to the lobby,
/// where the book opens, and going back to it closes the book.
#[test]
fn a_waiting_room_that_is_gone_back_to_is_seen() {
    let mut app = lobby(At::Room, DESKTOP);
    let room = presses(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.room_away = true;
        state.read_book(Chapter::Decks);
    }
    looked_at(&mut app);
    assert!(open(&app));
    app.world_mut().resource_mut::<LobbyState>().room_away = false;
    looked_at(&mut app);
    assert!(!open(&app));
    assert_eq!(presses(&mut app), room);
    app.world_mut().resource_mut::<LobbyState>().room_away = true;
    app.update();
    assert!(!open(&app), "it came back");
}

/// Whether a press belongs to the lobby's top line, which stays over the book.
fn on_the_top_line(press: Press) -> bool {
    matches!(
        press,
        Press::Header(_) | Press::Settings(_) | Press::Memorial(_)
    )
}

const CHAPTERS: [Chapter; 3] = [Chapter::Overview, Chapter::Decks, Chapter::Games];

/// What can be pressed is in the book or on the top line, and so is every stop
/// the keys walk to.
#[test]
fn nothing_under_the_open_book_can_be_pressed() {
    for size in [DESKTOP, PHONE] {
        for chapter in CHAPTERS {
            let mut app = with_the_book(size, chapter);
            let mut controls = app
                .world_mut()
                .query_filtered::<(Entity, &Press), Without<crate::shellkit::controls::Disabled>>();
            let world = app.world();
            let under: Vec<Press> = controls
                .iter(world)
                .filter(|(at, press)| !profilebook::holds(world, *at) && !on_the_top_line(**press))
                .map(|(_, press)| *press)
                .collect();
            assert!(under.is_empty(), "{chapter:?} at {size:?}: {under:?}");
            let book = crate::lobby::orders::BOOK.name;
            let mut stops = app.world_mut().query::<(Entity, &Stop)>();
            let world = app.world();
            let elsewhere: Vec<&Stop> = stops
                .iter(world)
                .filter(|(at, stop)| profilebook::holds(world, *at) && stop.table != book)
                .map(|(_, stop)| stop)
                .collect();
            assert!(
                elsewhere.is_empty(),
                "{chapter:?} at {size:?}: {elsewhere:?}"
            );
        }
    }
}

/// No shortcut reaches the page under the book, and no letter a search on it.
#[test]
fn nothing_under_the_open_book_answers_a_key() {
    for size in [DESKTOP, PHONE] {
        for chapter in CHAPTERS {
            let mut app = with_the_book(size, chapter);
            let state = app.world().resource::<LobbyState>();
            for action in ShellAction::ALL {
                let Some(press) = shortcuts::press_for(state, action) else {
                    continue;
                };
                let of_the_book = match press {
                    Press::Decks(_) => chapter == Chapter::Decks,
                    Press::Replays(_) => chapter == Chapter::Games,
                    Press::Shared(SharedPress::Focus(Field::DeckSearch)) => {
                        chapter == Chapter::Decks
                    }
                    Press::Shared(SharedPress::Focus(Field::ReplaySearch)) => {
                        chapter == Chapter::Games
                    }
                    Press::Hub(HubPress::Refresh) => true,
                    press => on_the_top_line(press),
                };
                assert!(
                    of_the_book,
                    "{action:?} in {chapter:?} at {size:?}: {press:?}"
                );
            }
            app.world_mut()
                .resource_mut::<LobbyState>()
                .lobby
                .focus_on(Field::Search);
            press_key(&mut app, KeyCode::KeyX, Key::Character("x".into()), &[]);
            let state = app.world().resource::<LobbyState>();
            assert_eq!(
                state.lobby.field(Field::Search),
                "",
                "{chapter:?} at {size:?}"
            );
        }
    }
}
