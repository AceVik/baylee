//! Finished games: `GET /manage/games`.

use serde::Deserialize;

/// What kind of game was played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Played {
    /// A room of the lobby.
    Room,
    /// A ranked duel.
    Ranked,
    /// A match of a draft.
    Draft,
    /// An encounter of the Adventure.
    Adventure,
    /// A Daily or Weekly challenge.
    Challenge,
    /// A fight of a Tower run.
    Tower,
    /// A table of the evaluation lab.
    Lab,
    /// Nothing says it: a game from before kinds were kept, or a kind this
    /// client does not know.
    #[default]
    #[serde(other)]
    Unknown,
}

impl Played {
    /// Every kind, in the order a page lists them.
    pub const ALL: [Self; 8] = [
        Self::Ranked,
        Self::Room,
        Self::Draft,
        Self::Tower,
        Self::Adventure,
        Self::Challenge,
        Self::Lab,
        Self::Unknown,
    ];

    /// The gateway's word for it.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Room => "room",
            Self::Ranked => "ranked",
            Self::Draft => "draft",
            Self::Adventure => "adventure",
            Self::Challenge => "challenge",
            Self::Tower => "tower",
            Self::Lab => "lab",
            Self::Unknown => "unknown",
        }
    }
}

/// How a game ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    /// Somebody won.
    Won,
    /// Nobody won, by the rules.
    Drawn,
    /// Somebody won because the others gave up. A gateway whose engine does
    /// not say so counts these among [`Self::Won`].
    GivenUp,
    /// Everybody left, and the house did not play it to an end.
    Abandoned,
    /// An administrator ended it: void.
    Closed,
    /// Its engine or the gateway stopped while it ran: void.
    CutOff,
    /// Another way.
    #[default]
    #[serde(other)]
    Other,
}

/// `GET /manage/games`: a page of finished games, the newest first.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct GamePage {
    /// The games.
    pub games: Vec<Game>,
    /// What the next page begins after; none on the last one.
    pub next: Option<String>,
}

/// One finished game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Game {
    /// Its id.
    pub id: String,
    /// What kind it was.
    pub kind: Played,
    /// Its format, by Scryfall's key; none where nothing says it.
    pub format: Option<String>,
    /// When it began.
    pub started_at: String,
    /// When it ended; none for one that was cut off.
    pub ended_at: Option<String>,
    /// How long it took.
    pub length_secs: Option<u64>,
    /// Its turns.
    pub turns: Option<u32>,
    /// How it ended.
    pub end: End,
    /// The engine's build that played it.
    pub build: Option<String>,
    /// Who sat there, in seat order.
    pub chairs: Vec<Chair>,
}

/// Who a chair of a finished game was.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sitter {
    /// A person.
    Person,
    /// The house AI.
    House,
    /// A language model, or an AI player of the ranked ladder.
    Model,
    /// Nothing says it.
    #[default]
    #[serde(other)]
    Unknown,
}

/// A chair of a finished game.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Chair {
    /// Which.
    pub seat: u8,
    /// Who it was.
    pub sitter: Sitter,
    /// `Name#Tag`; none for a ranked chair, which Baylee Central alone can
    /// name, for one no account held, and for an account that is gone.
    pub player: Option<String>,
    /// Their account at the gateway, where `player` is one.
    pub account_id: Option<String>,
    /// Which level of the house AI or which model it was.
    pub mind: Option<String>,
    /// The colours of its deck, `WUBRG`; empty for a colourless one.
    pub colours: Option<String>,
    /// Its commander, by name.
    pub commander: Option<String>,
    /// Whether it won.
    pub won: bool,
}

/// `GET /manage/games/{id}/decks`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct GameDecks {
    /// Whether the gateway's operator lets no administrator see cards.
    pub switched_off: bool,
    /// Whether the asker sits at a table or in a draft with somebody who played it.
    pub seated: bool,
    /// The deck of each chair, in the order of the chairs.
    pub decks: Vec<DeckLines>,
}

/// The cards of a deck, a line for each name: `4 Forest`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct DeckLines {
    /// Its commanders.
    pub commanders: Vec<String>,
    /// The deck.
    pub cards: Vec<String>,
    /// Its sideboard.
    pub sideboard: Vec<String>,
}
