//! The cards the stored decks wait for: `GET /manage/cards/wanted`.

use serde::Deserialize;

use super::cards::Coverage;

/// `GET /manage/cards/wanted`: every card that lies in a deck stored at the
/// gateway or kept at Baylee Central, and that no game takes yet.
///
/// Sums alone: no account, no deck and no title is in it. The decks at Central
/// are sealed, so of those only the accounts are known.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct WantedCards {
    /// The gateway's clock when it counted.
    pub at: String,
    /// The decks stored there.
    pub stored: DeckSum,
    /// Those of them with at least one such card, and every account with one
    /// in a deck there or at Central.
    pub waiting: DeckSum,
    /// The accounts with one in a deck at Central.
    pub central: u64,
    /// The cards, those most accounts wait for first.
    pub cards: Vec<WantedCard>,
    /// How many there are.
    pub total: u64,
}

/// So many decks of so many accounts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct DeckSum {
    /// The decks.
    pub decks: u64,
    /// The accounts they belong to.
    pub accounts: u64,
}

/// One such card.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct WantedCard {
    /// Its `CardIndex`.
    pub card: u32,
    /// Its English name.
    pub name: String,
    /// The set it was first printed in.
    pub set: String,
    /// Scryfall's id of the card, which a list of work names it by.
    pub oracle_id: String,
    /// How far the gateway's build plays it.
    pub coverage: Coverage,
    /// Why it stays out, in the gateway's word; none where it can be written.
    pub never: Option<String>,
    /// The decks stored there that it is in.
    pub decks: u64,
    /// The accounts with it in a deck there or at Central.
    pub accounts: u64,
    /// The accounts with it in a deck at Central.
    pub central: u64,
    /// The stored decks for each format.
    pub formats: Vec<FormatSum>,
}

/// One format's share of a card.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct FormatSum {
    /// Scryfall's key.
    pub format: String,
    /// The decks.
    pub decks: u64,
    /// The accounts they belong to.
    pub accounts: u64,
}

impl WantedCard {
    /// Its sums over all decks, or over those of `format`. None where it is in
    /// no deck of that.
    #[must_use]
    pub fn sum(&self, format: Option<&str>) -> Option<DeckSum> {
        let Some(format) = format else {
            return Some(DeckSum {
                decks: self.decks,
                accounts: self.accounts,
            });
        };
        let of = self.formats.iter().find(|of| of.format == format)?;
        Some(DeckSum {
            decks: of.decks,
            accounts: of.accounts,
        })
    }
}

/// Which of the cards are listed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Which {
    /// Those that can still be written.
    #[default]
    Open,
    /// Those a part of which plays already.
    Part,
    /// Those that stay out.
    Never,
}

impl Which {
    /// Every one, in the order a page offers them.
    pub const ALL: [Self; 3] = [Self::Open, Self::Part, Self::Never];

    /// Whether `card` is one of them.
    #[must_use]
    pub fn holds(self, card: &WantedCard) -> bool {
        match self {
            Self::Open => card.never.is_none(),
            Self::Part => card.never.is_none() && card.coverage == Coverage::Partial,
            Self::Never => card.never.is_some(),
        }
    }
}
