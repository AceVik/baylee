//! What is done with the cards: `GET /manage/statistics/cards`.

use serde::Deserialize;

use super::cards::Coverage;

/// `GET /manage/statistics/cards`: the cards of a period and what became of the
/// decks they were in.
///
/// Counted from the kept records of finished games, one after the other in the
/// background, and only the decks of people: no deck and no player is in it. What
/// a card did in the games ([`Use::cast`], [`Use::used`]) is known since
/// [`Self::acts_since`] and what was reported since [`Self::reports_since`];
/// before that it was not counted, which is not "never".
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct CardUse {
    /// The gateway's clock when it counted.
    pub at: String,
    /// How many days it covers.
    pub days: u16,
    /// How many games are still to be read before every game is in it.
    pub waiting: u64,
    /// Since when a game says which cards were cast and used; none while no
    /// game does.
    pub acts_since: Option<String>,
    /// Since when a report's game is counted.
    pub reports_since: Option<String>,
    /// How many decided decks a card must have been in for its share of wins
    /// to be told ([`Use::won`]).
    pub share_from: u64,
    /// All cards of each coverage together, whatever list was asked for.
    pub coverage: Vec<CoverageUse>,
    /// The cards of the list that was asked for, in its order.
    pub cards: Vec<CardRow>,
    /// How many the list has.
    pub total: u64,
}

/// All cards of one coverage together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct CoverageUse {
    /// Which.
    pub coverage: Coverage,
    /// How many cards the pool has of it.
    pub cards: u64,
    /// How many of them no deck of a counted game ever held.
    pub never: u64,
    /// How many of them were in a deck in the period.
    pub played: u64,
    /// The same in the period before.
    pub played_before: u64,
    /// The sums of its cards.
    pub now: Use,
    /// The same in the period before.
    pub before: Use,
}

/// One card.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct CardRow {
    /// Its `CardIndex`.
    pub card: u32,
    /// Its English name.
    pub name: String,
    /// How far this build plays it.
    pub coverage: Coverage,
    /// In the period.
    pub now: Use,
    /// In the period before.
    pub before: Use,
}

/// What became of a card, in counts. A deck counts once for each game it was
/// played in, however many copies it held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Use {
    /// Decks it was in.
    pub decks: u64,
    /// Those that won or lost. A drawn game and one without a result decide
    /// nothing.
    pub decided: u64,
    /// Those that won; none under [`CardUse::share_from`] decided ones.
    pub won: Option<u64>,
    /// How often it was cast or played as a land, by anybody at the table, the
    /// house and models among them.
    pub cast: u64,
    /// How often an ability of it went on the stack.
    pub used: u64,
    /// Games it was in that ended without a result because the engine or the
    /// gateway stopped.
    pub cut_off: u64,
    /// Games it was in that somebody reported a fault about.
    pub reported: u64,
}

impl Use {
    /// The share of the decided decks that won, where it is told.
    #[must_use]
    pub fn share(self) -> Option<f64> {
        super::sums::Share {
            games: self.decided,
            won: self.won?,
        }
        .share()
    }
}

/// In which order the cards come, and which.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardList {
    /// Those in the most decks first.
    #[default]
    Played,
    /// Those that won most of their games first; only those with a share.
    Won,
    /// Those that won least of their games first; only those with a share.
    Lost,
    /// Those cast most often first.
    Cast,
    /// Those in the most stopped or reported games first.
    Faults,
    /// Those no deck of a counted game ever held, by name.
    Never,
}

impl CardList {
    /// Every list, in the order a page offers them.
    pub const ALL: [Self; 6] = [
        Self::Played,
        Self::Won,
        Self::Lost,
        Self::Cast,
        Self::Faults,
        Self::Never,
    ];

    /// The gateway's word for it.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Played => "played",
            Self::Won => "won",
            Self::Lost => "lost",
            Self::Cast => "cast",
            Self::Faults => "faults",
            Self::Never => "never",
        }
    }
}
