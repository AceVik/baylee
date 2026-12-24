//! The player's book as it lies on the table: whether it is open, and the
//! seals on it. What stands in it is `lobby::profilebook`.

use baylee_client_core::lobby::home::book::Seal;
use bevy::prelude::*;

/// Whether the book lies open.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Opened {
    /// It lies open: in front, or behind a page that was opened from it.
    pub(crate) open: bool,
    /// A later leaf of a chapter lies open: the way back leads to the first.
    pub(crate) deep: bool,
    /// That way was taken, for the book to turn back.
    pub(crate) back: bool,
}

/// A press that belongs to the book.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BookPress {
    /// Open it, or come back to it.
    Open,
    /// What there is to say about another version.
    News,
}

/// The seals on the book, told by `lobby::ranked_profile`.
#[derive(Resource, Clone, PartialEq, Default, Debug)]
pub(in crate::lobby) struct Seals(pub(in crate::lobby) Vec<Seal>);
