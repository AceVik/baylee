//! A gateway's database and its backup: `GET /manage/database`. A gateway from
//! before the question answers `404`.

use serde::Deserialize;

/// `GET /manage/database`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Database {
    /// The gateway's clock when it answered.
    pub at: String,
    /// When the database told its size, its tables and its connections; none from
    /// a gateway that asks it each time.
    pub told_at: Option<String>,
    /// `PostgreSQL`'s version.
    pub version: String,
    /// The database's size, in bytes.
    pub size: u64,
    /// Connections to it.
    pub connections: u64,
    /// The most the server takes.
    pub connections_most: u64,
    /// Statements being carried out.
    pub active: u64,
    /// Connections that hold a transaction open and do nothing.
    pub idle_in_transaction: u64,
    /// How long the oldest statement has run.
    pub oldest_secs: Option<u64>,
    /// The gateway's own connections.
    pub pool: Pool,
    /// The largest tables.
    pub tables: Vec<Stored>,
    /// How many there are.
    pub tables_in_all: u64,
    /// Since when their rows are counted.
    pub counted_since: Option<String>,
    /// What the gateway asked, those that took longest altogether first.
    pub statements: Vec<Statement>,
    /// Since when that is timed.
    pub statements_since: String,
    /// The last backup, where the operator lets the gateway know.
    pub backup: Option<Backup>,
}

/// A gateway's connections to its database.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Pool {
    /// How long a free one was waited for last.
    pub wait_ms: Option<f64>,
    /// How long the shortest question took last; none while nobody answers.
    pub answer_ms: Option<f64>,
    /// How many are open.
    pub open: Option<u32>,
    /// Of them in use.
    pub busy: Option<u32>,
}

/// A table of the database.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Stored {
    /// Its name.
    pub table: String,
    /// What it takes, in bytes.
    pub bytes: u64,
    /// Its rows, about.
    pub rows: u64,
    /// Rows that are gone and still take room.
    pub dead: u64,
    /// When it was last cleared of them.
    pub cleared_at: Option<String>,
    /// When it was last looked at for the planner.
    pub analysed_at: Option<String>,
}

/// What a statement does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Does {
    /// It adds rows.
    Add,
    /// It changes some.
    Change,
    /// It takes some away.
    Delete,
    /// It reads.
    #[default]
    #[serde(other)]
    Read,
}

/// A kind of statement, and how long it took.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Statement {
    /// What it does.
    pub does: Does,
    /// To which tables.
    pub tables: Vec<String>,
    /// How often.
    pub times: u64,
    /// How often it was refused.
    pub failed: u64,
    /// Half of them took no longer.
    pub median_ms: f64,
    /// 95 of 100 took no longer.
    pub p95_ms: f64,
    /// The longest.
    pub slowest_ms: f64,
    /// All of them together.
    pub total_ms: f64,
}

/// A backup.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Backup {
    /// When the last one was finished, good or not.
    pub at: String,
    /// Whether it came to a good end; one from a gateway that says only when it
    /// was finished did.
    pub ok: bool,
    /// When the last good one was finished.
    pub good_at: Option<String>,
    /// Its size.
    pub bytes: Option<u64>,
    /// How long it took.
    pub secs: Option<u64>,
    /// When one was last restored and found whole.
    pub tested_at: Option<String>,
}

impl Default for Backup {
    fn default() -> Self {
        Self {
            at: String::new(),
            ok: true,
            good_at: None,
            bytes: None,
            secs: None,
            tested_at: None,
        }
    }
}

impl Backup {
    /// A day, and two hours for making it: one older than this was missed.
    pub const LATE: u64 = 26 * 3600;

    /// When the last good one was finished, RFC 3339.
    #[must_use]
    pub fn good(&self) -> Option<&str> {
        match &self.good_at {
            Some(at) => Some(at),
            None => self.ok.then_some(&self.at),
        }
    }
}

/// The database as of one reading.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Detail {
    /// When read.
    pub at: String,
    /// Current size.
    pub bytes: u64,
    /// Up to 512 tables.
    pub tables: Vec<TableUse>,
    /// Size history, migrations, connections, statements and locks.
    pub readings: Vec<Reading>,
    /// Last run and drill.
    pub backup: Option<Run>,
    /// Age at the time of the reading.
    pub backup_age_secs: Option<u64>,
}

/// A backup and its restore drill.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Run {
    /// The backup stamp.
    #[serde(flatten)]
    pub stamp: Backup,
    /// Result, including failure where reported.
    pub drill_ok: Option<bool>,
}

/// Scans since the statistics reset.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct TableUse {
    /// Table name.
    pub table: String,
    /// Total space.
    pub bytes: u64,
    /// Estimated live rows.
    pub rows: u64,
    /// Dead rows.
    pub dead: u64,
    /// Space used by indexes.
    pub index_bytes: u64,
    /// Index scans.
    pub indexed: u64,
    /// Sequential scans.
    pub sequential: u64,
}

/// One item from the database.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Reading {
    /// Migration, growth, connection, statement or lock.
    pub series: String,
    /// Name, day, state or kind.
    pub label: String,
    /// Unix seconds, bytes or count.
    pub amount: i64,
    /// Age of the oldest statement or lock wait.
    pub oldest_secs: Option<i64>,
}
