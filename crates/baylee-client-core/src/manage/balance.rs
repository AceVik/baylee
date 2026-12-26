//! Who wins: `GET /manage/statistics/balance`.

use serde::Deserialize;

use super::sums::Share;

/// `GET /manage/statistics/balance`: what a period's finished games say about
/// the balance of the game. Nothing under [`Self::share_from`] games is in it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Balance {
    /// The gateway's clock when it counted.
    pub at: String,
    /// How many days it covers.
    pub days: u16,
    /// How many finished games are still to be read: the sizes of the decks and
    /// who began come from there.
    pub waiting: u64,
    /// How many games a share must be of to be told.
    pub share_from: u64,
    /// Since when a game says who began; none while no game does.
    pub began_since: Option<String>,
    /// The period.
    pub now: Sums,
    /// The one before it.
    pub before: Sums,
}

/// A period's sums.
///
/// The shares are of the chairs of games of two that one of them won:
/// an even game is at one half. A chair the house or a model played counts as
/// one that a person played, unless only games among people were asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Sums {
    /// The games they are of.
    pub games: u64,
    /// The chair that began; none under `share_from`.
    pub began: Option<Share>,
    /// The same for each format, the most played first.
    pub began_by_format: Vec<FormatShare>,
    /// By the colours of the deck, the most played first.
    pub colours: Vec<ColourShare>,
    /// By the commander, the most played first.
    pub commanders: Vec<CommanderShare>,
    /// By the number of cards in the deck, the smallest first.
    pub deck_sizes: Vec<SizeShare>,
    /// On which turn every finished game ended, however many sat there; the
    /// first turn first, and only turns on which one did.
    pub turns: Vec<TurnEnds>,
}

/// A share of one format's games.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct FormatShare {
    /// Which, by Scryfall's key; none for games that say none.
    pub format: Option<String>,
    /// How often.
    #[serde(flatten)]
    pub share: Share,
}

/// A share of the decks of one colour identity.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ColourShare {
    /// Its letters in `WUBRG` order; empty for colourless.
    pub colours: String,
    /// How often.
    #[serde(flatten)]
    pub share: Share,
}

/// A share of the decks with one commander.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct CommanderShare {
    /// Its `CardIndex`.
    pub card: u32,
    /// Its English name.
    pub name: String,
    /// How often.
    #[serde(flatten)]
    pub share: Share,
}

/// A share of the decks of one size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SizeShare {
    /// The fewest cards.
    pub from: u16,
    /// The most; none for any number.
    pub to: Option<u16>,
    /// How often.
    #[serde(flatten)]
    pub share: Share,
}

/// The games that ended on one turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct TurnEnds {
    /// The turn. The last row is every later turn together where
    /// [`Self::later`] says so.
    pub turn: u32,
    /// Whether later turns are in it.
    pub later: bool,
    /// Somebody won.
    pub won: u64,
    /// Nobody won, by the rules.
    pub drawn: u64,
    /// The others gave up; in `won` for engines that do not say so.
    pub given_up: u64,
    /// Another end.
    pub other: u64,
}
