//! What can lie over the lobby's first page and over the player's room, and
//! the way back to the table.
//!
//! [`OVER`] is the one list. The key stack reads from it what takes the keys
//! ([`modal_by`]), a move to another page puts away what it leaves behind, and
//! the way back puts away all of it ([`put_away`]). A page or a sheet that is
//! not in it stands in the way of the table, so a new one is entered here
//! first; `tests/way_back.rs` goes to each entry and comes back from it.

use super::header::HeaderPress;
use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use baylee_client_core::lobby::strips::{self, Strip};
use baylee_client_core::shellkeys::Context;

/// When a thing in the list goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Goes {
    /// With every move to another page.
    Always,
    /// It is open in the lobby itself: a page may stand in front of it, and
    /// only the way to the lobby or to the table puts it away.
    InTheLobby,
    /// It is the page itself, which the header's tabs turn on their own: the
    /// way to the table puts it away.
    IsThePage,
    /// It waits for an answer, or something else ends it: never from here.
    Never,
}

/// One thing that can lie there.
pub(super) struct Over {
    pub(super) name: &'static str,
    pub(super) goes: Goes,
    /// Whether it takes the keys from the screen under it, and on which
    /// screen alone, where it is not on all.
    keys: Keys,
    pub(super) up: fn(&LobbyState) -> bool,
    /// What becomes of the player's own book when it comes up.
    book: Book,
    away: fn(&mut LobbyState),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Keys {
    /// It leaves the screen's keys alone, or reads its own.
    Leaves,
    /// It is a sheet: the screen under it has no keys.
    Takes,
    /// The same, on this screen alone.
    TakesOn(Context),
}

/// What a thing that comes up is to the player's own book, if that lies open.
#[derive(Clone, Copy)]
enum Book {
    /// It lies over the book, or on another page, and leaves it as it is.
    Stays,
    /// It is a page of its own, and the book closes for it. The question is
    /// whether it is up at all, and must not depend on the book.
    Closes(fn(&LobbyState) -> bool),
}

/// Nothing to do: see [`Goes::Never`].
const STAYS: fn(&mut LobbyState) = |_| {};

/// Everything that can lie over the room or the lobby's first page.
pub(super) static OVER: &[Over] = &[
    Over {
        name: "confirmation",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.confirmation.is_some(),
        away: |s| s.confirmation = None,
    },
    Over {
        name: "tower_starter_preview",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::TakesOn(Context::Play),
        up: |s| s.hub == Hub::Challenges && s.can_enter_tower() && s.echoes.inspecting(),
        away: |s| s.echoes.close(),
    },
    Over {
        name: "tower_reward",
        book: Book::Stays,
        // The page under it goes, and the reward waits on the next visit.
        goes: Goes::Never,
        keys: Keys::Takes,
        up: |s| s.hub == Hub::Challenges && s.echoes.rewarding(),
        away: STAYS,
    },
    Over {
        name: "tower_confirmation",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.hub == Hub::Challenges && s.echoes.opened && s.echoes.confirmation.is_some(),
        away: |s| s.echoes.confirmation = None,
    },
    Over {
        name: "tower",
        book: Book::Closes(|s| s.echoes.opened),
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: |s| s.echoes.opened,
        away: |s| s.echoes.close(),
    },
    Over {
        name: "pairing",
        book: Book::Stays,
        // Another window waits for the answer.
        goes: Goes::Never,
        keys: Keys::Takes,
        up: LobbyState::pairing_up,
        away: STAYS,
    },
    Over {
        name: "terms",
        book: Book::Stays,
        // No table without them.
        goes: Goes::Never,
        keys: Keys::Takes,
        up: |s| s.terms.up(),
        away: STAYS,
    },
    Over {
        name: "about",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.about_open,
        away: |s| s.about_open = false,
    },
    Over {
        name: "memorial",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.memorial.open,
        away: |s| {
            s.memorial.open = false;
            s.memorial.viewing = false;
        },
    },
    Over {
        name: "community",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: |s| s.community_dialog.is_some(),
        away: |s| s.community_dialog = None,
    },
    Over {
        name: "giving",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: |s| s.giving.open,
        away: |s| s.giving.open = false,
    },
    Over {
        name: "ban_lists",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.lobby.bans_open(),
        away: |s| {
            // Not `bans::close`, which stands the sheet under it up again.
            s.bans_under = None;
            s.lobby.close_bans();
        },
    },
    Over {
        name: "table_rules",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: |s| s.lists_sheet,
        away: room::table_rules::close,
    },
    Over {
        name: "lan",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: |s| s.lan.open,
        away: |s| s.lan.open = false,
    },
    Over {
        name: "profile_sheet",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.settings_open() && s.settings_view.profile_sheet,
        away: |s| s.settings_view.profile_sheet = false,
    },
    Over {
        name: "deleting_account",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.lobby.deleting_account().is_some(),
        away: |s| s.lobby.cancel_account_deletion(),
    },
    Over {
        name: "settings",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: LobbyState::settings_open,
        away: |s| s.settings = SettingsPane::Closed,
    },
    Over {
        name: "history",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: LobbyState::library_open,
        away: |s| {
            s.confirm_restore = false;
            s.lobby.close_library();
        },
    },
    Over {
        name: "deck_preview",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.decks.preview.is_some(),
        away: |s| s.decks.preview = None,
    },
    Over {
        name: "draft_sheet",
        book: Book::Stays,
        goes: Goes::InTheLobby,
        keys: Keys::TakesOn(Context::Play),
        up: |s| s.draft.visible(s) && s.draft.sheet().is_some(),
        away: drafting::put_away,
    },
    Over {
        name: "draft",
        book: Book::Closes(|s| s.draft.opened_page()),
        goes: Goes::InTheLobby,
        keys: Keys::Leaves,
        up: |s| s.draft.visible(s),
        away: drafting::put_away,
    },
    Over {
        name: "create_sheet",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.play.sheet.is_some() || s.play.password_for.is_some(),
        away: play::close_sheet,
    },
    Over {
        name: "deck_picker",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.play.picker,
        away: play::close_sheet,
    },
    Over {
        name: "ranked_deck_picker",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.hub == Hub::Ranked && s.ranked.show_decks,
        away: ranked::put_away_picker,
    },
    Over {
        name: "chair_sheet",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Takes,
        up: |s| s.chair_sheet.is_some(),
        away: LobbyState::close_chair,
    },
    Over {
        name: "room_sheet",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::TakesOn(Context::Room),
        up: |s| {
            s.room_detail.is_some()
                || s.mcp_sheet_open()
                || s.room_target.is_some()
                || s.room_deck_seat.is_some()
                || s.room_setup_seat.is_some()
                || s.place_picker.is_some()
                || room::presets::here(s)
        },
        away: |s| {
            room::presets::close(s);
            room::panes::close(s);
        },
    },
    Over {
        name: "builder",
        book: Book::Stays,
        // It goes with the builder, which may ask first ([`back`]).
        goes: Goes::Never,
        keys: Keys::TakesOn(Context::Builder),
        up: shortcuts::builder_modal,
        away: STAYS,
    },
    Over {
        name: "header_menu",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: |s| s.header_menu.is_some(),
        away: |s| s.header_menu = None,
    },
    Over {
        name: "languages",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: |s| s.front_menu,
        away: |s| s.front_menu = false,
    },
    Over {
        name: "menu",
        book: Book::Stays,
        goes: Goes::Always,
        keys: Keys::Leaves,
        up: |s| s.menu.is_some(),
        away: |s| s.menu = None,
    },
    Over {
        name: "book",
        book: Book::Stays,
        goes: Goes::InTheLobby,
        keys: Keys::Leaves,
        up: LobbyState::book_open,
        away: LobbyState::shut_the_book,
    },
    Over {
        name: "page",
        book: Book::Closes(|s| s.hub != Hub::Play),
        goes: Goes::IsThePage,
        keys: Keys::Leaves,
        up: |s| s.hub != Hub::Play,
        away: |s| s.hub = Hub::Play,
    },
];

/// What only hangs on the page, or is it.
const ON_IT: [&str; 5] = ["header_menu", "languages", "menu", "book", "page"];

/// Whether a sheet lies over the lobby's page: what is on the page is out of
/// reach meanwhile. A menu only hangs on it.
pub(super) fn covers_the_page(state: &LobbyState) -> bool {
    OVER.iter()
        .any(|over| !ON_IT.contains(&over.name) && (over.up)(state))
}

/// The sheets that are up, a bit for each: what opens over a page and leaves
/// it where it is. A menu that hangs on the page is none.
pub(super) fn sheets(state: &LobbyState) -> u64 {
    const PAGES: [&str; 3] = ["tower", "draft", "settings"];
    OVER.iter()
        .zip(0u32..)
        .filter(|(over, _)| !PAGES.contains(&over.name) && !ON_IT.contains(&over.name))
        .filter(|(over, _)| (over.up)(state))
        .fold(0, |all, (_, at)| all | 1 << at)
}

/// The pages that are up, a bit for each: the player's own book closes when
/// another one comes ([`LobbyState::book_open`]).
pub(super) fn pages(state: &LobbyState) -> u64 {
    OVER.iter()
        .zip(0u32..)
        .filter(|(over, _)| matches!(over.book, Book::Closes(up) if up(state)))
        .fold(0, |all, (_, at)| all | 1 << at)
}

/// What takes the keys from this screen, by name.
pub(crate) fn modal_by(state: &LobbyState, screen: Context) -> Vec<&'static str> {
    OVER.iter()
        .filter(|over| match over.keys {
            Keys::Leaves => false,
            Keys::Takes => true,
            Keys::TakesOn(on) => on == screen,
        })
        .filter(|over| (over.up)(state))
        .map(|over| match over.name {
            // The draft has three, and says which.
            "draft_sheet" => state.draft.sheet().unwrap_or(over.name),
            name => name,
        })
        .collect()
}

/// Where the player goes, and so how much is put away.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum To {
    /// To another page of the lobby.
    Page,
    /// To the lobby itself.
    Lobby,
    /// To the table.
    Table,
}

/// Puts away what lies over the place the player goes to. Only what is up is
/// written, so that a press that changes nothing marks nothing changed.
pub(super) fn put_away(state: &mut ResMut<LobbyState>, to: To) {
    for over in OVER {
        let goes = match over.goes {
            Goes::Always => true,
            Goes::InTheLobby => to != To::Page,
            Goes::IsThePage => to == To::Table,
            Goes::Never => false,
        };
        if goes && (over.up)(state) {
            (over.away)(state);
        }
    }
}

/// How far a way back is that could not be gone at once.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Returning {
    /// Nobody is on it.
    #[default]
    No,
    /// The lobby waits for an answer, and then goes on.
    Waits,
    /// The builder asks whether the changes are to be discarded.
    Asks,
}

/// Whether a press leads back to the table.
pub(super) fn leads_back(press: Press) -> bool {
    matches!(
        press,
        Press::Header(HeaderPress::Return) | Press::Play(play::PlayPress::Return)
    )
}

/// Whether a press leaves a way back that waits as it is: the way itself,
/// the builder's answers, and a press on nothing.
pub(super) fn leaves_the_way(press: Press) -> bool {
    leads_back(press)
        || matches!(
            press,
            Press::Build(_) | Press::Shared(SharedPress::PickerNothing)
        )
}

/// Back to the table: to the waiting room, or into the game being played.
/// Whatever lies over it goes, and the builder asks first when there is
/// something unsaved. What cannot be done now (the lobby waits for an
/// answer) is done by [`go_on`] as soon as it can be: the press is never
/// lost.
pub(super) fn back(cx: Cx<'_, '_, '_, '_, '_>) {
    if strips::strip(&cx.state.lobby).is_none() && !cx.state.lobby.busy() {
        cx.state.returning_to = None;
        gone(cx.state);
        return;
    }
    cx.state.returning = Returning::Waits;
    cx.state.returning_to = own_table(&cx.state.lobby);
    step(cx);
}

/// The rest of a way back that had to wait.
pub(super) fn go_on(
    mut state: ResMut<LobbyState>,
    mut prefs: ResMut<crate::prefs::Prefs>,
    mut scrolled: ResMut<Scrolled>,
    mailbox: Res<Mailbox>,
    mut settings: Option<ResMut<crate::settings::ClientSettings>>,
) {
    let building = matches!(state.lobby.screen(), Screen::Build);
    match state.returning {
        Returning::No => return,
        // The question is still up.
        Returning::Asks if building && state.confirm_leave => return,
        // It was answered with "keep editing".
        Returning::Asks if building => {
            state.returning = Returning::No;
            return;
        }
        Returning::Waits | Returning::Asks if state.lobby.busy() => return,
        Returning::Waits | Returning::Asks => {}
    }
    step(Cx {
        state: &mut state,
        prefs: &mut prefs,
        scrolled: &mut scrolled,
        mailbox: &mailbox,
        settings: &mut settings,
    });
}

/// As much of the way as can be gone now.
fn step(cx: Cx<'_, '_, '_, '_, '_>) {
    let Cx {
        state,
        prefs,
        scrolled,
        mailbox,
        settings,
    } = cx;
    if matches!(state.lobby.screen(), Screen::Seated(_) | Screen::Replay(_)) {
        state.returning = Returning::No;
        return;
    }
    if matches!(state.lobby.screen(), Screen::Build) {
        put_away(state, To::Page);
        BuildPress::CloseBuilder.handle(Cx {
            state: &mut *state,
            prefs,
            scrolled,
            mailbox,
            settings,
        });
        if matches!(state.lobby.screen(), Screen::Build) {
            if state.confirm_leave {
                state.returning = Returning::Asks;
            }
            return;
        }
    }
    put_away(state, To::Table);
    let holds = |game: &str| {
        state
            .lobby
            .awaiting()
            .is_some_and(|ticket| ticket.game_id == game)
    };
    let game = match strips::strip(&state.lobby) {
        Some(Strip::Seated { index, .. }) => {
            let id = state.lobby.games()[index].id.clone();
            if holds(&id) {
                state.room_away = false;
                state.returning = Returning::No;
                return;
            }
            id
        }
        Some(Strip::Playing { game_id, .. }) => game_id,
        // A table just opened is held before it is listed.
        None if state.lobby.awaiting().is_some() => {
            state.room_away = false;
            state.returning = Returning::No;
            return;
        }
        None if state.lobby.busy() => return,
        None => return gone(state),
    };
    if let Some(request) = state.lobby.return_to_game(&game) {
        state.returning = Returning::No;
        state.room_away = false;
        dispatch(state, mailbox, Some(request));
    } else if state.lobby.busy() {
        state.lobby.tell(Phrase::TakingTheSeat, &[]);
    } else {
        // Offline there is nobody to ask for a seat.
        gone(state);
    }
}

/// The table a way back leads to: the one held, or the one the strip is about.
pub(super) fn own_table(lobby: &Lobby) -> Option<String> {
    if let Some(ticket) = lobby.awaiting() {
        return Some(ticket.game_id.clone());
    }
    match strips::strip(lobby)? {
        Strip::Seated { index, .. } => Some(lobby.games()[index].id.clone()),
        Strip::Playing { game_id, .. } => Some(game_id),
    }
}

/// The table ended while the way back waited. Why is said once: the list that
/// left it out may have brought an administrator's reason.
fn gone(state: &mut LobbyState) {
    state.returning = Returning::No;
    match state.returning_to.take() {
        Some(table) => state.lobby.say_gone(&table),
        None => state.lobby.tell_refusal(Phrase::ReturnTableGone, &[]),
    }
}
