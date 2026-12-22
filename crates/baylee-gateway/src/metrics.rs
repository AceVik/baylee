//! Server metrics for the admin console (`GET /admin/metrics`;
//! `docs/protocol.md` §"The admin console"): the host's load, CPU, memory,
//! disk and network, this process's open sockets and request rate, and the
//! CPU and memory of each engine process on this machine, sampled every
//! [`INTERVAL`] into a ring of the last hour ([`KEEP`] samples). Memory
//! only: nothing is written anywhere, and nothing here names a person — a
//! game's id and its process id are the most a sample says.
//!
//! The host is read off `/proc`, so those fields exist on Linux; elsewhere
//! (a developer's macOS) they are `null` and the rest — the disk through
//! `statvfs`, this process's uptime and request rate — is answered the
//! same. The reading happens on a blocking thread, never under the lobby
//! lock, which is held only to copy out which games have a local engine.
//!
//! Counters (CPU jiffies, network bytes, a process's ticks, requests) are
//! kept from the previous tick and only their rates enter the ring; a
//! counter that went backwards (a reused pid, a reset interface) reads as
//! zero rather than as a negative rate.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

mod answer;
mod host;

pub use answer::{GameColumns, HostNow, MetricsHistory, MetricsSnapshot, SampleShown};
use host::{DISK_PATH, Reading, clock_ticks, read};

/// How often a sample is taken.
pub const INTERVAL: Duration = Duration::from_secs(5);

/// How many samples are kept: an hour at [`INTERVAL`].
pub const KEEP: usize = 720;

/// One engine process in a sample.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct GameSample {
    pub game_id: String,
    pub pid: u32,
    /// Cores used over the interval (0.5 is half a core); `None` on the
    /// first sample of a process, when there is no previous reading.
    pub cpu: Option<f32>,
    /// Resident memory, in bytes.
    pub rss: u64,
}

/// One point of the ring.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Sample {
    /// Unix seconds.
    pub at: u64,
    /// Share of all cores busy over the interval, 0 to 1.
    pub cpu: Option<f32>,
    /// The 1-minute load average.
    pub load1: Option<f32>,
    /// Bytes in use (total less available).
    pub mem_used: Option<u64>,
    /// Bytes in use on the disk.
    pub disk_used: Option<u64>,
    /// Bytes per second received.
    pub net_in: Option<f64>,
    /// Bytes per second sent.
    pub net_out: Option<f64>,
    pub sockets: Option<u32>,
    /// Requests per second on the public routes.
    pub requests: f64,
    pub games: Vec<GameSample>,
}

/// What does not change while the process runs.
#[derive(Clone, Debug, serde::Serialize)]
pub struct Facts {
    pub platform: &'static str,
    pub cores: usize,
    /// Clock ticks per second, the unit of a process's CPU time.
    pub clock_ticks: u64,
}

/// The previous tick's raw values.
struct Last {
    mono: Instant,
    reading: Reading,
    requests: u64,
}

struct Inner {
    last: Option<Last>,
    ring: VecDeque<Sample>,
    /// The latest reading's gauges that the ring does not keep.
    mem_total: Option<u64>,
    disk_total: Option<u64>,
    host_uptime: Option<u64>,
    load: Option<[f32; 3]>,
}

/// The sampler's state: the ring and the request counter.
pub struct Metrics {
    /// Every request the public router served; bumped by [`count`].
    requests: AtomicU64,
    facts: Facts,
    inner: Mutex<Inner>,
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new(Facts {
            platform: std::env::consts::OS,
            cores: std::thread::available_parallelism().map_or(1, usize::from),
            clock_ticks: clock_ticks(),
        })
    }
}

impl Metrics {
    fn new(facts: Facts) -> Self {
        Self {
            requests: AtomicU64::new(0),
            facts,
            inner: Mutex::new(Inner {
                last: None,
                ring: VecDeque::with_capacity(KEEP),
                mem_total: None,
                disk_total: None,
                host_uptime: None,
                load: None,
            }),
        }
    }

    /// One more request served.
    pub fn served(&self) {
        self.requests.fetch_add(1, Ordering::Relaxed);
    }

    /// Takes `reading` as the sample at `at` (unix seconds), `mono` after
    /// the previous one.
    pub fn tick(&self, reading: Reading, at: u64, mono: Instant) {
        let requests = self.requests.load(Ordering::Relaxed);
        let mut inner = self.inner.lock();
        let sample = derive(
            inner.last.as_ref(),
            &reading,
            at,
            mono,
            requests,
            self.facts.clock_ticks,
        );
        inner.mem_total = reading.mem.map(|(total, _)| total);
        inner.disk_total = reading.disk.map(|(total, _)| total);
        inner.host_uptime = reading.host_uptime;
        inner.load = reading.load;
        if inner.ring.len() == KEEP {
            inner.ring.pop_front();
        }
        inner.ring.push_back(sample);
        inner.last = Some(Last {
            mono,
            reading,
            requests,
        });
    }

    /// The answer of `GET /admin/metrics`.
    pub fn snapshot(&self, at: &str, process_uptime_secs: u64) -> MetricsSnapshot {
        let inner = self.inner.lock();
        let ring = &inner.ring;
        let now = ring.back();
        let games: Vec<GameColumns> = now.map_or_default(|latest| {
            latest
                .games
                .iter()
                .map(|game| {
                    fn same<'a>(s: &'a Sample, game: &GameSample) -> Option<&'a GameSample> {
                        s.games
                            .iter()
                            .find(|g| g.game_id == game.game_id && g.pid == game.pid)
                    }
                    let cpu: Vec<Option<f64>> = ring
                        .iter()
                        .map(|s| same(s, game).and_then(|g| g.cpu).map(f64::from))
                        .collect();
                    let rss: Vec<Option<u64>> =
                        ring.iter().map(|s| same(s, game).map(|g| g.rss)).collect();
                    GameColumns {
                        game_id: game.game_id.clone(),
                        pid: game.pid,
                        cpu,
                        rss,
                    }
                })
                .collect()
        });
        MetricsSnapshot {
            at: at.to_owned(),
            interval_secs: INTERVAL.as_secs(),
            keep: KEEP,
            platform: self.facts.platform,
            cores: self.facts.cores,
            process_uptime_secs,
            host: HostNow {
                uptime_secs: inner.host_uptime,
                mem_total: inner.mem_total,
                disk_total: inner.disk_total,
                disk_path: DISK_PATH,
                load: inner.load.map(|load| load.map(f64::from)),
            },
            now: now.map(SampleShown::from),
            history: MetricsHistory {
                at: ring.iter().map(|s| s.at).collect(),
                cpu: ring.iter().map(|s| s.cpu.map(f64::from)).collect(),
                load1: ring.iter().map(|s| s.load1.map(f64::from)).collect(),
                mem_used: ring.iter().map(|s| s.mem_used).collect(),
                disk_used: ring.iter().map(|s| s.disk_used).collect(),
                net_in: ring.iter().map(|s| s.net_in).collect(),
                net_out: ring.iter().map(|s| s.net_out).collect(),
                sockets: ring.iter().map(|s| s.sockets).collect(),
                requests: ring.iter().map(|s| s.requests).collect(),
            },
            games,
        }
    }
}

/// A counter as a float: a 53-bit mantissa holds any rate a server sees.
#[allow(clippy::cast_precision_loss)]
fn float(n: u64) -> f64 {
    n as f64
}

/// A rate from two counter readings, zero when the counter went backwards.
fn rate(before: u64, after: u64, secs: f64) -> f64 {
    if secs <= 0.0 {
        return 0.0;
    }
    float(after.saturating_sub(before)) / secs
}

/// The sample `reading` makes, given the previous tick.
fn derive(
    last: Option<&Last>,
    reading: &Reading,
    at: u64,
    mono: Instant,
    requests: u64,
    clock_ticks: u64,
) -> Sample {
    let secs = last.map_or(0.0, |l| {
        mono.saturating_duration_since(l.mono).as_secs_f64()
    });
    let prev = last.map(|l| &l.reading);
    let cpu = match (prev.and_then(|p| p.cpu), reading.cpu) {
        (Some((busy0, total0)), Some((busy1, total1))) if total1 > total0 => {
            Some((float(busy1.saturating_sub(busy0)) / float(total1 - total0)) as f32)
        }
        _ => None,
    };
    let net = match (prev.and_then(|p| p.net), reading.net) {
        (Some((rx0, tx0)), Some((rx1, tx1))) if secs > 0.0 => {
            Some((rate(rx0, rx1, secs), rate(tx0, tx1, secs)))
        }
        _ => None,
    };
    let games = reading
        .procs
        .iter()
        .map(|proc_| {
            let before = prev.and_then(|p| {
                p.procs
                    .iter()
                    .find(|q| q.pid == proc_.pid && q.game_id == proc_.game_id)
            });
            let cpu = before
                .filter(|_| secs > 0.0 && clock_ticks > 0)
                .map(|b| (rate(b.ticks, proc_.ticks, secs) / float(clock_ticks)) as f32);
            GameSample {
                game_id: proc_.game_id.clone(),
                pid: proc_.pid,
                cpu,
                rss: proc_.rss,
            }
        })
        .collect();
    Sample {
        at,
        cpu,
        load1: reading.load.map(|l| l[0]),
        mem_used: reading
            .mem
            .map(|(total, available)| total.saturating_sub(available)),
        disk_used: reading.disk.map(|(total, free)| total.saturating_sub(free)),
        net_in: net.map(|(rx, _)| rx),
        net_out: net.map(|(_, tx)| tx),
        sockets: reading.sockets,
        requests: last.map_or(0.0, |l| rate(l.requests, requests, secs)),
        games,
    }
}

/// Counts every request the public router serves; the admin console's own
/// listener is not behind it.
pub async fn count(
    axum::extract::State(state): axum::extract::State<crate::Shared>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    state.metrics.served();
    next.run(request).await
}

/// Samples every [`INTERVAL`] for as long as the process runs.
pub fn spawn(state: crate::Shared) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            interval.tick().await;
            let games = local_engines(&state);
            let reading = tokio::task::spawn_blocking(move || read(&games))
                .await
                .unwrap_or_default();
            state
                .metrics
                .tick(reading, crate::auth::now_secs(), Instant::now());
        }
    });
}

/// The running games whose engine is a process on this machine.
fn local_engines(state: &crate::AppState) -> Vec<(String, u32)> {
    let lobby = state.lobby.lock();
    lobby
        .running()
        .filter(|game| game.engine_local)
        .filter_map(|game| game.engine_pid.map(|pid| (game.id.clone(), pid)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::host::ProcReading;
    use super::*;

    fn reading(busy: u64, total: u64, rx: u64, tx: u64, ticks: u64) -> Reading {
        Reading {
            cpu: Some((busy, total)),
            load: Some([1.5, 1.0, 0.5]),
            mem: Some((1000, 400)),
            disk: Some((5000, 1000)),
            net: Some((rx, tx)),
            sockets: Some(7),
            host_uptime: Some(99),
            procs: vec![ProcReading {
                game_id: "g1".into(),
                pid: 10,
                ticks,
                rss: 4096,
            }],
        }
    }

    /// Rates come from the difference between two ticks; the first tick
    /// has none, and a counter that went backwards is a zero rate.
    #[test]
    fn rates_are_differences_and_the_first_tick_has_none() {
        let m = Metrics::new(Facts {
            platform: "test",
            cores: 2,
            clock_ticks: 100,
        });
        let t0 = Instant::now();
        m.tick(reading(100, 1000, 1000, 2000, 500), 1_700_000_000, t0);
        {
            let inner = m.inner.lock();
            let first = inner.ring.back().unwrap();
            assert_eq!(first.cpu, None);
            assert_eq!(first.net_in, None);
            assert_eq!(first.requests, 0.0);
            assert_eq!(first.games[0].cpu, None);
            assert_eq!(first.games[0].rss, 4096);
            assert_eq!(first.mem_used, Some(600));
            assert_eq!(first.disk_used, Some(4000));
            assert_eq!(first.load1, Some(1.5));
        }
        for _ in 0..30 {
            m.served();
        }
        // Ten seconds later: 450 of 900 jiffies busy, 5000 bytes in,
        // 1000 out, 250 ticks of one process, 30 requests.
        let t1 = t0 + Duration::from_secs(10);
        m.tick(reading(550, 1900, 6000, 3000, 750), 1_700_000_010, t1);
        let snap = serde_json::to_value(m.snapshot("now", 10)).unwrap();
        let now = &snap["now"];
        assert!((now["cpu"].as_f64().unwrap() - 0.5).abs() < 1e-6, "{now}");
        assert!((now["net_in"].as_f64().unwrap() - 500.0).abs() < 1e-9);
        assert!((now["net_out"].as_f64().unwrap() - 100.0).abs() < 1e-9);
        assert!((now["requests"].as_f64().unwrap() - 3.0).abs() < 1e-9);
        assert!((now["games"][0]["cpu"].as_f64().unwrap() - 0.25).abs() < 1e-6);
        assert_eq!(snap["games"][0]["game_id"], "g1");
        assert_eq!(snap["games"][0]["cpu"][0], serde_json::Value::Null);
        assert_eq!(snap["games"][0]["rss"][1], 4096);
        assert_eq!(snap["history"]["at"].as_array().unwrap().len(), 2);
        assert_eq!(snap["host"]["mem_total"], 1000);
        assert_eq!(snap["host"]["disk_total"], 5000);
        assert_eq!(snap["cores"], 2);
        assert_eq!(snap["interval_secs"], 5);
        // Counters that went backwards (a reused pid, a reset interface).
        let t2 = t1 + Duration::from_secs(10);
        m.tick(reading(100, 2900, 10, 10, 1), 1_700_000_020, t2);
        let snap = serde_json::to_value(m.snapshot("now", 20)).unwrap();
        assert_eq!(snap["now"]["net_in"], 0.0);
        assert_eq!(snap["now"]["games"][0]["cpu"], 0.0);
        assert_eq!(snap["now"]["cpu"], 0.0);
    }

    /// The ring keeps the last hour and no more.
    #[test]
    fn the_ring_holds_an_hour() {
        let m = Metrics::new(Facts {
            platform: "test",
            cores: 1,
            clock_ticks: 100,
        });
        let t0 = Instant::now();
        for i in 0..(KEEP as u64 + 5) {
            m.tick(
                Reading::default(),
                i,
                t0 + Duration::from_secs(i * INTERVAL.as_secs()),
            );
        }
        let snap = serde_json::to_value(m.snapshot("now", 0)).unwrap();
        let at = snap["history"]["at"].as_array().unwrap();
        assert_eq!(at.len(), KEEP);
        assert_eq!(at[0], 5);
        assert_eq!(snap["now"]["cpu"], serde_json::Value::Null);
        assert_eq!(snap["games"], serde_json::json!([]));
    }
}
