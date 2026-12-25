//! What is played and how it goes: `GET /manage/statistics/modes`.

use serde::Deserialize;

use super::games::Played;

/// `GET /manage/statistics/modes`: each kind of game a person sat in, begun,
/// finished and given up. The Tower's floors and the Daily and Weekly tasks are
/// Baylee Central's to tell (`Ask::Challenges`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Modes {
    /// The gateway's clock when it counted.
    pub at: String,
    /// How many days it covers.
    pub days: u16,
    /// Each kind played in either period.
    pub modes: Vec<Mode>,
}

/// One kind of game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Mode {
    /// Which.
    pub kind: Played,
    /// The period.
    pub now: ModeSums,
    /// The one before it.
    pub before: ModeSums,
}

/// What became of one kind's games.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ModeSums {
    /// Begun.
    pub begun: u64,
    /// A person won.
    pub won: u64,
    /// Nobody who is a person won.
    pub lost: u64,
    /// Drawn.
    pub drawn: u64,
    /// Of `won` and `lost`, those that ended because a side gave up.
    pub given_up: u64,
    /// Everybody left.
    pub abandoned: u64,
    /// Ended without a result: closed by an administrator, or stopped.
    pub void: u64,
    /// The median of their length.
    pub median_secs: Option<u64>,
}
