//! The machine and what runs on it: `GET /manage/server`.

use serde::Deserialize;

pub use super::database::Backup;

/// `GET /manage/server`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Server {
    /// The gateway's clock when it answered.
    pub at: String,
    /// Since when it runs. Nothing older is measured.
    pub started_at: String,
    /// The hours asked for.
    pub hours: u16,
    /// Seconds between two points of [`Self::history`].
    pub step_secs: u32,
    /// The measurements.
    pub history: ServerHistory,
    /// The same hours of days before.
    pub before: Vec<Before>,
    /// The first measurement that is kept; none from a gateway that forgets
    /// them when it stops, and only asked for more than a day where there is
    /// one.
    pub kept_since: Option<String>,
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
    /// The calls it passes on between friends; none from a gateway that does
    /// not.
    pub calls: Option<PassedOn>,
    /// The card table; none from a gateway older than this figure.
    pub card_table: Option<CardTable>,
    /// The parts of the gateway; none from one older than this list.
    pub parts: Vec<Part>,
    /// How its updates stand; none where its operator installs the programs.
    pub updates: Option<Updates>,
    /// What can be ordered of whoever starts its programs; none from a gateway
    /// older than these orders.
    pub hands: Option<Hands>,
}

/// The calls a gateway passes on between friends who do not reach each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PassedOn {
    /// Those now.
    pub now: u64,
    /// The most there may be at once.
    pub most: u64,
    /// The bytes passed on since the gateway started.
    pub bytes: u64,
}

/// What can be ordered of whoever starts a gateway's programs, and what a
/// restart would come upon.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each says one thing of the server and none rules another out"
)]
pub struct Hands {
    /// The parts that can be started anew: `agent` and `gateway`, or nothing.
    pub restarts: Vec<String>,
    /// Whether a restart waits for the games it would end. Where it does not it
    /// is refused while there are any.
    pub waits: bool,
    /// Whether updates can be looked for, installed, held back and taken back.
    pub updates: bool,
    /// Whether a backup can be started.
    pub backup: bool,
    /// Whether the server has a service that makes backups; none where nobody
    /// says.
    pub backup_unit: Option<bool>,
    /// Whether somebody is to say it and has not yet.
    pub backup_awaited: bool,
    /// Since when a backup is being made.
    pub backup_since: Option<String>,
    /// The games running now.
    pub running: usize,
    /// Of them, those a restart waits for.
    pub waited_for: usize,
    /// The last of these orders, where it was refused.
    pub refused: Option<HandsRefused>,
}

/// An order whoever starts a gateway's programs did not carry out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct HandsRefused {
    /// When.
    pub at: String,
    /// The order's word.
    pub order: String,
    /// Why not: a word of the gateway's.
    pub why: String,
}

/// One part of a gateway.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Part {
    /// Which: a word of the gateway's.
    pub part: String,
    /// What it is doing: a word of the gateway's.
    pub state: String,
    /// Where it comes from, in the gateway's own words.
    pub source: String,
    /// What to do about it, in the gateway's own words.
    pub say: Option<String>,
    /// The settings that would do it, a line each; none where it depends, and
    /// from a gateway older than this.
    #[serde(default)]
    pub set: Option<String>,
}

/// What happens to a newer version of a gateway.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateMode {
    /// It is installed by itself.
    #[default]
    Install,
    /// It is only named.
    Tell,
    /// Nobody looks.
    Off,
}

impl UpdateMode {
    /// All of them, in the order they are offered.
    pub const ALL: [Self; 3] = [Self::Install, Self::Tell, Self::Off];

    /// Its word at the gateway.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::Tell => "tell",
            Self::Off => "off",
        }
    }
}

/// How far a newer version is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateStage {
    /// It is fetched and waits for running games.
    Ready,
    /// It waits for an administrator's yes.
    Asks,
    /// It is only known, or on its way.
    #[default]
    #[serde(other)]
    Idle,
}

/// Why a newer version is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateTrouble {
    /// The operator has to fetch the gateway's program anew.
    Program,
    /// What is published is not Baylee's, or is damaged.
    Unsigned,
    /// Only [`Updates::result`] can say it.
    #[serde(other)]
    Other,
}

/// How a gateway's updates stand.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Updates {
    /// What happens to a newer version.
    pub mode: UpdateMode,
    /// The server's environment decides that.
    pub locked: bool,
    /// Whether it can be installed by itself at all.
    pub package: bool,
    /// The version running.
    pub installed: String,
    /// A newer one.
    pub available: Option<String>,
    /// How far that one is.
    pub stage: UpdateStage,
    /// When somebody last looked, RFC 3339.
    pub looked_at: Option<String>,
    /// What came of it, in the gateway's own words.
    pub result: Option<String>,
    /// Why [`Self::available`] is not taken, where that has a name.
    pub trouble: Option<UpdateTrouble>,
    /// While it is [`UpdateStage::Ready`]: when it is installed whatever is
    /// played then, RFC 3339.
    pub installs_at: Option<String>,
    /// The version before, where one can go back to it.
    pub back: Option<String>,
    /// The version an administrator holds back.
    pub held: Option<Held>,
    /// What was ordered and waits for running games.
    pub waiting: Option<Waiting>,
}

/// A version that is not installed because an administrator said so, until they
/// install it or a newer one is out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Held {
    /// Which.
    pub version: String,
    /// Since when, RFC 3339.
    pub since: Option<String>,
}

/// An order that starts programs anew and waits for running games.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Waiting {
    /// The order's word: `go_back` or `restart_part`.
    pub order: String,
    /// The version gone back to, or the part.
    pub what: String,
    /// When it is done whatever is played then, RFC 3339; none for a restart,
    /// which ends no game.
    pub until: Option<String>,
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
    /// People who are here; from here on empty from an older gateway.
    pub people: Vec<Option<f64>>,
    /// How long the games' answers take, 95 of 100.
    pub answer_ms: Vec<Option<f64>>,
    /// Bytes that came in a second.
    pub net_in: Vec<Option<f64>>,
    /// Bytes that went out a second.
    pub net_out: Vec<Option<f64>>,
}

/// The measurements of another time, each under the moment it is compared with.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Before {
    /// How many days earlier.
    pub days: u8,
    /// The measurements.
    pub history: ServerHistory,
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
