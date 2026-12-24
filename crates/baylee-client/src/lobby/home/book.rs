//! Whether the player's own book is open, and at which chapter. What stands
//! in it is `lobby::profilebook`.

use crate::lobby::{Hub, LobbyState};
use baylee_client_core::lobby::profilebook::Chapter;

/// Whether the book lies open.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Opened {
    /// It lies open: in front, or behind the editor or a replay that was
    /// opened from it.
    pub(crate) open: bool,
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
    /// home's picture, or as the page itself where there is no home.
    pub(crate) fn read_book(&mut self, chapter: Chapter) {
        self.planes = None;
        self.hub = Hub::Play;
        self.book = Opened {
            open: true,
            chapter,
            turn: true,
            ..Opened::default()
        };
    }

    /// Whether this chapter of the own book is the lobby's page. What lies
    /// over it, a sheet or the editor, is not asked.
    pub(crate) fn reads(&self, chapter: Chapter) -> bool {
        self.book.open && self.hub == Hub::Play && self.book.chapter == chapter
    }
}
