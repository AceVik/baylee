//! Opening the book at the decks re-reads the decks (RC: a deck saved elsewhere did
//! not show until the player signed in again).
//!
//! The press is run through the lobby's one door for a press and the lobby
//! is looked at before any frame runs, so no reply from a thread can land in
//! between: `busy`/`refreshing` is exactly "a `ListDecks` was asked".

#[allow(clippy::wildcard_imports)]
use super::*;

use bevy::ecs::system::RunSystemOnce;

/// The header's word for the decks.
const DECKS: Press = Press::Hub(HubPress::Book(crate::lobby::home::BookPress::Chapter(
    Chapter::Decks,
)));

/// A signed-in, stocked lobby with its book open at `chapter`, or closed, and
/// nothing in flight.
fn on(chapter: Option<Chapter>) -> App {
    let mut app = headless();
    stocked(&mut app);
    if let Some(chapter) = chapter {
        app.world_mut()
            .resource_mut::<LobbyState>()
            .read_book(chapter);
    }
    let lobby = &app.world().resource::<LobbyState>().lobby;
    assert!(
        !lobby.busy(),
        "the rig starts with a request in flight; the tests below could not tell"
    );
    app
}

/// Presses `press` through the lobby's one door, without running a frame.
fn click_now(app: &mut App, press: Press) {
    app.world_mut()
        .run_system_once(
            move |mut state: ResMut<LobbyState>,
                  mut prefs: ResMut<crate::prefs::Prefs>,
                  mut scrolled: ResMut<Scrolled>,
                  mailbox: Res<Mailbox>,
                  mut settings: Option<ResMut<crate::settings::ClientSettings>>| {
                let cx = Cx {
                    state: &mut state,
                    prefs: &mut prefs,
                    scrolled: &mut scrolled,
                    mailbox: &mailbox,
                    settings: &mut settings,
                };
                super::super::clicks::run(press, cx);
            },
        )
        .expect("the press ran");
}

/// Coming to the decks from the home or from another chapter asks the gateway
/// for them again (a `ListDecks` refresh, which keeps the list standing while it
/// is re-read), and shows them.
#[test]
fn coming_to_the_decks_re_reads_them() {
    for from in [None, Some(Chapter::Overview), Some(Chapter::Games)] {
        let mut app = on(from);
        click_now(&mut app, DECKS);
        let state = app.world().resource::<LobbyState>();
        assert!(state.reads(Chapter::Decks), "from {from:?}: they are shown");
        assert!(
            state.lobby.refreshing(),
            "from {from:?}: opening the decks asked for them again, quietly"
        );
    }
}

/// The word for the decks pressed while they are read asks nothing, and the way
/// back to the home asks nothing for decks either: the refresh belongs to
/// arriving there only, so a press that changes nothing stays free.
#[test]
fn the_decks_word_pressed_on_the_decks_asks_nothing_and_leaving_them_neither() {
    let mut app = on(Some(Chapter::Decks));
    click_now(&mut app, DECKS);
    let state = app.world().resource::<LobbyState>();
    assert!(state.reads(Chapter::Decks));
    assert!(!state.lobby.busy(), "already there: nothing was asked");

    let mut app = on(Some(Chapter::Decks));
    click_now(&mut app, Press::Hub(HubPress::Tab(Hub::Play)));
    let state = app.world().resource::<LobbyState>();
    assert!(state.hub == Hub::Play && !state.book_open());
    assert!(
        !state.lobby.busy(),
        "leaving the decks for Play asked for something"
    );
}
