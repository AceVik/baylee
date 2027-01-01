//! A gateway's machine right now: `GET /manage/machine`. What the machine does
//! not say is none or empty, and a gateway from before the question answers
//! `404`.

use serde::Deserialize;

/// `GET /manage/machine`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Machine {
    /// The gateway's clock when it answered.
    pub at: String,
    /// The operating system.
    pub platform: String,
    /// How long the machine has run.
    pub uptime_secs: Option<u64>,
    /// Whether it waits for a restart; none where that cannot be told.
    pub restart_due: Option<bool>,
    /// How busy each core is, from 0 to 1.
    pub cores: Vec<f64>,
    /// The load over 1, 5 and 15 minutes.
    pub load: Option<[f64; 3]>,
    /// Its memory.
    pub memory: Option<Memory>,
    /// What the container the gateway runs in may use.
    pub container: Option<Container>,
    /// Its sensors.
    pub temperatures: Vec<Temperature>,
    /// When they were read, and whether a restart is due.
    pub sensors_at: Option<String>,
    /// The disks the gateway keeps files on.
    pub disks: Vec<Disk>,
    /// When they were read.
    pub disks_at: Option<String>,
    /// What lies in each place it keeps them in.
    pub places: Vec<Place>,
    /// When that was counted.
    pub counted_at: Option<String>,
    /// Whether the gateway knows an `https` address of its own.
    pub address: bool,
    /// What a client meets there.
    pub certificate: Option<Certificate>,
    /// The engines that run a game.
    pub engines: Vec<Engine>,
}

impl Machine {
    /// The warmest sensor, and whether it is as warm as it may get.
    #[must_use]
    pub fn warmest(&self) -> Option<(&Temperature, bool)> {
        let warmest = self
            .temperatures
            .iter()
            .max_by(|a, b| a.celsius.total_cmp(&b.celsius))?;
        let hot = |of: &Temperature| of.most.is_some_and(|most| of.celsius >= most);
        Some((warmest, self.temperatures.iter().any(hot)))
    }
}

/// Memory, in bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Memory {
    /// How much there is.
    pub total: u64,
    /// Of it used by programs.
    pub used: u64,
    /// Files held in it.
    pub cached: u64,
    /// The swap space.
    pub swap_total: u64,
    /// Of it in use.
    pub swap_used: u64,
}

/// A container's limits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Container {
    /// The most memory it may use; none for no limit.
    pub mem_most: Option<u64>,
    /// What it uses.
    pub mem_used: u64,
    /// How many cores it may use; none for no limit.
    pub cores: Option<f64>,
}

/// A sensor.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Temperature {
    /// Which, as the machine names it.
    pub what: String,
    /// What it measures.
    pub celsius: f64,
    /// From where on it is too warm.
    pub most: Option<f64>,
}

/// A disk.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Disk {
    /// Its size, in bytes.
    pub total: u64,
    /// Of it in use.
    pub used: u64,
    /// The places on it.
    pub places: Vec<PlaceName>,
}

/// A place a gateway keeps files in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaceName {
    /// The system's disk.
    System,
    /// What the supervisor keeps.
    State,
    /// The programs it fetched.
    Packages,
    /// Pictures players uploaded.
    Pictures,
    /// The mirror of card images.
    Art,
    /// One this client has no word for.
    #[default]
    #[serde(other)]
    Other,
}

/// What lies in a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Place {
    /// Which.
    pub place: PlaceName,
    /// How much, in bytes.
    pub bytes: u64,
    /// In how many files.
    pub files: u64,
    /// Whether all of them were counted.
    pub whole: bool,
}

/// What a client makes of a certificate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// It accepts it.
    Good,
    /// It has ended.
    Over,
    /// It is for another name.
    Name,
    /// Nobody answered with one.
    Unreachable,
    /// It is refused.
    #[default]
    #[serde(other)]
    Refused,
}

/// A certificate.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Certificate {
    /// What a client makes of it.
    pub verdict: Verdict,
    /// When it ends.
    pub until: Option<String>,
    /// When it was looked at.
    pub at: Option<String>,
}

/// An engine and its game.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Engine {
    /// The game it runs.
    pub game_id: String,
    /// Its build.
    pub build: Option<String>,
    /// Whether that is the gateway's own.
    pub current: bool,
    /// Whether it runs on the gateway's machine.
    pub here: bool,
    /// The cores it uses.
    pub cpu: Option<f64>,
    /// Its memory, in bytes.
    pub memory: Option<u64>,
    /// Since when its game is played.
    pub since: Option<String>,
}

/// Process samples, disk categories and daily means.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Resources {
    /// Gateway, then engines.
    pub current: Vec<ProcessSample>,
    /// One process over the last hour.
    pub history: Vec<ProcessSample>,
    /// Space by kind.
    pub disk: Vec<DiskUse>,
    /// Daily means of gateway and combined engine usage.
    pub daily: Vec<DailyUse>,
}

/// Counters where the host supplies them. Sizes are bytes.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ProcessSample {
    /// Unix seconds.
    pub at: u64,
    /// Absent for the gateway.
    pub game: Option<String>,
    /// Cores used.
    pub cpu: Option<f32>,
    /// Resident memory.
    pub rss: Option<u64>,
    /// Anonymous pages.
    pub anonymous: Option<u64>,
    /// File-backed pages.
    pub files: Option<u64>,
    /// Shared pages.
    pub shared: Option<u64>,
    /// Descriptor count.
    pub open_files: Option<u32>,
    /// Storage reads since process start.
    pub read_bytes: Option<u64>,
    /// Storage writes since process start.
    pub written_bytes: Option<u64>,
    /// Game bytes relayed per second.
    pub relay_per_sec: Option<f64>,
    /// Host network bytes received per second.
    pub received_per_sec: Option<f64>,
    /// Host network bytes sent per second.
    pub sent_per_sec: Option<f64>,
}

/// Files in one category.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct DiskUse {
    /// Category without a path.
    pub kind: String,
    /// Known size.
    pub bytes: u64,
    /// Whether counting finished.
    pub whole: bool,
}

/// One series on one day.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct DailyUse {
    /// Midnight UTC in Unix seconds.
    pub at: i64,
    /// Metric.
    pub what: String,
    /// Mean of quarter-hour measurements.
    pub mean: f64,
}
