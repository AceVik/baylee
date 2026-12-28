//! The machine and what runs on it: `GET /manage/server`.

use serde::Deserialize;

/// `GET /manage/server`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Server {
    /// The gateway's clock when it answered.
    pub at: String,
    /// Since when it runs. Nothing older is measured.
    pub started_at: String,
    /// The hours asked for.
    pub hours: u8,
    /// Seconds between two points of [`Self::history`].
    pub step_secs: u32,
    /// The measurements.
    pub history: ServerHistory,
    /// The disk the gateway's data lies on.
    pub disk: Option<Disk>,
    /// The database's size.
    pub db_size: Option<u64>,
    /// The engines that run, by their build.
    pub engines: Vec<EngineBuild>,
    /// Requests the gateway answered with an error of its own (`5xx`).
    pub errors: Errors,
    /// The last backup.
    pub backup: Option<Backup>,
    /// The card table; none from a gateway older than this figure.
    pub card_table: Option<CardTable>,
}

/// The table a gateway checks decks against.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct CardTable {
    /// Cards it has verdicts on; none is an empty table.
    pub cards: u64,
    /// Seconds since it was last read from the source.
    pub age_secs: Option<u64>,
    /// Whether the gateway keeps it by itself.
    pub kept: bool,
    /// Seconds until the next attempt after one that failed.
    pub retry_secs: Option<u64>,
}

/// Measurements, a column for each: every column has one value a point, none
/// where nothing was measured. A point is the mean of its step unless its name
/// says otherwise.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ServerHistory {
    /// When each step began, Unix seconds.
    pub at: Vec<u64>,
    /// The share of all cores that was busy.
    pub cpu: Vec<Option<f64>>,
    /// Memory in use.
    pub mem_used: Vec<Option<f64>>,
    /// Disk in use.
    pub disk_used: Vec<Option<f64>>,
    /// Open sockets.
    pub sockets: Vec<Option<f64>>,
    /// Running games.
    pub games: Vec<Option<f64>>,
    /// Requests a second.
    pub requests: Vec<Option<f64>>,
    /// Errors a minute.
    pub errors: Vec<Option<f64>>,
    /// The database's answer time.
    pub db_ms: Vec<Option<f64>>,
    /// The longest of them in the step.
    pub db_ms_max: Vec<Option<f64>>,
}

/// A disk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Disk {
    /// Its size.
    pub total: u64,
    /// Of it in use.
    pub used: u64,
}

/// Engines of one build.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct EngineBuild {
    /// The build, as it names itself; none for one that does not.
    pub build: Option<String>,
    /// How many of them run, each with one game.
    pub engines: u32,
    /// Whether it is the gateway's own build.
    pub current: bool,
}

/// Errors, in counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Errors {
    /// In the last five minutes.
    pub last_5m: u64,
    /// In the last hour.
    pub last_hour: u64,
    /// In the last 24 hours, or since the gateway started.
    pub last_24h: u64,
}

/// A backup.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Backup {
    /// When it was finished.
    pub at: String,
}
