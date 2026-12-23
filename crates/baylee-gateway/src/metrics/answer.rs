//! `GET /admin/metrics` as it is written.

use super::Sample;

// The answer is written with every `f32` widened to `f64`, as it always
// was (it used to pass through `serde_json::Value`, which holds an `f32` as
// the `f64` it widens to): the same numbers, digit for digit.

/// `GET /admin/metrics`.
/// @openapi
#[derive(serde::Serialize)]
pub struct MetricsSnapshot {
    /// @description When it was read, RFC 3339 in UTC.
    /// @openapi format: date-time
    pub at: String,
    /// @description Seconds between two samples (5).
    pub interval_secs: u64,
    /// @description How many samples the ring keeps (720, an hour).
    pub keep: usize,
    /// @description The operating system this gateway runs on (`linux`,
    /// `macos`, …).
    pub platform: &'static str,
    /// @description The cores this process may use.
    pub cores: usize,
    /// @description Seconds this process has served.
    pub process_uptime_secs: u64,
    /// @description The host now: what the ring does not keep.
    pub host: HostNow,
    /// @description The latest sample, or `null` before the first.
    pub now: Option<SampleShown>,
    /// @description The ring's samples, oldest first, one column per
    /// field and one value per sample.
    pub history: MetricsHistory,
    /// @description The engine processes of the latest sample, each with
    /// its column over the whole ring.
    pub games: Vec<GameColumns>,
}

/// `GET /admin/metrics`'s host.
/// @openapi
#[derive(serde::Serialize)]
pub struct HostNow {
    /// @description Seconds since the host booted; `null` off Linux.
    pub uptime_secs: Option<u64>,
    /// @description The host's memory in bytes; `null` off Linux.
    pub mem_total: Option<u64>,
    /// @description The disk's size in bytes, as this process could fill
    /// it.
    pub disk_total: Option<u64>,
    /// @description The filesystem whose space is reported (`/`).
    pub disk_path: &'static str,
    /// @description The database's size in bytes; `null` until it was asked.
    pub db_size: Option<u64>,
    /// @description The 1-, 5- and 15-minute load averages; `null` off
    /// Linux.
    /// @openapi
    /// ```yaml
    /// minItems: 3
    /// ```
    /// @openapi
    /// ```yaml
    /// maxItems: 3
    /// ```
    pub load: Option<[f64; 3]>,
}

/// One sample, as `GET /admin/metrics` shows it.
/// @openapi
#[derive(serde::Serialize)]
pub struct SampleShown {
    /// @description When it was taken, in Unix seconds.
    pub at: u64,
    /// @description The share of all cores busy over the interval, 0 to 1;
    /// `null` on the first sample and off Linux.
    pub cpu: Option<f64>,
    /// @description The 1-minute load average; `null` off Linux.
    pub load1: Option<f64>,
    /// @description Bytes of memory in use; `null` off Linux.
    pub mem_used: Option<u64>,
    /// @description Bytes in use on the disk.
    pub disk_used: Option<u64>,
    /// @description Bytes a second received over every interface but
    /// loopback; `null` on the first sample and off Linux.
    pub net_in: Option<f64>,
    /// @description Bytes a second sent, likewise.
    pub net_out: Option<f64>,
    /// @description This process's open sockets; `null` off Linux.
    pub sockets: Option<u32>,
    /// @description Requests a second on the public routes (the console's
    /// own are not counted).
    pub requests: f64,
    /// @description Cores the gateway's own process used over the interval;
    /// `null` on the first sample and off Linux.
    pub gateway_cpu: Option<f64>,
    /// @description The gateway process's resident memory in bytes; `null`
    /// off Linux.
    pub gateway_rss: Option<u64>,
    /// @description How long the database took to answer the shortest
    /// question, in milliseconds; `null` while it does not answer.
    pub db_ms: Option<f64>,
    /// @description Database connections in use.
    pub db_busy: Option<u32>,
    /// @description Game frames passed on a second, in every direction.
    pub frames: f64,
    /// @description Their bytes a second.
    pub frame_bytes: f64,
    /// @description How long a game took to answer a seat that acted, in
    /// milliseconds, the mean over the interval and over every game; `null`
    /// when nobody acted.
    pub answer_ms: Option<f64>,
    /// @description The engine processes measured: those on this machine and
    /// those whose agent measures them.
    pub games: Vec<GameShown>,
    /// @description What passed through each running game.
    pub relay: Vec<RelayShown>,
}

impl From<&Sample> for SampleShown {
    fn from(sample: &Sample) -> Self {
        Self {
            at: sample.at,
            cpu: sample.cpu.map(f64::from),
            load1: sample.load1.map(f64::from),
            mem_used: sample.mem_used,
            disk_used: sample.disk_used,
            net_in: sample.net_in,
            net_out: sample.net_out,
            sockets: sample.sockets,
            requests: sample.requests,
            gateway_cpu: sample.gateway_cpu.map(f64::from),
            gateway_rss: sample.gateway_rss,
            db_ms: sample.db_ms,
            db_busy: sample.db_busy,
            frames: sample.frames,
            frame_bytes: sample.frame_bytes,
            answer_ms: sample.answer_ms,
            relay: Vec::new(),
            games: sample
                .games
                .iter()
                .map(|game| GameShown {
                    game_id: game.game_id.clone(),
                    pid: game.pid,
                    cpu: game.cpu.map(f64::from),
                    rss: game.rss,
                })
                .collect(),
        }
    }
}

/// One engine process in a sample.
/// @openapi
#[derive(serde::Serialize)]
pub struct GameShown {
    /// @description The game it runs.
    pub game_id: String,
    /// @description Its process id.
    pub pid: u32,
    /// @description Cores used over the interval (0.5 is half a core);
    /// `null` on its first sample.
    pub cpu: Option<f64>,
    /// @description Resident memory, in bytes.
    pub rss: u64,
}

/// What passed through one running game over the interval.
/// @openapi
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct RelayShown {
    /// @description The game.
    pub game_id: String,
    /// @description Frames passed on a second, in every direction.
    pub frames: f64,
    /// @description Their bytes a second.
    pub bytes: f64,
    /// @description How long the engine took to answer a seat that acted, in
    /// milliseconds, the mean over the interval; `null` when nobody acted.
    pub answer_ms: Option<f64>,
}

/// `GET /admin/metrics`'s columns: one value per sample, oldest first.
/// @openapi
#[derive(serde::Serialize)]
pub struct MetricsHistory {
    /// @description When each was taken, in Unix seconds.
    pub at: Vec<u64>,
    /// @description The share of all cores busy, 0 to 1.
    pub cpu: Vec<Option<f64>>,
    /// @description The 1-minute load average.
    pub load1: Vec<Option<f64>>,
    /// @description Bytes of memory in use.
    pub mem_used: Vec<Option<u64>>,
    /// @description Bytes in use on the disk.
    pub disk_used: Vec<Option<u64>>,
    /// @description Bytes a second received.
    pub net_in: Vec<Option<f64>>,
    /// @description Bytes a second sent.
    pub net_out: Vec<Option<f64>>,
    /// @description This process's open sockets.
    pub sockets: Vec<Option<u32>>,
    /// @description Requests a second on the public routes.
    pub requests: Vec<f64>,
    /// @description Cores the gateway's own process used.
    pub gateway_cpu: Vec<Option<f64>>,
    /// @description Its resident memory in bytes.
    pub gateway_rss: Vec<Option<u64>>,
    /// @description The database's answer time in milliseconds.
    pub db_ms: Vec<Option<f64>>,
    /// @description Database connections in use.
    pub db_busy: Vec<Option<u32>>,
    /// @description Game frames passed on a second.
    pub frames: Vec<f64>,
    /// @description Their bytes a second.
    pub frame_bytes: Vec<f64>,
    /// @description The games' mean answer time in milliseconds.
    pub answer_ms: Vec<Option<f64>>,
}

/// One engine process of the latest sample, over the whole ring.
/// @openapi
#[derive(serde::Serialize)]
pub struct GameColumns {
    /// @description The game it runs.
    pub game_id: String,
    /// @description Its process id.
    pub pid: u32,
    /// @description Cores used, per sample; `null` where a sample did not
    /// have it.
    pub cpu: Vec<Option<f64>>,
    /// @description Resident memory in bytes, per sample; `null` where a
    /// sample did not have it.
    pub rss: Vec<Option<u64>>,
}
