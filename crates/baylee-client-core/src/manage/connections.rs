//! How well people stay connected: `GET /manage/statistics/connections`.

use serde::Deserialize;

/// `GET /manage/statistics/connections`: lost connections, clocks that ran out
/// and how fast the games answer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Connections {
    /// The gateway's clock when it counted.
    pub at: String,
    /// How many days it covers.
    pub days: u16,
    /// How many games are still to be read before every game is in it.
    pub waiting: u64,
    /// Since when the answers are timed.
    pub answers_since: Option<String>,
    /// The period.
    pub now: Losses,
    /// The one before it.
    pub before: Losses,
    /// How fast the games answered at each hour of the day in UTC: 24 rows from
    /// midnight, all days of the period together.
    pub hours: Vec<Answers>,
}

/// A period's sums, from the kept records of its games.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Losses {
    /// The games they are of.
    pub games: u64,
    /// Games in which somebody lost the connection.
    pub games_with_a_loss: u64,
    /// How often a connection was lost.
    pub lost: u64,
    /// How often the player was back before the house sat down for them.
    pub back: u64,
    /// How often the house sat down for a player who was gone.
    pub stood_in: u64,
    /// Chairs that lost a game the house was finishing for them after their
    /// connection was lost.
    pub games_lost: u64,
    /// How often a decision's clock ran out.
    pub clocks: u64,
    /// Games in which one did.
    pub games_with_a_clock: u64,
    /// How fast the games answered.
    pub answers: Answers,
}

/// How long the games took to answer a player's action: the engine and the way
/// to it, not the player's own network.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Answers {
    /// How many answers were timed.
    pub count: u64,
    /// Half were at least this fast, in milliseconds. It is the upper end of a
    /// step of a fixed scale, each about a third longer than the one before.
    pub median_ms: Option<u32>,
    /// 95 of 100 were at least this fast.
    pub p95_ms: Option<u32>,
}
