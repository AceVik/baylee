//! The ladder's seasons and the tasks' calendar, as Central tells them to one of its
//! administrators (Central's `docs/administration.md` §"The seasons and the tasks"). Read,
//! never changed from here.

use super::Id;
use serde::Deserialize;

/// All of it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Calendar {
    /// The ladder's seasons, the newest first.
    pub ladder: Vec<LadderSeason>,
    /// How far the Daily and the Weekly are ready.
    pub stock: Vec<Stock>,
    /// Tasks and the Tower's weeks about today, the latest first.
    pub entries: Vec<Entry>,
}

/// A season of the ladder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct LadderSeason {
    /// Its id.
    pub id: Id,
    /// Its begin.
    pub starts_at: i64,
    /// Its end, where one is set.
    pub ends_at: Option<i64>,
    /// Accounts that played in it.
    pub players: u64,
    /// Matches with a result.
    pub matches: u64,
}

/// How far one kind of task is ready.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Stock {
    /// `daily` or `weekly`.
    pub kind: String,
    /// Until when there is one without a gap; none when there is none now.
    pub until: Option<i64>,
    /// Whole days from now until then.
    pub days: u32,
    /// Tasks published for later, those behind a gap too.
    pub ahead: u32,
}

/// One day's or week's task, or a week of the Tower.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Entry {
    /// Its id.
    pub id: Id,
    /// `daily`, `weekly` or `tower`.
    pub kind: String,
    /// Its begin.
    pub starts_at: i64,
    /// Its end.
    pub ends_at: i64,
    /// How it stands.
    pub standing: Standing,
}

/// How an [`Entry`] stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// It is played on its day.
    Published,
    /// It was taken back.
    Withdrawn,
    /// Not published yet; also a word of a newer Central's.
    #[default]
    #[serde(other)]
    Prepared,
}
