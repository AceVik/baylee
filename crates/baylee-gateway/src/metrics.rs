//! Server metrics for the admin console (`GET /admin/metrics`;
//! `docs/protocol/administration.md` §"The admin console"): the host's load,
//! CPU, memory, disk and network, this process's open sockets and request
//! rate, and the CPU and memory of each engine process on this machine,
//! sampled every [`INTERVAL`] into a ring of the last hour ([`KEEP`] samples),
//! in memory only. Nothing here names a person: a game's id and its process id
//! are the most a sample says. Beside the ring lie the day's minutes (`day`),
//! of which the means of every quarter of an hour are kept in the store
//! (`quarters`); what changes slowly (`machine`: sensors, disks, the
//! certificate); and how long the database's answers took (`statements`).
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

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use parking_lot::Mutex;

mod answer;
mod answer_times;
pub(crate) mod certificate;
mod day;
mod host;
pub(crate) mod machine;
pub(crate) mod places;
mod quarters;
pub(crate) mod resources;
pub(crate) mod sensors;
pub(crate) mod statements;
mod traffic;

pub use answer::{GameColumns, HostNow, MetricsHistory, MetricsSnapshot, RelayShown, SampleShown};
pub use answer_times::{Counted, spawn_answer_times};
pub(crate) use day::Quarters;
pub use day::{DayHistory, ErrorCounts};
use host::{DISK_PATH, DbReading, Reading, clock_ticks, read};
pub use traffic::{Totals, Traffic};

/// How often a sample is taken.
pub const INTERVAL: Duration = Duration::from_secs(5);

/// How many samples are kept: an hour at [`INTERVAL`].
pub const KEEP: usize = 720;

/// One engine process in a sample.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct GameSample {
    #[serde(skip)]
    pub resources: baylee_worker::resources::Process,
    #[serde(skip)]
    pub relay: Option<f64>,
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
    #[serde(skip)]
    pub resources: baylee_worker::resources::Process,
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
    /// Cores this process used over the interval.
    pub gateway_cpu: Option<f32>,
    /// This process's resident memory, in bytes.
    pub gateway_rss: Option<u64>,
    /// The database's answer time in milliseconds.
    pub db_ms: Option<f64>,
    /// Database connections in use.
    pub db_busy: Option<u32>,
    /// Game frames per second, over every game.
    pub frames: f64,
    /// Their bytes per second.
    pub frame_bytes: f64,
    /// The games' mean answer time in milliseconds.
    pub answer_ms: Option<f64>,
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
    failed: u64,
}

struct Inner {
    last: Option<Last>,
    ring: VecDeque<Sample>,
    day: day::Day,
    /// The latest reading's gauges that the ring does not keep.
    mem_total: Option<u64>,
    disk_total: Option<u64>,
    host_uptime: Option<u64>,
    load: Option<[f32; 3]>,
    /// The database's size, from the last reading that asked for it.
    db_size: Option<u64>,
    /// How long a free connection to it was waited for last, in milliseconds,
    /// and how many are open and in use.
    db_pool: DbReading,
    /// What passed through each running game over the last interval.
    relay: Vec<RelayShown>,
}

/// Which part of the ring an answer holds.
#[derive(Clone, Debug, Default)]
pub struct Span {
    /// Only samples taken after this (Unix seconds), so a page that is open
    /// asks for what it does not have yet.
    pub since: Option<u64>,
    /// Whose columns come with it.
    pub games: Columns,
}

/// Whose history an answer holds. A game's column is read out of every sample
/// of the hour, so all of them at once is for the console on the machine.
#[derive(Clone, Debug, Default)]
pub enum Columns {
    /// Every engine process of the latest sample.
    #[default]
    All,
    /// One game's.
    One(String),
    /// None.
    None,
}

/// What `GET /manage/server` reads of the measurements.
pub(crate) struct DayShown {
    pub(crate) history: DayHistory,
    /// The disk: how much there is, and how much of it is used.
    pub(crate) disk: Option<(u64, u64)>,
    pub(crate) db_size: Option<u64>,
    pub(crate) errors: ErrorCounts,
}

/// The way to the database: this gateway's connections.
/// @openapi
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub(crate) struct PoolShown {
    /// @description How long a free one was waited for last, in milliseconds.
    pub(crate) wait_ms: Option<f64>,
    /// @description How long the shortest question took last, in milliseconds;
    /// `null` while the database does not answer.
    pub(crate) answer_ms: Option<f64>,
    /// @description How many are open.
    pub(crate) open: Option<u32>,
    /// @description Of them in use.
    pub(crate) busy: Option<u32>,
}

/// The last five to ten minutes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Lately {
    /// The share of all cores that was busy.
    pub(crate) cpu: Option<f64>,
    /// How long games took to answer, in milliseconds; `None` where nobody acted.
    pub(crate) answer_ms: Option<f64>,
    /// How many requests failed in the last hour.
    pub(crate) errors: u64,
}

/// The sampler's state: the ring, the day's minutes and the request counters.
pub struct Metrics {
    /// Every request the public router served; bumped by [`count`].
    requests: AtomicU64,
    /// Those of them answered with an error of the gateway's own (`5xx`).
    failed: AtomicU64,
    facts: Facts,
    inner: Mutex<Inner>,
    /// What is known of the machine beside the samples.
    machine: Mutex<machine::Machine>,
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
            failed: AtomicU64::new(0),
            facts,
            inner: Mutex::new(Inner {
                last: None,
                ring: VecDeque::with_capacity(KEEP),
                day: day::Day::default(),
                mem_total: None,
                disk_total: None,
                host_uptime: None,
                load: None,
                db_size: None,
                db_pool: DbReading::default(),
                relay: Vec::new(),
            }),
            machine: Mutex::default(),
        }
    }

    /// What is known of the machine beside the samples.
    pub(crate) fn machine(&self) -> machine::Machine {
        self.machine.lock().clone()
    }

    /// The operating system, the load averages and how long the machine runs.
    pub(crate) fn host(&self) -> (&'static str, Option<[f64; 3]>, Option<u64>) {
        let inner = self.inner.lock();
        let load = inner.load.map(|load| load.map(f64::from));
        (self.facts.platform, load, inner.host_uptime)
    }

    /// Memory: how much there is, and how much of it is in use.
    pub(crate) fn memory(&self) -> Option<(u64, u64)> {
        let inner = self.inner.lock();
        let used = inner.ring.back().and_then(|sample| sample.mem_used);
        inner.mem_total.zip(used)
    }

    /// The engine processes of the last sample.
    pub(crate) fn engines(&self) -> Vec<GameSample> {
        let inner = self.inner.lock();
        inner
            .ring
            .back()
            .map_or_default(|sample| sample.games.clone())
    }

    /// The way to the database at the last sample.
    pub(crate) fn pool(&self) -> PoolShown {
        let inner = self.inner.lock();
        let of = inner.db_pool;
        PoolShown {
            wait_ms: of.wait_ms,
            answer_ms: of.ms,
            open: of.open,
            busy: of.busy,
        }
    }

    /// The last minutes as of `now`: what an administrator is shown as now.
    pub(crate) fn lately(&self, now: u64) -> Lately {
        let inner = self.inner.lock();
        let history = inner.day.history(now, 1, 300);
        // The step that has just begun says little alone.
        let mean = |column: &[Option<f64>]| {
            let last: Vec<f64> = column.iter().rev().take(2).flatten().copied().collect();
            let count = u32::try_from(last.len()).ok().filter(|count| *count > 0)?;
            Some(last.iter().sum::<f64>() / f64::from(count))
        };
        Lately {
            cpu: mean(&history.cpu),
            answer_ms: mean(&history.answer_ms),
            errors: inner.day.errors(now).last_hour,
        }
    }

    /// What was measured in the quarter of an hour that began at `at`.
    fn quarter(&self, at: u64) -> Vec<(&'static str, f64)> {
        let inner = self.inner.lock();
        let mut measured = inner.day.quarter(at);
        resources::quarter(&inner.ring, at, &mut measured);
        if !measured.is_empty()
            && let Some(size) = inner.db_size
        {
            measured.push(("db_size", float(size)));
        }
        measured
    }

    /// One more request served.
    pub fn served(&self) {
        self.requests.fetch_add(1, Ordering::Relaxed);
    }

    /// One of the requests served was answered with an error of the gateway's
    /// own.
    pub fn failed(&self) {
        self.failed.fetch_add(1, Ordering::Relaxed);
    }

    /// The last `hours` as of `now`, in steps of `step_secs`.
    pub(crate) fn day(&self, now: u64, hours: u16, step_secs: u32) -> DayShown {
        let inner = self.inner.lock();
        let used = inner.ring.back().and_then(|sample| sample.disk_used);
        DayShown {
            history: inner.day.history(now, hours, step_secs),
            disk: inner.disk_total.zip(used),
            db_size: inner.db_size,
            errors: inner.day.errors(now),
        }
    }

    /// Takes `reading` as the sample at `at` (unix seconds), `mono` after
    /// the previous one.
    pub fn tick(&self, reading: Reading, at: u64, mono: Instant) {
        let requests = self.requests.load(Ordering::Relaxed);
        let failed = self.failed.load(Ordering::Relaxed);
        let mut inner = self.inner.lock();
        let (sample, relay) = derive(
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
        inner.db_size = reading.db.size.or(inner.db_size);
        inner.db_pool = reading.db;
        let before = inner.last.as_ref().map(|last| &last.reading);
        self.machine.lock().read(before, &reading);
        let since = inner.last.as_ref().map_or(0, |last| last.failed);
        inner.day.add(
            &sample,
            day::Now {
                people: reading.people,
                games: relay.len(),
                errors: failed.saturating_sub(since),
            },
        );
        inner.relay = relay;
        if inner.ring.len() == KEEP {
            inner.ring.pop_front();
        }
        inner.ring.push_back(sample);
        inner.last = Some(Last {
            mono,
            reading,
            requests,
            failed,
        });
    }

    /// The answer of `GET /admin/metrics`.
    pub fn snapshot(&self, at: &str, process_uptime_secs: u64, span: &Span) -> MetricsSnapshot {
        let inner = self.inner.lock();
        let ring = &inner.ring;
        let now = ring.back();
        // The ring is in order of time, so what is asked for is its end.
        let from = span
            .since
            .map_or(0, |since| ring.partition_point(|s| s.at <= since));
        let part = || ring.range(from..);
        let games: Vec<GameColumns> = now.map_or_default(|latest| {
            latest
                .games
                .iter()
                .filter(|game| match &span.games {
                    Columns::All => true,
                    Columns::One(id) => game.game_id == *id,
                    Columns::None => false,
                })
                .map(|game| {
                    fn same<'a>(s: &'a Sample, game: &GameSample) -> Option<&'a GameSample> {
                        s.games
                            .iter()
                            .find(|g| g.game_id == game.game_id && g.pid == game.pid)
                    }
                    let cpu: Vec<Option<f64>> = part()
                        .map(|s| same(s, game).and_then(|g| g.cpu).map(f64::from))
                        .collect();
                    let rss: Vec<Option<u64>> =
                        part().map(|s| same(s, game).map(|g| g.rss)).collect();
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
                db_size: inner.db_size,
                load: inner.load.map(|load| load.map(f64::from)),
            },
            now: now.map(|sample| SampleShown {
                relay: inner.relay.clone(),
                ..SampleShown::from(sample)
            }),
            history: MetricsHistory {
                at: part().map(|s| s.at).collect(),
                cpu: part().map(|s| s.cpu.map(f64::from)).collect(),
                load1: part().map(|s| s.load1.map(f64::from)).collect(),
                mem_used: part().map(|s| s.mem_used).collect(),
                disk_used: part().map(|s| s.disk_used).collect(),
                net_in: part().map(|s| s.net_in).collect(),
                net_out: part().map(|s| s.net_out).collect(),
                sockets: part().map(|s| s.sockets).collect(),
                requests: part().map(|s| s.requests).collect(),
                gateway_cpu: part().map(|s| s.gateway_cpu.map(f64::from)).collect(),
                gateway_rss: part().map(|s| s.gateway_rss).collect(),
                db_ms: part().map(|s| s.db_ms).collect(),
                db_busy: part().map(|s| s.db_busy).collect(),
                frames: part().map(|s| s.frames).collect(),
                frame_bytes: part().map(|s| s.frame_bytes).collect(),
                answer_ms: part().map(|s| s.answer_ms).collect(),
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
) -> (Sample, Vec<RelayShown>) {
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
    let cores = |before: u64, after: u64| {
        (secs > 0.0 && clock_ticks > 0)
            .then(|| (rate(before, after, secs) / float(clock_ticks)) as f32)
    };
    let mut games: Vec<GameSample> = reading
        .procs
        .iter()
        .map(|proc_| {
            let before = prev.and_then(|p| {
                p.procs
                    .iter()
                    .find(|q| q.pid == proc_.pid && q.game_id == proc_.game_id)
            });
            let cpu = before.and_then(|b| cores(b.ticks, proc_.ticks));
            GameSample {
                resources: proc_.resources,
                relay: None,
                game_id: proc_.game_id.clone(),
                pid: proc_.pid,
                cpu,
                rss: proc_.rss,
            }
        })
        .collect();
    games.extend(reading.remote.iter().cloned());
    let (relay, all) = relayed(prev, reading, secs);
    let rates: HashMap<_, _> = relay
        .iter()
        .map(|r| (r.game_id.as_str(), r.bytes))
        .collect();
    for game in &mut games {
        game.relay = rates.get(game.game_id.as_str()).copied();
    }
    let sample = Sample {
        resources: reading.resources,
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
        gateway_cpu: match (prev.and_then(|p| p.own), reading.own) {
            (Some((before, _)), Some((after, _))) => cores(before, after),
            _ => None,
        },
        gateway_rss: reading.own.map(|(_, rss)| rss),
        db_ms: reading.db.ms,
        db_busy: reading.db.busy,
        frames: rate(0, all.frames, secs),
        frame_bytes: rate(0, all.bytes, secs),
        answer_ms: mean_ms(all),
        games,
    };
    (sample, relay)
}

/// What passed through each running game since the last tick, and through all
/// of them together. A game that is new has its counters from its start.
fn relayed(prev: Option<&Reading>, reading: &Reading, secs: f64) -> (Vec<RelayShown>, Totals) {
    let before: HashMap<&str, Totals> = prev
        .into_iter()
        .flat_map(|p| &p.traffic)
        .map(|(id, totals)| (id.as_str(), *totals))
        .collect();
    let mut all = Totals::default();
    let relay = reading
        .traffic
        .iter()
        .map(|(id, now)| {
            let was = before.get(id.as_str()).copied().unwrap_or_default();
            let since = Totals {
                frames: now.frames.saturating_sub(was.frames),
                bytes: now.bytes.saturating_sub(was.bytes),
                answers: now.answers.saturating_sub(was.answers),
                waited: now.waited.saturating_sub(was.waited),
            };
            all.frames += since.frames;
            all.bytes += since.bytes;
            all.answers += since.answers;
            all.waited += since.waited;
            RelayShown {
                game_id: id.clone(),
                frames: rate(0, since.frames, secs),
                bytes: rate(0, since.bytes, secs),
                answer_ms: mean_ms(since),
            }
        })
        .collect();
    (relay, all)
}

/// The mean answer time of an interval, in milliseconds.
fn mean_ms(since: Totals) -> Option<f64> {
    (since.answers > 0).then(|| float(since.waited) / float(since.answers) / 1e6)
}

/// Counts every request the public router serves; the admin console's own
/// listener is not behind it.
pub async fn count(
    axum::extract::State(state): axum::extract::State<crate::Shared>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    state.metrics.served();
    let method = request.method().clone();
    let route = request
        .extensions()
        .get::<axum::extract::MatchedPath>()
        .cloned();
    let route = move || route.map(|route| route.as_str().to_owned());
    let answer = crate::faults::watched(method, route, next.run(request)).await;
    if answer.status().is_server_error() {
        state.metrics.failed();
    }
    answer
}

/// Samples every [`INTERVAL`] for as long as the process runs, and looks after
/// what is measured more rarely.
pub fn spawn(state: crate::Shared) {
    machine::spawn(&state);
    quarters::spawn(state.clone());
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(INTERVAL);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut round: u32 = 0;
        loop {
            interval.tick().await;
            let games = local_engines(&state);
            let mut reading = tokio::task::spawn_blocking(move || read(&games))
                .await
                .unwrap_or_default();
            reading.remote = measured_by_agents(&state, &reading);
            reading.traffic = traffic(&state);
            reading.db = ask(&state.db, round.is_multiple_of(SIZE_EVERY)).await;
            reading.people = u32::try_from(crate::admin::online_ids(&state).len()).ok();
            round = round.wrapping_add(1);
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

/// The games in play and their counters.
fn traffic(state: &crate::AppState) -> Vec<(String, Totals)> {
    state
        .lobby
        .lock()
        .running()
        .map(|game| (game.id.clone(), game.traffic.totals()))
        .collect()
}

/// Game `game_id`'s counters, for the relay that passes its frames on. A game
/// that is not here gets counters nobody reads.
pub fn traffic_of(state: &crate::AppState, game_id: &str) -> std::sync::Arc<Traffic> {
    let lobby = state.lobby.lock();
    lobby
        .games
        .get(game_id)
        .map_or_default(|game| std::sync::Arc::clone(&game.traffic))
}

/// Engine processes this machine cannot read, as their agents measured them.
/// An agent answers only for games it was ordered to run, and what was read
/// here goes before what an agent says.
fn measured_by_agents(state: &crate::AppState, here: &Reading) -> Vec<GameSample> {
    let said: Vec<GameSample> = {
        let agents = state.agents.lock();
        agents
            .connected
            .values()
            .filter_map(|agent| Some((agent, agent.fresh_usage()?)))
            .flat_map(|(agent, usage)| {
                let theirs: HashSet<&str> = agent.games.iter().map(String::as_str).collect();
                usage
                    .engines
                    .iter()
                    .filter(move |engine| theirs.contains(engine.game_id.as_str()))
            })
            .cloned()
            .collect()
    };
    if said.is_empty() {
        return said;
    }
    let read: HashSet<&str> = here.procs.iter().map(|p| p.game_id.as_str()).collect();
    let lobby = state.lobby.lock();
    said.into_iter()
        .filter(|s| !read.contains(s.game_id.as_str()) && lobby.games.contains_key(&s.game_id))
        .collect()
}

/// Every how many rounds the database's size is asked for: once a minute.
const SIZE_EVERY: u32 = 12;

/// How long the database may take before it counts as not answering.
const DB_WAIT: Duration = Duration::from_secs(3);

/// Asks the database the shortest question there is, and now and then its
/// size.
async fn ask(db: &sea_orm::DatabaseConnection, size: bool) -> DbReading {
    use sea_orm::{ConnectionTrait as _, DatabaseBackend, Statement};
    let pool = db.get_postgres_connection_pool();
    let idle = u32::try_from(pool.num_idle()).unwrap_or(u32::MAX);
    let open = pool.size();
    let busy = Some(open.saturating_sub(idle));
    let waited = Instant::now();
    let free = tokio::time::timeout(DB_WAIT, pool.acquire()).await;
    let wait_ms = matches!(free, Ok(Ok(_))).then(|| waited.elapsed().as_secs_f64() * 1000.0);
    drop(free);
    let ask = |sql: &'static str| {
        let question = Statement::from_string(DatabaseBackend::Postgres, sql);
        tokio::time::timeout(DB_WAIT, async move { db.query_one_raw(question).await })
    };
    let started = Instant::now();
    let answered = matches!(ask("SELECT 1").await, Ok(Ok(Some(_))));
    let ms = answered.then(|| started.elapsed().as_secs_f64() * 1000.0);
    let mut bytes = None;
    if size
        && answered
        && let Ok(Ok(Some(row))) = ask("SELECT pg_database_size(current_database())").await
    {
        bytes = row
            .try_get_by_index::<i64>(0)
            .ok()
            .and_then(|bytes| u64::try_from(bytes).ok());
    }
    DbReading {
        ms,
        wait_ms,
        busy,
        open: Some(open),
        size: bytes,
    }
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
                resources: baylee_worker::resources::Process::default(),
                game_id: "g1".into(),
                pid: 10,
                ticks,
                rss: 4096,
            }],
            ..Reading::default()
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
        let snap = serde_json::to_value(m.snapshot("now", 10, &Span::default())).unwrap();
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
        let snap = serde_json::to_value(m.snapshot("now", 20, &Span::default())).unwrap();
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
        let snap = serde_json::to_value(m.snapshot("now", 0, &Span::default())).unwrap();
        let at = snap["history"]["at"].as_array().unwrap();
        assert_eq!(at.len(), KEEP);
        assert_eq!(at[0], 5);
        assert_eq!(snap["now"]["cpu"], serde_json::Value::Null);
        assert_eq!(snap["games"], serde_json::json!([]));
    }

    /// The gateway's own process, the database, what passed through the games
    /// and what an agent measured, one tick after another.
    #[test]
    fn the_gateway_itself_and_its_games_are_sampled_beside_the_host() {
        let m = Metrics::new(Facts {
            platform: "test",
            cores: 2,
            clock_ticks: 100,
        });
        let through = |frames, bytes, answers, waited| Totals {
            frames,
            bytes,
            answers,
            waited,
        };
        let far = GameSample {
            resources: baylee_worker::resources::Process {
                open_files: Some(8),
                anonymous_kib: Some(4),
                ..Default::default()
            },
            relay: None,
            game_id: "far".into(),
            pid: 77,
            cpu: Some(0.5),
            rss: 9,
        };
        let first = Reading {
            own: Some((100, 5000)),
            traffic: vec![("g1".into(), through(10, 1000, 1, 1_000_000))],
            db: host::DbReading {
                ms: Some(0.5),
                busy: Some(1),
                size: Some(123),
                ..host::DbReading::default()
            },
            ..Reading::default()
        };
        let second = Reading {
            own: Some((600, 6000)),
            remote: vec![far],
            traffic: vec![
                ("g1".into(), through(30, 6000, 3, 21_000_000)),
                ("g2".into(), through(5, 500, 0, 0)),
            ],
            db: host::DbReading::default(),
            ..Reading::default()
        };
        let t0 = Instant::now();
        m.tick(first, 100, t0);
        m.tick(second, 105, t0 + Duration::from_secs(5));
        let (_, history, _) = m.processes(Some("far"));
        let history = serde_json::to_value(history).unwrap();
        assert_eq!(history[0]["anonymous"], 4096);
        assert_eq!(history[0]["open_files"], 8);
        assert!(m.quarter(0).contains(&("engines.open_files", 8.0)));
        let snap = serde_json::to_value(m.snapshot("now", 0, &Span::default())).unwrap();
        let now = &snap["now"];
        assert!((now["gateway_cpu"].as_f64().unwrap() - 1.0).abs() < 1e-6);
        assert_eq!(now["gateway_rss"], 6000);
        assert_eq!(now["db_ms"], serde_json::Value::Null, "it did not answer");
        assert_eq!(snap["history"]["db_ms"][0], 0.5);
        assert_eq!(snap["host"]["db_size"], 123, "kept until asked again");
        assert_eq!(now["frames"], 5.0);
        assert_eq!(now["frame_bytes"], 1100.0);
        assert_eq!(now["answer_ms"], 10.0);
        assert_eq!(
            now["relay"],
            serde_json::json!([
                {"game_id": "g1", "frames": 4.0, "bytes": 1000.0, "answer_ms": 10.0},
                {"game_id": "g2", "frames": 1.0, "bytes": 100.0, "answer_ms": null},
            ])
        );
        assert_eq!(
            now["games"],
            serde_json::json!([{"game_id": "far", "pid": 77, "cpu": 0.5, "rss": 9}])
        );
        // An open page asks for what it lacks, and for one game or none.
        let ask = |since, games| {
            let span = Span { since, games };
            serde_json::to_value(m.snapshot("now", 0, &span)).unwrap()
        };
        let later = ask(Some(100), Columns::One("far".into()));
        assert_eq!(later["history"]["at"], serde_json::json!([105]));
        assert_eq!(later["games"][0]["rss"], serde_json::json!([9]));
        assert_eq!(later["now"], *now);
        assert_eq!(ask(None, Columns::None)["games"], serde_json::json!([]));
        assert_eq!(
            ask(None, Columns::One("g2".into()))["games"],
            serde_json::json!([])
        );
        assert_eq!(
            ask(Some(105), Columns::All)["history"]["at"],
            serde_json::json!([])
        );
    }

    /// Two hundred games cost less than one percent of a core
    /// (`docs/protocol/administration.md` §"The admin console"): reading
    /// them, making the sample and keeping it, each round of [`INTERVAL`].
    #[cfg(target_os = "linux")]
    #[test]
    fn two_hundred_games_are_sampled_in_under_a_hundredth_of_a_core() {
        struct Sleepers(Vec<std::process::Child>);
        impl Drop for Sleepers {
            fn drop(&mut self) {
                for child in &mut self.0 {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
        }
        let sleepers = Sleepers(
            (0..200)
                .map(|_| {
                    std::process::Command::new("sleep")
                        .arg("120")
                        .spawn()
                        .unwrap()
                })
                .collect(),
        );
        let games: Vec<(String, u32)> = sleepers
            .0
            .iter()
            .map(|child| (uuid::Uuid::now_v7().to_string(), child.id()))
            .collect();
        let counted: Vec<Traffic> = games.iter().map(|_| Traffic::default()).collect();
        // This thread's own time: other tests run beside this one.
        let spent = || {
            let stat = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap();
            stat.split_whitespace()
                .next()
                .and_then(|ns| ns.parse::<u64>().ok())
                .unwrap()
        };
        let m = Metrics::default();
        let t0 = Instant::now();
        let before = spent();
        for round in 0..20u64 {
            let mut reading = read(&games);
            assert_eq!(reading.procs.len(), 200);
            reading.traffic = games
                .iter()
                .zip(&counted)
                .map(|((id, _), traffic)| (id.clone(), traffic.totals()))
                .collect();
            m.tick(
                reading,
                round,
                t0 + INTERVAL * u32::try_from(round).unwrap(),
            );
        }
        let each = Duration::from_nanos((spent() - before) / 20);
        eprintln!("200 games: {each:?} a round of {INTERVAL:?}");
        assert!(each < INTERVAL / 100, "one round costs {each:?}");
        // And so does an open page: the answer it asks for every round.
        let before = spent();
        for since in 0..20 {
            let span = Span {
                since: Some(since),
                games: Columns::One(games[0].0.clone()),
            };
            let answer = serde_json::to_vec(&m.snapshot("now", 0, &span)).unwrap();
            assert!(!answer.is_empty());
        }
        let each = Duration::from_nanos((spent() - before) / 20);
        eprintln!("one answer: {each:?}");
        assert!(each < INTERVAL / 100, "one answer costs {each:?}");
    }
}
