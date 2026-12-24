//! The chapters and their bookmarks.

use crate::i18n::Phrase;

/// One of the open book's two pages.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Side {
    /// Read first.
    #[default]
    Left,
    /// Read second.
    Right,
}

/// What the book is about, in the order of its bookmarks.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum Chapter {
    /// Who this is, and what stands out.
    #[default]
    Overview,
    /// The seasons.
    Ranked,
    /// What this player plays.
    Decks,
    /// What was earned.
    Awards,
    /// The games this device knows.
    Games,
    /// The page's own look.
    Look,
}

impl Chapter {
    /// Every chapter.
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Ranked,
        Self::Decks,
        Self::Awards,
        Self::Games,
        Self::Look,
    ];

    /// The bookmarks: six for the book's owner, four for a visitor.
    #[must_use]
    pub const fn tabs(owner: bool) -> &'static [Self] {
        if owner {
            &Self::ALL
        } else {
            Self::ALL.first_chunk::<4>().expect("six chapters")
        }
    }

    /// Its stable name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Ranked => "ranked",
            Self::Decks => "decks",
            Self::Awards => "awards",
            Self::Games => "games",
            Self::Look => "look",
        }
    }

    /// The word on its bookmark.
    #[must_use]
    pub const fn name(self) -> Phrase {
        match self {
            Self::Overview => Phrase::BookTabOverview,
            Self::Ranked => Phrase::AwardGroupRanked,
            Self::Decks => Phrase::BookTabDecks,
            Self::Awards => Phrase::BookTabAwards,
            Self::Games => Phrase::BookTabGames,
            Self::Look => Phrase::BookTabLook,
        }
    }

    /// Whether it is written in the book. The games and the look still have
    /// their sheets, which their bookmarks open.
    #[must_use]
    pub const fn written(self) -> bool {
        !matches!(self, Self::Games | Self::Look)
    }
}
