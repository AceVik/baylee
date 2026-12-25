//! How the AIs do at this gateway: `GET /manage/statistics/ai`.

use serde::Deserialize;

use super::sums::Tally;

/// `GET /manage/statistics/ai`: the house's levels and the language models, each
/// against people and against other AIs. The AI players of the ladder are
/// Baylee Central's to name (`Ask::AiResults`); here they are models like others.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiResults {
    /// The gateway's clock when it counted.
    pub at: String,
    /// How many days it covers.
    pub days: u16,
    /// How many games are still to be read before every game is in it.
    pub waiting: u64,
    /// Each that played in either period, the most played first.
    pub ais: Vec<AiSums>,
}

/// One AI.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiSums {
    /// What it is.
    pub kind: AiKind,
    /// The house's level, or the model as its program names itself, which
    /// nobody checked; none where nothing says it.
    pub name: Option<String>,
    /// The period.
    pub now: AiTallies,
    /// The one before it.
    pub before: AiTallies,
}

/// What an AI is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiKind {
    /// The house.
    House,
    /// A language model, or another program at a player's chair.
    Model,
    /// A trained net.
    Net,
    /// Another.
    #[default]
    #[serde(other)]
    Unknown,
}

/// A period of an AI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiTallies {
    /// Games with a person at the table.
    pub people: Tally,
    /// Games with nobody but AIs.
    pub ais: Tally,
    /// The median of all its games' length.
    pub median_secs: Option<u64>,
    /// The median of their turns.
    pub median_turns: Option<u32>,
    /// The answers its chairs gave.
    pub answers: u64,
    /// Answers the house gave at its chair because it was gone. An answer that
    /// its own program made up without asking the model is not among them: no
    /// record says so.
    pub stood_in: u64,
    /// Games with such an answer.
    pub games_stood_in: u64,
}
