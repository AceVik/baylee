//! Whether the player's own book is open, and at which chapter. What stands
//! in it is `lobby::profilebook`.

use crate::lobby::over;
use crate::lobby::{Hub, LobbyState, Screen};
use baylee_client_core::lobby::profilebook::Chapter;
use baylee_client_core::lobby::strips;
use bevy::prelude::*;

/// Whether the book lies open.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
#[allow(clippy::struct_excessive_bools)] // independent facts of one book
pub(crate) struct Opened {
    /// It was opened, and nobody has put it away. Whether it still lies there
    /// is [`LobbyState::book_open`]'s to say, so this is seen by nobody else.
    open: bool,
    /// The pages it was opened over ([`over::pages`]), less those that have
    /// gone since.
    on: u64,
    /// The chapter that is read, or was asked for last.
    pub(crate) chapter: Chapter,
    /// Somebody asked for that chapter, for the book to turn to it.
    pub(crate) turn: bool,
    /// A later leaf of a chapter lies open: the way back leads to an
    /// earlier one.
    pub(crate) deep: bool,
    /// That way was taken, for the book to turn back.
    pub(crate) back: bool,
}

/// A press that belongs to the book.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BookPress {
    /// Open it, or come back to it.
    Open,
    /// Open it at a chapter, or turn to that one.
    Chapter(Chapter),
    /// What there is to say about another version.
    News,
}

impl LobbyState {
    /// Lays the own book open at a chapter, in whichever window: in the
    /// home's picture, or as the page itself where there is no home. Whoever
    /// reads that chapter already keeps the leaf it is open at.
    pub(crate) fn read_book(&mut self, chapter: Chapter) {
        // Nor does a sheet of the table's page lie over it: whoever asked for
        // the book would see nothing of it.
        if self.play.sheet.is_some() || self.play.password_for.is_some() || self.play.picker {
            super::super::play::close_sheet(self);
        }
        self.planes = None;
        self.hub = Hub::Play;
        if self.reads(chapter) {
            return;
        }
        self.book = Opened {
            open: true,
            on: over::pages(self),
            chapter,
            turn: true,
            ..Opened::default()
        };
    }

    /// Whether the own book lies open: in front, or behind the editor, a
    /// replay or a sheet, which all lead back to it.
    ///
    /// The one rule for everything that can end it: the book belongs to the
    /// page it was opened on. It is closed the moment another page comes up,
    /// whoever brought that up, or something else takes the screen. Nothing
    /// that leads to a page has to think of the book.
    pub(crate) fn book_open(&self) -> bool {
        self.book.open && self.leads_back_to_the_book() && over::pages(self) & !self.book.on == 0
    }

    /// Whether what has the screen leaves the book where it is.
    fn leads_back_to_the_book(&self) -> bool {
        match self.lobby.screen() {
            // A waiting room is a page of its own.
            Screen::Table => self.room_away || !strips::in_the_room(&self.lobby, false),
            // The two that are opened out of it.
            Screen::Build | Screen::Replay(_) => true,
            Screen::SignIn { .. } | Screen::Seated(_) => false,
        }
    }

    /// Puts the book away.
    pub(crate) fn shut_the_book(&mut self) {
        self.book = Opened::default();
    }

    /// Whether this chapter of the own book is the lobby's page. What lies
    /// over it, a sheet or the editor, is not asked.
    pub(crate) fn reads(&self, chapter: Chapter) -> bool {
        self.book_open() && self.book.chapter == chapter
    }
}

/// Writes down what the rule says, so that a book another page has closed
/// does not come back when that page goes, and a page that has gone closes it
/// when it comes again.
pub(super) fn follow(state: &mut ResMut<LobbyState>) {
    if !state.book.open {
        return;
    }
    if !state.book_open() {
        state.shut_the_book();
        return;
    }
    let on = state.book.on & over::pages(state);
    if state.book.on != on {
        state.book.on = on;
    }
}
