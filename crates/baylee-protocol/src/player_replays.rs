//! Public game history. No account ids, deck details or seat permissions.
use serde::{Deserialize, Serialize};

/// A visitor's page of finished games.
/// @openapi
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerReplays {
    /// @description Finished games on this gateway, newest first.
    pub games: Vec<PlayerReplay>,
    /// @description Pass this game id back as `after` for the next page.
    pub next: Option<String>,
}

/// One finished game as it appears in the player's book.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerReplay {
    /// @description Gateway game id.
    pub game: String,
    /// @description UTC calendar day the game ended.
    /// @openapi format: date
    pub day: String,
    /// @description Common deck format, absent at a mixed table.
    pub format: Option<String>,
    /// @description Where the game was played.
    pub kind: ReplayKind,
    #[expect(clippy::doc_markdown, reason = "OpenAPI literal wire values")]
    /// @description Game type from the public table settings.
    /// @openapi enum: [Duel, FreeForAll, Teams, TwoHeadedGiant, Star, Traitor, Emperor, Archenemy, HiddenTeams]
    pub game_type: String,
    #[expect(clippy::doc_markdown, reason = "OpenAPI literal wire values")]
    /// @description Enabled modes (five_lands, same_deck, planechase).
    pub modes: Vec<String>,
    /// @description Seat of the person whose games were requested.
    pub seat: u8,
    /// @description Result from that seat.
    pub result: ReplayResult,
    /// @description Change to the player's rating in a ranked game.
    pub elo_change: Option<i32>,
    /// @description Players and opponents, in seat order starting at zero.
    pub seats: Vec<PlayerReplaySeat>,
    /// @description Whether this gateway offers a tape of the game.
    pub watchable: bool,
}

/// The table that made the recording.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayKind {
    /// Open room.
    Room,
    /// Ranked duel.
    Ranked,
}

/// A finished game's result for one player.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayResult {
    /// The player won.
    Won,
    /// The player lost.
    Lost,
    /// The game was drawn.
    Draw,
}

/// One chair of a public game.
/// @openapi
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerReplaySeat {
    /// @description Kind of participant.
    pub who: ReplayParticipant,
    /// @description A public handle. Use the neutral label for the kind when absent.
    pub name: Option<String>,
}

/// The labels a visitor may see.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayParticipant {
    /// A person, including a former player.
    Player,
    /// A house seat.
    House,
    /// A model or AI account.
    Model,
}
