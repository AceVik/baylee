//! Cards, their blocks and the sets: `GET /manage/cards`,
//! `GET /manage/cards/blocks`, `GET /manage/sets`.

use serde::Deserialize;

/// How far the gateway's build plays a card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    /// In full, and a test plays it.
    Implemented,
    /// Read in full from its text; no test plays it yet.
    Generated,
    /// In part.
    Partial,
    /// As a stub, which does not play.
    Unimplemented,
    /// Not at all.
    #[default]
    #[serde(other)]
    Absent,
}

impl Coverage {
    /// The gateway's word for it.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Implemented => "implemented",
            Self::Generated => "generated",
            Self::Partial => "partial",
            Self::Unimplemented => "unimplemented",
            Self::Absent => "absent",
        }
    }
}

/// `GET /manage/cards`: the cards a search finds, at most fifty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct CardPage {
    /// The cards, those whose name begins with the text first.
    pub cards: Vec<Card>,
    /// How many it finds.
    pub total: u64,
}

/// One card.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Card {
    /// Its `CardIndex`.
    pub card: u32,
    /// Its English name.
    pub name: String,
    /// The set it was first printed in.
    pub set: String,
    /// How far it plays.
    pub coverage: Coverage,
    /// The block in force on it.
    pub block: Option<Block>,
}

/// A card taken out of play on this gateway, now or once.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Block {
    /// Its id, which lifting it names.
    pub id: String,
    /// The card's `CardIndex`.
    pub card: u32,
    /// The card's English name.
    pub name: String,
    /// Why, which players read.
    pub reason: String,
    /// Since when.
    pub at: String,
    /// Until when; none for good.
    pub until: Option<String>,
    /// Who ordered it, where the gateway can name them.
    pub by: Option<String>,
    /// When it was lifted, if it was.
    pub lifted_at: Option<String>,
    /// Who lifted it, where the gateway can name them.
    pub lifted_by: Option<String>,
    /// Whether it is in force: not lifted, and its end is still ahead.
    pub in_force: bool,
}

/// `GET /manage/cards/blocks`: the blocks, those in force first and then the
/// newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct BlockPage {
    /// The blocks.
    pub blocks: Vec<Block>,
    /// How many there are.
    pub total: u64,
}

/// `GET /manage/sets`: how complete each set is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Sets {
    /// All cards together.
    pub pool: SetLine,
    /// The sets in the order of their release, the oldest first.
    pub sets: Vec<SetLine>,
}

/// One set's progress, in the cards first printed there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SetLine {
    /// Scryfall's set code; empty for all cards together.
    pub code: String,
    /// Its cards.
    pub total: u32,
    /// Played in full, and tested.
    pub implemented: u32,
    /// Played in full, untested.
    pub generated: u32,
    /// Played in part.
    pub partial: u32,
    /// Stubs.
    pub unimplemented: u32,
    /// Nothing there.
    pub absent: u32,
}

impl SetLine {
    /// The cards that play in full.
    #[must_use]
    pub fn playable(&self) -> u32 {
        self.implemented + self.generated
    }

    /// [`Self::playable`] as a share of all; a set without cards has none.
    #[must_use]
    pub fn share(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            f64::from(self.playable()) / f64::from(self.total)
        }
    }
}

/// `GET /manage/sets/{code}`: one set's cards.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SetCards {
    /// The set.
    pub set: SetLine,
    /// Its cards, in the order of their index.
    pub cards: Vec<SetCard>,
}

/// One card of a set.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SetCard {
    /// Its `CardIndex`.
    pub card: u32,
    /// Its English name.
    pub name: String,
    /// How far it plays.
    pub coverage: Coverage,
    /// What a partial card lacks, in its author's words.
    pub note: Option<String>,
}
