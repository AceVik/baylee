//! The player's decks and the decks the project publishes: what the book's
//! Decks chapter remembers (`profilebook::shelf` writes it), and what a press
//! on one of them does.
//!
//! - Delete takes the deck off the shelf at once and sends nothing until its
//!   Undo has run out, the chapter is left, the player signs out or the client
//!   closes (S-10, [`undo`]).
//! - A deck's history (`super::history`) and a house deck's cards
//!   ([`preview`]) are sheets over the book ([`sheets`]).

mod filter;
mod import;
pub(super) mod migration;
pub(super) mod organizer;
mod preview;
mod ready;
mod undo;

pub(super) use import::paste_or_drop;
pub(super) use import::{open_import, write_clipboard};
pub(crate) use preview::rarity_dot_color;
pub(in crate::lobby) use preview::spawn_preview_section_container;
#[cfg(not(target_arch = "wasm32"))]
pub(super) use ready::say_what_plays_now;
pub(super) use undo::send_the_deletion;
pub(super) use undo::{keep_the_edit, undo_clock};

pub(in crate::lobby) use filter::{filtered_house_indices, filtered_mine_indices};
use preview::preview_sheet;

use super::orders;
use super::parts;
use super::press::Cx;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::surfaces::{self, SheetWidth};
use crate::shellkit::{px_fixed, tokens};
use client_core::lobby::library::{AfterCopy, Compare, Page};
use client_core::lobby::shelf::{self, Sort};

/// The shelf's two halves.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum DecksTab {
    /// The player's own decks.
    #[default]
    Mine,
    /// The decks the project publishes.
    House,
}

/// How a deck's cards are laid out in a sheet.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum DecksView {
    /// A wrapping grid of pictures.
    #[default]
    Gallery,
    /// One row a card.
    List,
    /// Two dense columns.
    Compact,
}

/// What the shelf remembers that the lobby's model does not: its half, its
/// order and filters, a house deck being looked at, the history sheet's
/// choices. Presses write it; nothing else does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent filter toggles on the shelf
pub(crate) struct DecksUi {
    /// Which half is shown.
    pub(crate) tab: DecksTab,
    /// The shelf's order.
    pub(crate) sort: Sort,
    /// Same identity mask as the picker, with independent shelf state.
    pub(crate) colors: u8,
    /// Only starred decks of the player's own.
    pub(crate) favourites_only: bool,
    /// Personal folders, tags and adaptive collection filter.
    pub(crate) filing: organizer::Filing,
    /// Only decks with no unplayable or blocked card.
    pub(crate) playable_only: bool,
    /// The house deck whose cards the preview sheet shows.
    pub(crate) preview: Option<usize>,
    /// Whether that sheet leaves out the headings of the card types.
    pub(crate) preview_ungrouped: bool,
    /// How that sheet lays its cards out.
    pub(crate) preview_view: DecksView,
    /// The history sheet lists every card, not only what changed.
    pub(crate) show_all: bool,
    /// The format filter's place in `DECK_FORMATS`.
    pub(crate) format: Option<u8>,
}

impl DecksUi {
    /// Whether a filter leaves any deck out.
    pub(crate) fn has_active_filters(&self) -> bool {
        self.colors != 0
            || self.format.is_some()
            || (self.tab == DecksTab::Mine && self.favourites_only)
            || (self.tab == DecksTab::Mine && self.filing.selected.is_some())
            || self.playable_only
    }

    /// Takes every filter off.
    pub(crate) fn clear_filters(&mut self) {
        self.colors = 0;
        self.format = None;
        self.favourites_only = false;
        self.filing.selected = None;
        self.playable_only = false;
    }
}

/// An Undo the toast lane offers (S-10).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Undo {
    /// What it undoes.
    pub(crate) kind: UndoKind,
    /// Seconds left.
    pub(crate) left: f32,
}

impl LobbyState {
    /// What the Undo on offer says, while one is.
    pub(crate) fn undo_words(&self) -> Option<String> {
        let phrase = match self.undo?.kind {
            UndoKind::Delete => Phrase::ShellDeckDeleted,
            UndoKind::Restore => Phrase::HistoryRestored,
            UndoKind::Replace => return self.build.replaced.as_ref().map(|(_, said)| said.clone()),
        };
        Some(phrase.text(self.lobby.lang()).to_string())
    }
}

/// What an Undo undoes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum UndoKind {
    /// A deck taken off the shelf (`Lobby::staged_delete`).
    Delete,
    /// A version restored from the history sheet (`Library::restored`).
    Restore,
    /// A card no game takes, traded for another in the builder.
    Replace,
}

/// How long an Undo is offered (§2.4: a toast's 6 s).
pub(crate) const UNDO_SECS: f32 = 6.0;

/// A control of the shelf.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DecksPress {
    /// Manage folders, tags and smart collections.
    Filing(organizer::Action),
    /// Show a tab.
    Tab(DecksTab),
    /// Order the shelf.
    Sort(Sort),
    /// Open the builder on it.
    Edit(usize),
    /// Open the builder on the replacement of its missing cards.
    Repair(usize),
    /// A copy of it, kept on the shelf.
    Duplicate(usize),
    /// Its history, in a sheet.
    History(usize),
    /// Star or unstar it.
    Favourite(usize),
    /// Off the shelf, with an Undo.
    Delete(usize),
    /// The Undo toast's action.
    Undo,
    /// The builder on a new deck.
    NewDeck,
    Migrate(migration::Action),
    /// The builder with the import dialog over it.
    Import,
    /// A house deck's cards, in a sheet.
    Preview(usize),
    /// A copy of a house deck, kept here (**Add**).
    Add(usize),
    /// A copy, made the next game's deck (**Add and use**).
    AddAndUse(usize),
    /// Select a format filter (`u8::MAX` clears the filter, `0..9` selects from `DECK_FORMATS`).
    Format(u8),
    /// Toggle type grouping in the Vorlagen preview sheet.
    TogglePreviewGrouped,
    /// Switch the view mode inside the Vorlagen preview sheet.
    SetPreviewView(DecksView),
    /// Close the preview or the history sheet.
    CloseSheet,
    /// The history sheet: show this version.
    Version(i32),
    /// The history sheet: every card, or only the changes.
    ShowAll,
    /// The history sheet: restore the version shown.
    Restore,
    /// The history sheet: the version shown, in the builder's export dialog.
    ExportVersion,
    /// A diff row: a stop for the ring to walk, which does nothing.
    DiffRow,
    /// Ask the library again after a failure.
    Retry,
    /// The history sheet's compare bar: `0` Previous, `1` Current, `2`
    /// Pick….
    Compare(u8),
    /// Over the builder: keep the unsaved edits, restore nothing.
    KeepEdits,
    /// Over the builder: discard the unsaved edits and restore.
    DiscardAndRestore,
    /// Toggle a colour in the colour-identity filter, by its bit
    /// (`deck_picker::COLOR_W` and its kin).
    ToggleColor(u8),
    /// Toggle showing only favourite decks.
    ToggleFavouritesOnly,
    /// Toggle showing only 100% playable decks.
    TogglePlayableOnly,
    /// Reset all active shelf filters and search text.
    ClearFilters,
    /// Clear only the deck search text box.
    ClearSearch,
    /// Open deck `i` with the caret on its name.
    Rename(usize),
}

/// The formats the shelf can be filtered by: the wire's word and the name.
pub(crate) const DECK_FORMATS: [(&str, Phrase); 9] = [
    ("commander", Phrase::PlayFormatCommander),
    ("highlander", Phrase::PlayFormatEuropeanHighlander),
    ("standard", Phrase::PlayFormatStandard),
    ("pioneer", Phrase::PlayFormatPioneer),
    ("modern", Phrase::PlayFormatModern),
    ("legacy", Phrase::PlayFormatLegacy),
    ("vintage", Phrase::PlayFormatVintage),
    ("pauper", Phrase::PlayFormatPauper),
    ("freeform", Phrase::FormatFreeform),
];

/// What lies over the book: a deck's history, or a house deck's cards.
pub(super) fn sheets(
    commands: &mut Commands,
    root: Entity,
    state: &LobbyState,
    kit: Kit,
    scrolled: &Scrolled,
) {
    if state.decks.preview.is_some() && state.decks.tab == DecksTab::House {
        preview_sheet(commands, root, state, kit, scrolled);
    } else if matches!(state.lobby.library().page, Some(Page::History(_))) {
        super::history::sheet(commands, root, state, kit);
    }
}

/// `text` cut to at most `most` characters at a word, with an ellipsis
/// when anything was cut.
pub(super) fn shortened(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_string();
    }
    let cut: String = text.chars().take(most).collect();
    let at = cut.rfind(' ').unwrap_or(cut.len());
    format!(
        "{}\u{2026}",
        cut[..at].trim_end_matches([',', ';', ':', '.', ' '])
    )
}

/// Puts the caret on the name of the deck in the editor, the whole of it
/// chosen: the next letter begins a new one.
fn name_it(state: &mut LobbyState) {
    if !matches!(state.lobby.screen(), Screen::Build) {
        return;
    }
    state.build.nav = crate::buildui::Nav::Field;
    state.build.nav_epoch = state.build.nav_epoch.wrapping_add(1);
    let builder = state.lobby.builder_mut();
    builder.focus_on(BuildField::Name);
    builder.edit_buffer(BuildField::Name, crate::buildui::select_all);
}

impl DecksPress {
    /// What a press on this control does.
    #[allow(clippy::too_many_lines)] // one flat match, read top to bottom
    pub(super) fn handle(self, cx: Cx<'_, '_, '_, '_, '_>) {
        let Cx {
            state,
            prefs,
            scrolled,
            mailbox,
            settings,
        } = cx;
        match self {
            DecksPress::Filing(action) => {
                action.handle(state, prefs);
            }
            DecksPress::Tab(tab) => {
                if state.decks.tab != tab {
                    organizer::close(state);
                    state.decks.tab = tab;
                    state.decks.preview = None;
                }
                if tab == DecksTab::House && state.lobby.library().page != Some(Page::House) {
                    let request = state.lobby.browse_house();
                    dispatch(state, mailbox, request);
                }
            }
            DecksPress::Sort(sort) => {
                if state.decks.sort != sort {
                    state.decks.sort = sort;
                }
            }
            DecksPress::ToggleColor(bit) => {
                state.decks.colors = deck_picker::toggle_color(state.decks.colors, bit);
            }
            DecksPress::ToggleFavouritesOnly => {
                state.decks.favourites_only = !state.decks.favourites_only;
            }
            DecksPress::TogglePlayableOnly => {
                state.decks.playable_only = !state.decks.playable_only;
            }
            DecksPress::ClearFilters => {
                state.decks.clear_filters();
                state.lobby.set_field(Field::DeckSearch, "");
            }
            DecksPress::ClearSearch => {
                state.lobby.set_field(Field::DeckSearch, "");
            }
            DecksPress::Edit(index) => {
                let request = state.lobby.flush_delete();
                dispatch(state, mailbox, request);
                state.commander_pick = None;
                state.build = crate::buildui::BuildUi::opened();
                let request = state.lobby.edit_deck(index);
                dispatch(state, mailbox, request);
            }
            DecksPress::Repair(index) => {
                DecksPress::Edit(index).handle(Cx {
                    state,
                    prefs,
                    scrolled,
                    mailbox,
                    settings,
                });
                state.build.repair = true;
            }
            DecksPress::Rename(index) => {
                DecksPress::Edit(index).handle(Cx {
                    state,
                    prefs,
                    scrolled,
                    mailbox,
                    settings,
                });
                name_it(state);
            }
            DecksPress::Duplicate(index) => {
                let request = state.lobby.duplicate_deck(index);
                dispatch(state, mailbox, request);
            }
            DecksPress::History(index) => {
                if !state.can_use_deck_history() {
                    return;
                }
                if let Some(id) = state.lobby.decks().get(index).map(|d| d.id.clone()) {
                    state.decks.show_all = false;
                    let request = state.lobby.browse_deck_history(&id);
                    dispatch(state, mailbox, request);
                }
            }
            DecksPress::Favourite(index) => {
                if let Some(id) = state.lobby.decks().get(index).map(|d| d.id.clone()) {
                    let mut edit = prefs.edit();
                    edit.toggle_favourite(&id);
                    let kept = shelf::kept_favourites(&edit.favourites, state.lobby.decks());
                    if kept != edit.favourites {
                        edit.favourites = kept;
                    }
                }
            }
            // One at a time: a second press where the first one was would send
            // the first deck away for good and take another.
            DecksPress::Delete(_) if state.lobby.staged_delete().is_some() => {}
            DecksPress::Delete(index) => {
                let earlier = state.lobby.stage_delete(index);
                dispatch(state, mailbox, earlier);
                state.undo = Some(Undo {
                    kind: UndoKind::Delete,
                    left: UNDO_SECS,
                });
            }
            DecksPress::Undo => match state.undo.take().map(|u| u.kind) {
                Some(UndoKind::Delete) => state.lobby.undo_delete(),
                Some(UndoKind::Replace) => super::build_press::replace_undo(state, scrolled),
                Some(UndoKind::Restore) => {
                    let request = state.lobby.undo_restore();
                    dispatch(state, mailbox, request);
                }
                None => {}
            },
            DecksPress::NewDeck => {
                let request = state.lobby.flush_delete();
                dispatch(state, mailbox, request);
                state.commander_pick = None;
                state.build = crate::buildui::BuildUi::opened();
                state.build.naming_new = true;
                state.build.nav = crate::buildui::Nav::Field;
                state.build.nav_epoch = state.build.nav_epoch.wrapping_add(1);
                let request = state.lobby.build_deck();
                dispatch(state, mailbox, request);
                if matches!(state.lobby.screen(), Screen::Build) {
                    let lang = state.lobby.lang();
                    let default_name = Phrase::BuildUntitled.text(lang).to_string();
                    let builder = state.lobby.builder_mut();
                    builder.set_default_name(&default_name);
                    builder.focus_on(baylee_client_core::deckbuilder::BuildField::Name);
                    builder.edit_buffer(
                        baylee_client_core::deckbuilder::BuildField::Name,
                        crate::buildui::select_all,
                    );
                }
            }
            DecksPress::Migrate(action) => migration::press(state, mailbox, action),
            DecksPress::Import => {
                let request = state.lobby.flush_delete();
                dispatch(state, mailbox, request);
                open_import(state, scrolled, mailbox, None);
            }
            DecksPress::Preview(index) => {
                state.decks.preview = Some(index);
                scrolled.set(List::RoomCards, 0.0);
                let choice = state
                    .lobby
                    .library()
                    .house
                    .get(index)
                    .map(|d| (d.id.clone(), d.version));
                if let Some((id, version)) = choice {
                    let request = state.lobby.preview_version(&id, version);
                    dispatch(state, mailbox, request);
                }
            }
            DecksPress::TogglePreviewGrouped => {
                state.decks.preview_ungrouped = !state.decks.preview_ungrouped;
            }
            DecksPress::SetPreviewView(view) => {
                state.decks.preview_view = view;
                scrolled.set(List::RoomCards, 0.0);
            }
            DecksPress::Add(index) => {
                state.decks.preview = None;
                let request = state.lobby.copy_house_then(index, AfterCopy::Keep);
                dispatch(state, mailbox, request);
            }
            DecksPress::AddAndUse(index) => {
                state.decks.preview = None;
                let request = state.lobby.copy_house_then(index, AfterCopy::Use);
                if request.is_some() && state.play.picker {
                    super::deck_picker::finish(state);
                    state.play.picker = false;
                }
                dispatch(state, mailbox, request);
            }
            DecksPress::Format(at) => {
                state.decks.format = if at == u8::MAX || state.decks.format == Some(at) {
                    None
                } else {
                    Some(at)
                };
            }
            DecksPress::CloseSheet => {
                state.decks.preview = None;
                state.confirm_restore = false;
                if matches!(state.lobby.library().page, Some(Page::History(_))) {
                    state.lobby.close_library();
                }
            }
            DecksPress::Compare(at) => {
                let compare = match at {
                    0 => Compare::Previous,
                    1 => Compare::Current,
                    _ => Compare::Pick(None),
                };
                let request = state.lobby.compare_with(compare);
                dispatch(state, mailbox, request);
            }
            DecksPress::KeepEdits => state.confirm_restore = false,
            DecksPress::DiscardAndRestore => {
                state.confirm_restore = false;
                let request = state.lobby.restore_version();
                // The edits it discards must not land on top of the restore.
                if request.is_some() {
                    let visit = state.lobby.builder().visit();
                    state.deck_saves.withdraw(visit);
                    state.lobby.builder_mut().discard_edits();
                }
                dispatch(state, mailbox, request);
            }
            DecksPress::Version(version) => {
                if let Some(Page::History(id)) = state.lobby.library().page.clone() {
                    let request = state.lobby.preview_version(&id, version);
                    dispatch(state, mailbox, request);
                }
            }
            DecksPress::ShowAll => state.decks.show_all = !state.decks.show_all,
            DecksPress::DiffRow => {}
            DecksPress::ExportVersion => {
                if let Some(version) = super::history::version_rows(state) {
                    state.lobby.builder_mut().open_version_export(version);
                }
            }
            DecksPress::Restore => {
                if matches!(state.lobby.screen(), Screen::Build) && state.lobby.builder().dirty() {
                    state.confirm_restore = true;
                    return;
                }
                let request = state.lobby.restore_version();
                dispatch(state, mailbox, request);
            }
            DecksPress::Retry => retry(state, mailbox),
        }
    }
}

pub(super) fn retry(state: &mut LobbyState, mailbox: &Mailbox) {
    let request = match state.lobby.library().page.clone() {
        Some(Page::History(id)) => state.lobby.browse_deck_history(&id),
        _ => state.lobby.browse_house(),
    };
    dispatch(state, mailbox, request);
}
