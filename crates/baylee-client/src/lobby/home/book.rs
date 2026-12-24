//! Whether the player's book on the table is open. What stands in it is
//! `lobby::profilebook`.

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
