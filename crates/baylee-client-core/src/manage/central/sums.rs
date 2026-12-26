//! More sums of Central's: the ladder's Elo and waiting times, how each AI
//! player does, the Daily and Weekly tasks and the Tower, and the chat's
//! health. No account is in any of them but an AI player's.

use serde::Deserialize;

use super::Id;
use crate::manage::ai_results::AiKind;
use crate::manage::sums::Tally;

/// `Ask::Ladder`: how the Elo is spread and moves, how long people wait and who
/// goes up and down.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Ladder {
    /// Each format as it stands now, in this season.
    pub formats: Vec<LadderFormat>,
    /// Each day of the period and each format with a settled match on it, the
    /// oldest first.
    pub days: Vec<LadderDay>,
    /// The period.
    pub now: LadderSums,
    /// The one before it.
    pub before: LadderSums,
}

/// One format's ratings.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct LadderFormat {
    /// Which.
    pub format: String,
    /// Of people.
    pub people: Spread,
    /// Of AI players.
    pub ais: Spread,
}

/// How ratings are spread.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Spread {
    /// How many accounts have one.
    pub accounts: u64,
    /// Half are at least this high.
    pub median: Option<i32>,
    /// Their mean.
    pub mean: Option<i32>,
    /// How many in each step of 100 points, the lowest first; empty steps are
    /// left out.
    pub steps: Vec<EloStep>,
}

/// The ratings from [`Self::from`] to 99 above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct EloStep {
    /// The lowest of them.
    pub from: i32,
    /// How many accounts.
    pub accounts: u64,
}

/// One format's settled matches on one day.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct LadderDay {
    /// The day.
    pub day: i64,
    /// Which format.
    pub format: String,
    /// People's side of it.
    pub people: Movement,
    /// The AI players'.
    pub ais: Movement,
    /// People that rose to a higher league or division.
    pub up: u64,
    /// People that fell to a lower one.
    pub down: u64,
}

/// How ratings moved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Movement {
    /// Results: a match between two of the same side is two.
    pub results: u64,
    /// The points they gained together, less those they lost. Above zero for
    /// all together, the ladder rises.
    pub gained: i64,
    /// The mean rating after the last result of each account.
    pub mean: Option<i32>,
}

/// A period of the ladder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct LadderSums {
    /// Matches with a person in them.
    pub matches: u64,
    /// Those of them an AI player filled in because nobody fitted.
    pub filled: u64,
    /// People in them whose wait is known: it is kept with every match since
    /// Central 0.5.3.
    pub waits: u64,
    /// Half of them waited at most this long.
    pub median_wait_secs: Option<u32>,
    /// Nine of ten waited at most this long.
    pub p90_wait_secs: Option<u32>,
    /// People's side of all formats.
    pub people: Movement,
    /// The AI players'.
    pub ais: Movement,
    /// People that rose.
    pub up: u64,
    /// People that fell.
    pub down: u64,
}

impl LadderSums {
    /// The share of the matches an AI player filled.
    #[must_use]
    pub fn filled_share(&self) -> Option<f64> {
        crate::manage::sums::Share {
            games: self.matches,
            won: self.filled,
        }
        .share()
    }
}

/// `Ask::AiResults`: one AI player's finished ranked games.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiResult {
    /// Its account.
    pub account: Id,
    /// Its name.
    pub display_name: Option<String>,
    /// Its tag.
    pub tag: Option<u32>,
    /// What it is.
    pub kind: AiKind,
    /// What people read beside its name.
    pub label: String,
    /// The period.
    pub now: AiRecord,
    /// The one before it.
    pub before: AiRecord,
}

/// A period of an AI player.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AiRecord {
    /// Against people.
    pub people: Tally,
    /// Against other AI players.
    pub ais: Tally,
    /// The median length of all of them.
    pub median_secs: Option<u32>,
}

/// `Ask::Challenges`: the Daily and Weekly tasks and the Tower.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Challenges {
    /// The Daily and the Weekly.
    pub kinds: Vec<ChallengeKind>,
    /// The tasks tried in the period, the newest first, at most a hundred.
    pub tasks: Vec<Task>,
    /// The Tower's expeditions.
    pub tower: Tower,
}

/// All tries of one kind of task.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ChallengeKind {
    /// `daily` or `weekly`.
    pub kind: String,
    /// The period.
    pub now: Tries,
    /// The one before it.
    pub before: Tries,
}

/// One task.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Task {
    /// Its id.
    pub id: Id,
    /// `daily` or `weekly`.
    pub kind: String,
    /// When it was the task of the day or the week, in Unix seconds.
    pub starts_at: i64,
    /// Its tries in the period.
    #[serde(flatten)]
    pub tries: Tries,
}

/// Tries at a task, in counts. One that still runs is in [`Self::begun`] alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Tries {
    /// Begun.
    pub begun: u64,
    /// Different accounts among them.
    pub players: u64,
    /// Won.
    pub won: u64,
    /// Lost.
    pub lost: u64,
    /// Given up.
    pub given_up: u64,
    /// Without a result.
    pub void: u64,
    /// The median of the turn the won ones were won on.
    pub median_turn: Option<u32>,
}

/// The Tower's expeditions.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Tower {
    /// Those begun in the period.
    pub now: Runs,
    /// Those begun in the one before it.
    pub before: Runs,
    /// The duels of the period on each floor, the lowest first.
    pub floors: Vec<Floor>,
}

/// What became of the expeditions begun in a period, as they stand now.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Runs {
    /// Begun.
    pub begun: u64,
    /// Different accounts among them.
    pub players: u64,
    /// All floors cleared.
    pub conquered: u64,
    /// Every life lost.
    pub exhausted: u64,
    /// Given up.
    pub given_up: u64,
    /// Still under way.
    pub open: u64,
    /// How many have cleared no floor, one, two and so on.
    pub cleared: Vec<u64>,
}

/// The duels on one floor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Floor {
    /// Which, from 1.
    pub floor: u8,
    /// Its duels.
    #[serde(flatten)]
    pub tries: Tries,
}

/// `Ask::ChatHealth`: whether the chat works, in counts. What was written, by
/// whom and to whom is in nothing of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ChatHealth {
    /// Accounts with a chat device.
    pub accounts: u64,
    /// Chat devices.
    pub devices: u64,
    /// Since when messages are counted.
    pub since: Option<i64>,
    /// The period.
    pub now: ChatSums,
    /// The one before it.
    pub before: ChatSums,
    /// Each day of the period with a message, the oldest first.
    pub days: Vec<ChatDay>,
}

/// A period's messages.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ChatSums {
    /// Taken and passed on.
    pub accepted: u64,
    /// Refused, by the reason the sender's program was told, the most frequent
    /// first.
    pub refused: Vec<Refused>,
}

/// Messages refused for one reason.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Refused {
    /// Central's word: `rejected` (not in touch, blocked, or malformed), `busy`
    /// (too many at once), `conflict`, `unavailable` and others.
    pub reason: String,
    /// How many.
    pub count: u64,
}

/// One day's messages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct ChatDay {
    /// The day.
    pub day: i64,
    /// Taken.
    pub accepted: u64,
    /// Refused.
    pub refused: u64,
}

#[cfg(test)]
mod tests;
