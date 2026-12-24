//! The lobby's home: a painted table whose six objects are the lobby
//! (`docs/client-lobby.md` §"The home").
//!
//! What is where, which windows it covers and what it says is decided in
//! [`baylee_client_core::lobby::home`]; this module reads the lobby for it
//! ([`facts`]) and draws it. The home is a tree of its own under the lobby's
//! rebuilt one: the picture and the film stand for as long as the lobby
//! does, the words are set again only when what they say changes, and
//! whatever moves by itself is the shader's.

pub(super) mod again;
pub(super) mod beam;
mod book;
mod face;
mod facts;
mod hand;
mod invitation;
mod lan;
mod light;
mod paper;
mod places;
pub(super) mod scene;
mod sheet;
mod slips;
mod sounds;
mod table;
#[cfg(test)]
mod tests;
mod words;

pub(super) use again::full;
pub(crate) use book::{BookPress, Opened};
pub(crate) use facts::Staged;
#[cfg(test)]
pub(super) use facts::kinds;
pub(super) use facts::{Rank, Worn};
pub(super) use light::Heat;
pub(super) use places::Ways;
pub(super) use scene::OVER_THE_PAINTING;
pub(crate) use sounds::opened_from;
#[cfg(feature = "dev-control")]
pub(crate) use table::Restless;
pub(super) use words::{Face, font_of};

use super::play::StepPage;
use super::{Field, Hub, LobbyState, Mailbox, Screen, dispatch};
use baylee_client_core::lobby::home::{Fit, Says, Thing, View};
use baylee_client_core::lobby::profilebook::Chapter;
use baylee_client_core::lobby::strips;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// How the home lies in the window, while the window is one it covers.
#[allow(clippy::struct_excessive_bools)] // each is a fact of its own
#[derive(Resource, Clone, Copy, PartialEq, Default, Debug)]
pub(crate) struct Home {
    /// The picture's place, or `None` where the window keeps the lobby of
    /// panels.
    pub(super) fit: Option<Fit>,
    /// Whether the home is what the player looks at, and no page over it.
    pub(super) front: bool,
    /// Whether Play's step is, the table from close.
    pub(super) step: bool,
    /// Which of the paintings lies behind the page.
    pub(super) view: View,
    /// Whether the opened book is in front.
    pub(super) book: bool,
    /// Whether the room of a table that waits for its players is.
    pub(super) room: bool,
}

impl Home {
    /// Whether what lies on this table can be seen and pressed now.
    fn shows(&self, thing: Thing) -> bool {
        match thing.view() {
            View::Home => self.front,
            View::Close => self.step,
            // Its lines are no things.
            View::Book => false,
        }
    }

    /// Whether one of the two tables is in front, and no page over it.
    fn table(&self) -> bool {
        self.front || self.step
    }
}

/// Keeps the lobby of panels in every window: what the home costs is read
/// against it in one run (`/hide {"what":"home"}`).
#[derive(Resource, Default)]
pub(crate) struct Away;

/// What the table says now.
#[derive(Resource, Clone, PartialEq, Default, Debug)]
pub(super) struct Said(pub(super) Says);

impl Home {
    /// Where the opened book lies, while it is in front.
    pub(super) fn open_book(&self) -> Option<Fit> {
        self.fit.filter(|_| self.book)
    }
}

/// The home in this window.
pub(super) fn fit_of(window: &Window, ui: Option<&UiScale>) -> Option<Fit> {
    Fit::of(
        (window.width(), window.height()),
        crate::hud::scale::desktop_dimensions(window, ui),
    )
}

/// Whether the home itself is in front, and not a page over it or a window
/// it does not cover: the one question the lobby's tree, the rectangles, the
/// keys and the camera all ask.
pub(super) fn in_front(state: &LobbyState) -> bool {
    state.hub != Hub::Tables && state.showing_play() && !state.book.open && at_the_table(state)
}

/// Whether Play's step is in front: the page of the tables, which in a window
/// the home covers is the same table from close.
pub(super) fn in_step(state: &LobbyState) -> bool {
    under_play(state) && state.play.page == StepPage::Step
}

/// Whether Play's step or the page that hangs on it is in front.
pub(super) fn under_play(state: &LobbyState) -> bool {
    state.hub == Hub::Tables && at_the_table(state)
}

/// Whether the lobby's own pages are what is seen: no room, no settings and no
/// draft over them. There the own book opens as one of them.
pub(super) fn takes_the_book(state: &LobbyState) -> bool {
    matches!(state.lobby.screen(), Screen::Table)
        && (state.room_away || !strips::in_the_room(&state.lobby, false))
        && !state.settings_open()
        && state.planes.is_none()
        && !state.draft.visible(state)
}

/// The same in a window the home covers, with no deck's history over it.
fn at_the_table(state: &LobbyState) -> bool {
    state.covered && takes_the_book(state) && !state.library_open()
}

/// Whether the reader's own book is in front: in the home's picture, or as the
/// page itself in a window the home does not cover. A deck's history lies over
/// it and it stays written below.
pub(super) fn reads_the_book(state: &LobbyState) -> bool {
    state.book.open && state.hub == Hub::Play && takes_the_book(state)
}

/// Whether the book lies open in the home's picture.
pub(super) fn in_book(state: &LobbyState) -> bool {
    state.covered && reads_the_book(state)
}

/// Whether one of the paintings is in front, with nothing of the panels'.
pub(crate) fn painted(state: &LobbyState) -> bool {
    in_front(state) || in_step(state) || in_book(state)
}

/// Whether the book stays open behind what is in front now: whoever leaves the
/// editor or a replay comes back to the leaf they went from.
fn keeps_the_book(state: &LobbyState) -> bool {
    matches!(
        state.lobby.screen(),
        Screen::Table | Screen::Build | Screen::Replay(_)
    ) && state.hub == Hub::Play
        && (state.room_away || !strips::in_the_room(&state.lobby, false))
}

/// What a press that belongs to the book does.
pub(super) fn on_the_book(press: BookPress, state: &mut LobbyState, mailbox: &Mailbox) {
    let was = state.book.open.then_some(state.book.chapter);
    match press {
        BookPress::Open => state.read_book(Chapter::Overview),
        BookPress::Chapter(chapter) => state.read_book(chapter),
        BookPress::News => super::table_settings::open_at(
            state,
            baylee_client_core::settings_map::Section::Updates,
        ),
    }
    if state.book.open {
        // The home of an account without a gateway has a library and no table.
        state.ensure_central_lobby(mailbox);
        if was != Some(state.book.chapter) {
            read_again(state, mailbox);
        }
    }
}

/// A chapter that was just opened is read anew: a deck saved on another device
/// and a game just played stand in it without signing in again.
pub(super) fn read_again(state: &mut LobbyState, mailbox: &Mailbox) {
    match state.book.chapter {
        Chapter::Decks => {
            let request = state.lobby.refresh();
            dispatch(state, mailbox, request);
        }
        Chapter::Games => state.replays.forget_visit(),
        _ => {}
    }
}

/// The painting behind the page: whatever Play's step leads to stays at the
/// table from close, and what the book leads to over the book.
pub(crate) fn view_of(state: &LobbyState) -> View {
    if in_the_room(state) || state.covered && state.hub == Hub::Tables {
        View::Close
    } else if state.covered && state.book.open {
        View::Book
    } else {
        View::Home
    }
}

/// Whether a table's waiting room is what is seen: everybody sits down at the
/// table from close, wherever they came from.
fn in_the_room(state: &LobbyState) -> bool {
    state.covered && !state.room_away && strips::in_the_room(&state.lobby, false)
}

/// Whether Escape leaves the page in front for the home: one of the lobby's
/// own pages, with nothing open on it and no caret in a field. Challenges,
/// the Tower and Ranked answer their own Escape.
fn escapes(state: &LobbyState) -> bool {
    (state.covered || state.book.open)
        && !in_front(state)
        && matches!(state.lobby.screen(), Screen::Table)
        && (state.hub == Hub::Tables || reads_the_book(state))
        && (state.room_away || !strips::in_the_room(&state.lobby, false))
        && !state.settings_open()
        && !state.library_open()
        && !state.draft.visible(state)
        && state.header_menu.is_none()
        && !(state.lobby.typing_here() && super::keyboard::field_drawn(state))
}

/// Back to the home from a page that is one of its places, to Play's step from
/// one that hangs on it, and through the book's leaves. Says whether there was
/// a way back to take.
pub(super) fn come_back(state: &mut LobbyState) -> bool {
    if !escapes(state) {
        return false;
    }
    state.planes = None;
    if state.hub == Hub::Play {
        if state.book.deep {
            state.book.back = true;
        } else {
            state.book.open = false;
        }
    } else if state.hub == Hub::Tables && state.play.page != StepPage::Step {
        state.play.page = StepPage::Step;
    } else if state.hub == Hub::Tables && state.play.unfolded {
        state.play.unfolded = false;
    } else {
        state.hub = Hub::Play;
    }
    true
}

/// The home knows its window and which of its pages is in front.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub(super) struct Measured;

/// Follows the window and the page.
fn measure(
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Option<Res<UiScale>>,
    away: Option<Res<Away>>,
    mut state: ResMut<LobbyState>,
    mut home: ResMut<Home>,
) {
    let window = windows.single().ok().filter(|_| away.is_none());
    let fit = window.and_then(|w| fit_of(w, ui.as_deref()));
    if state.covered != fit.is_some() {
        state.covered = fit.is_some();
    }
    // Whoever leaves Play finds its step there again, and the sheet folded.
    if !(state.covered && state.hub == Hub::Tables)
        && (state.play.page != StepPage::Step || state.play.unfolded)
    {
        state.play.page = StepPage::Step;
        state.play.unfolded = false;
    }
    if state.book.open && !keeps_the_book(&state) {
        state.book = Opened::default();
    }
    home.set_if_neq(Home {
        book: in_book(&state),
        fit,
        front: in_front(&state),
        step: in_step(&state),
        view: view_of(&state),
        room: in_the_room(&state),
    });
}

/// The folded sheet says who waits, not who was looked for: whoever folds the
/// long one, or leaves it, gets the whole listing back from its first page.
fn unsearched(mut state: ResMut<LobbyState>, mailbox: Res<Mailbox>) {
    let lobby = &state.lobby;
    if !state.covered || state.play.unfolded || lobby.busy() || lobby.unreachable() {
        return;
    }
    if !lobby.field(Field::Search).is_empty() || lobby.offset() > 0 {
        state.lobby.set_field(Field::Search, "");
        let request = state.lobby.search_again();
        dispatch(&mut state, &mailbox, request);
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Home>()
        .init_resource::<Said>()
        .init_resource::<Rank>()
        .init_resource::<Worn>()
        .init_resource::<Ways>()
        .init_resource::<light::Heat>()
        .add_systems(
            Update,
            // After every press of this frame: a page opened by one is drawn in
            // the same frame, and the table has to know of it by then.
            measure
                .in_set(Measured)
                .after(super::poll)
                .after(super::clicks)
                .after(super::focusing::keys_press)
                .after(super::shortcuts::run_fired)
                .before(super::ui)
                .run_if(in_state(super::destination::LobbyShown)),
        )
        .add_systems(
            Update,
            // In the frame the button comes up, and before the page it opens is
            // looked for.
            hand::follow
                .after(super::poll)
                .after(super::clicks)
                .before(measure)
                .before(super::ui)
                .run_if(in_state(super::destination::LobbyShown)),
        )
        .add_systems(
            Update,
            (
                facts::read,
                hand::shape,
                sounds::press,
                unsearched,
                paper::paint.run_if(not(resource_exists::<paper::Papers>)),
                invitation::paint.run_if(not(resource_exists::<invitation::Invitation>)),
                (
                    words::write,
                    slips::write,
                    sheet::write,
                    lan::write,
                    (places::stand_up, places::lay).chain(),
                    places::draw_marks,
                ),
                (beam::hang, beam::turn, beam::stops, places::no_ring),
                (
                    places::arrows,
                    sheet::reveal,
                    sheet::count_below,
                    sheet::ink,
                )
                    .chain(),
                light::feel,
                (
                    light::move_in,
                    light::colour,
                    table::carry,
                    slips::lift,
                    lan::lift,
                    places::mark,
                ),
            )
                .chain()
                .after(measure)
                .run_if(in_state(super::destination::LobbyShown)),
        );
    scene::install(app);
    table::install(app);
    face::install(app);
}
