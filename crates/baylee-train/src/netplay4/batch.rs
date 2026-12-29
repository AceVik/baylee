//! One v4/v5 net's steps from every game of a process, run in batches on one
//! set of sessions: the GPU's way to play the trained AI from many threads
//! (`eval4 --inference-batch`).
//!
//! Games stay synchronous threads. A [`NetPlayer4`](super::NetPlayer4) built
//! on a [`BatchedNet4`] sends each step's packed row to the lane of its depth
//! graph and waits for its outputs. A lane is one session and one thread.
//! While a call runs, the steps of the other games queue up, and the next
//! call takes all of them: no step waits for a batch to fill. A call holds at
//! most `max_rows` rows and `token_budget` padded entity and candidate
//! tokens; queued rows are grouped by size first, so a menu of thousands of
//! candidates is not padded into every row.
//!
//! The process holds one copy of each graph instead of one per thread, which
//! is what let `eval4` run more games than the card has memory for copies.
//!
//! **Servers (the CPU's way).** A lane may hold several sessions of its
//! graph, each on a thread of its own ([`BatchedNet4::load_served`],
//! `eval4 --inference-servers`), that take calls from the one queue at
//! once: then each takes a single call's rows and leaves the rest to the
//! others. On the CPU a call of many rows costs about as much per row as a
//! row alone (r1 on a Ryzen 3900X, one intra-op thread: 32 ms an
//! observation row and 33–42 ms a decision row, whatever the call holds), so
//! steps get cheaper only by running on more cores at once, and a
//! single-threaded session per core does that better than intra-op threads
//! (11 ms a row on four of them at 24 rows a call, against 8 ms from four
//! servers). A server's call of one row runs exactly as the owned path's
//! single step does.
//!
//! **Determinism.** Rows never mix in the graph, but kernels depend on the
//! call's shapes, so a row's outputs can differ from the single-step path by
//! floating-point rounding, and which rows share a call depends on timing.
//! Runs are not bitwise reproducible; reports record the batch limit. With
//! unpadded calls of one row (`max_rows = 1`) every row is the single step's,
//! bit for bit, whichever server runs it. The fixed `MIGraphX` lane pads
//! single rows to its compiled input shape and rejects larger rows.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Instant;

use anyhow::anyhow;
use baylee_driver::{AcceleratorKind, GraphPrecision, HardwareConfig};
use ort::session::Session;

use super::inference::{StepRow, run_rows};
use super::{
    IntraOp4, StepOutputs, abi, identity, load_session_threads, load_session_with_hardware,
    migraphx,
};

mod coreml;
mod fixed;
mod g3;

/// The most sessions one lane serves from.
pub const MAX_SERVERS: usize = 64;

/// The most intra-op threads one session may run a call on.
pub const MAX_INTRA_THREADS: usize = 256;

/// Limits on one batched call.
#[derive(Clone, Copy, Debug)]
pub struct BatchLimits4 {
    /// Rows per call.
    pub max_rows: usize,
    /// Padded entity plus candidate tokens per call; a larger single row
    /// still runs, alone.
    pub token_budget: usize,
}

impl BatchLimits4 {
    /// Padded tokens a row may cost on average before a call is split.
    const TOKENS_PER_ROW: usize = 512;

    /// At most `rows` rows of about a large board each.
    #[must_use]
    pub const fn for_rows(rows: usize) -> Self {
        Self {
            max_rows: rows,
            token_budget: rows * Self::TOKENS_PER_ROW,
        }
    }
}

const MIGRAPHX_LIMITS: BatchLimits4 = BatchLimits4::for_rows(1);

impl Default for BatchLimits4 {
    fn default() -> Self {
        Self::for_rows(32)
    }
}

struct Job {
    row: StepRow,
    reply: SyncSender<anyhow::Result<StepOutputs>>,
}

#[derive(Default)]
struct Queue {
    jobs: Vec<Job>,
    closed: bool,
}

type SharedQueue = Arc<(Mutex<Queue>, Condvar)>;

struct Lane {
    queue: SharedQueue,
    threads: Vec<JoinHandle<()>>,
    /// What the lane's servers did together.
    counters: Counters,
}

/// Calls run, rows answered, nanoseconds spent in calls and how many rows
/// each call held, by every server of a lane together.
#[derive(Default)]
struct LaneCounters {
    calls: AtomicU64,
    rows: AtomicU64,
    nanos: AtomicU64,
    rows_per_call: Mutex<Sizes>,
}

type Counters = Arc<LaneCounters>;

/// How often each size occurred: rows a call held, or steps a lockstep
/// group sent at once.
type Sizes = BTreeMap<usize, u64>;

/// A distribution of sizes, summed up.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct SizeSummary4 {
    /// How many there were.
    pub count: u64,
    /// Their mean.
    pub mean: f64,
    /// Their median (the lower one of an even count).
    pub p50: usize,
    /// The largest.
    pub max: usize,
}

impl SizeSummary4 {
    #[allow(
        clippy::cast_precision_loss,
        reason = "counts of calls, far below 2^53"
    )]
    fn of(sizes: &Sizes) -> Self {
        let count: u64 = sizes.values().sum();
        if count == 0 {
            return Self::default();
        }
        let total: u64 = sizes.iter().map(|(size, n)| *size as u64 * n).sum();
        let half = count.div_ceil(2);
        let mut seen = 0;
        let p50 = sizes
            .iter()
            .find(|(_, n)| {
                seen += **n;
                seen >= half
            })
            .map_or(0, |(size, _)| *size);
        Self {
            count,
            mean: total as f64 / count as f64,
            p50,
            max: sizes.keys().next_back().copied().unwrap_or(0),
        }
    }
}

/// What one depth graph's lane did: calls, rows, seconds in calls and rows
/// a call.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct LaneStats4 {
    /// Calls run.
    pub calls: u64,
    /// Rows answered.
    pub rows: u64,
    /// Seconds spent in calls, every server's added up.
    pub call_seconds: f64,
    /// Rows a call held.
    pub rows_per_call: SizeSummary4,
}

impl LaneStats4 {
    fn of(counters: &LaneCounters) -> Self {
        Self {
            calls: counters.calls.load(Ordering::Relaxed),
            rows: counters.rows.load(Ordering::Relaxed),
            // Nanoseconds, exact in an f64 for 104 days of calls.
            #[allow(clippy::cast_precision_loss, reason = "nanoseconds below 2^53")]
            call_seconds: counters.nanos.load(Ordering::Relaxed) as f64 * 1e-9,
            rows_per_call: SizeSummary4::of(
                &counters
                    .rows_per_call
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner),
            ),
        }
    }
}

/// A fixed session and its row shape must always travel together.
enum Provider {
    Threads,
    Driver(HardwareConfig, usize),
    CoreMl {
        hw: HardwareConfig,
        overflow: coreml::Fallback,
    },
    MiGraphX {
        hw: HardwareConfig,
        large: bool,
    },
}

/// The depth graphs of one model directory, shared by every player built on it.
pub struct BatchedNet4 {
    pub(super) model: super::ModelFiles,
    limits: BatchLimits4,
    provider: Provider,
    /// Sessions per lane, each on its own thread.
    servers: usize,
    /// How each session runs a call on the CPU.
    intra: IntraOp4,
    lanes: Mutex<BTreeMap<u8, Lane>>,
    /// Steps each lockstep group sent at once ([`Self::run_group`]).
    groups: Mutex<Sizes>,
}

impl BatchedNet4 {
    /// Opens a supported V4/V5 model directory, as
    /// [`NetPlayer4::load_with`](super::NetPlayer4::load_with) does, for
    /// sharing.
    ///
    /// # Errors
    /// When the ONNX model or metadata cannot be loaded.
    pub fn load(
        path: &Path,
        limits: BatchLimits4,
        catalog: impl Into<super::CatalogRead4>,
    ) -> anyhow::Result<Arc<Self>> {
        Self::load_served(path, limits, catalog, 1)
    }

    /// [`Self::load`] with `servers` sessions of each depth graph, each on a
    /// thread of its own, answering calls at once (the module's
    /// "Servers"). One is [`Self::load`]'s single session per graph.
    ///
    /// # Errors
    /// When `servers` is outside `1..=`[`MAX_SERVERS`], or the ONNX model or
    /// metadata cannot be loaded.
    pub fn load_served(
        path: &Path,
        limits: BatchLimits4,
        catalog: impl Into<super::CatalogRead4>,
        servers: usize,
    ) -> anyhow::Result<Arc<Self>> {
        Self::load_served_threads(path, limits, catalog, servers, 1)
    }

    /// [`Self::load_served`] with every session running its calls on
    /// `threads` intra-op threads. One is the reference path. With more,
    /// the threads sleep between operators, so servers times threads can
    /// match the cores without idle spinning taking them.
    ///
    /// # Errors
    /// When `servers` is outside `1..=`[`MAX_SERVERS`], `threads` outside
    /// `1..=`[`MAX_INTRA_THREADS`], or the ONNX model or metadata cannot be
    /// loaded.
    pub fn load_served_threads(
        path: &Path,
        limits: BatchLimits4,
        catalog: impl Into<super::CatalogRead4>,
        servers: usize,
        threads: usize,
    ) -> anyhow::Result<Arc<Self>> {
        anyhow::ensure!(
            limits.max_rows >= 1 && limits.token_budget >= 1,
            "a batch needs at least one row and one token"
        );
        anyhow::ensure!(
            (1..=MAX_SERVERS).contains(&servers),
            "a lane is served by 1..={MAX_SERVERS} sessions"
        );
        anyhow::ensure!(
            (1..=MAX_INTRA_THREADS).contains(&threads),
            "a session runs on 1..={MAX_INTRA_THREADS} threads"
        );
        let (model, depth, session) = super::ModelFiles::open(path, catalog.into())?;
        let net = Self {
            model,
            limits,
            provider: Provider::Threads,
            servers,
            intra: IntraOp4 {
                threads,
                spinning: threads <= 1,
            },
            lanes: Mutex::new(BTreeMap::new()),
            groups: Mutex::default(),
        };
        // The model's own first session has one thread.
        let session = if threads > 1 {
            net.open_depth(depth)?
        } else {
            session
        };
        net.start_lane(&mut net.lanes(), depth, session)?;
        Ok(Arc::new(net))
    }

    /// Opens a supported V4/V5 model directory configured for `hardware` and
    /// `worker_slots`, resolving `fp16` vs `fp32` model directories and adaptive
    /// intra-op thread topology automatically. G3 Auto compares complete
    /// observation and decision calls at the default depth in FP32.
    ///
    /// # Errors
    /// When the ONNX model or metadata cannot be loaded.
    pub fn load_with_hardware(
        path: &Path,
        limits: BatchLimits4,
        catalog: impl Into<super::CatalogRead4>,
        hardware: &baylee_driver::HardwareConfig,
        worker_slots: usize,
    ) -> anyhow::Result<Arc<Self>> {
        Self::load_driver_at(path, limits, catalog.into(), hardware, worker_slots, None)
    }

    pub(crate) fn load_driver_at(
        path: &Path,
        limits: BatchLimits4,
        catalog: super::CatalogRead4,
        hardware: &HardwareConfig,
        worker_slots: usize,
        depth: Option<u8>,
    ) -> anyhow::Result<Arc<Self>> {
        if matches!(
            hardware.accelerator,
            AcceleratorKind::Auto | AcceleratorKind::CoreMl
        ) && let Some(default_depth) = identity::declared_g3_depth(path)?
        {
            if hardware.accelerator == AcceleratorKind::CoreMl {
                return Self::load_g3_with_hardware(
                    path,
                    limits,
                    catalog,
                    hardware,
                    worker_slots,
                    depth.unwrap_or(default_depth),
                );
            }
            return Ok(Self::load_g3_auto(
                path,
                limits,
                catalog,
                hardware,
                worker_slots,
                depth.unwrap_or(default_depth),
            )?
            .model);
        }
        Self::check_dynamic_driver(limits, hardware)?;
        let (model, depth, session) =
            super::ModelFiles::open_with_hardware(path, catalog, hardware, worker_slots)?;
        let net = Self::driver(model, limits, hardware, worker_slots);
        net.start_lane(&mut net.lanes(), depth, session)?;
        Ok(Arc::new(net))
    }

    pub(crate) fn driver_config(&self) -> Option<&HardwareConfig> {
        match &self.provider {
            Provider::Driver(hw, _)
            | Provider::MiGraphX { hw, .. }
            | Provider::CoreMl { hw, .. } => Some(hw),
            Provider::Threads => None,
        }
    }

    fn check_dynamic_driver(limits: BatchLimits4, hardware: &HardwareConfig) -> anyhow::Result<()> {
        anyhow::ensure!(
            hardware.effective_accelerator() != AcceleratorKind::MiGraphX,
            "MIGraphX requires fixed input shapes, use load_migraphx_g3"
        );
        anyhow::ensure!(
            limits.max_rows >= 1 && limits.token_budget >= 1,
            "a batch needs at least one row and one token"
        );
        Ok(())
    }

    fn driver(
        model: super::ModelFiles,
        limits: BatchLimits4,
        hardware: &HardwareConfig,
        worker_slots: usize,
    ) -> Self {
        Self {
            model,
            limits,
            provider: Provider::Driver(hardware.clone(), worker_slots),
            servers: 1,
            intra: IntraOp4::SINGLE,
            lanes: Mutex::new(BTreeMap::new()),
            groups: Mutex::default(),
        }
    }

    /// Open G3's observation and K11 graphs on `MIGraphX`. Each lane
    /// serializes its games into calls of one padded row. A larger row
    /// fails before inference, without truncation or a CPU retry.
    ///
    /// # Errors
    /// Requires strict `MIGraphX`, an FP32 Encoder 11 G3 export, depth 11,
    /// and both graphs with every input dimension fixed.
    pub fn load_migraphx_g3(
        path: &Path,
        catalog: impl Into<super::CatalogRead4>,
        hardware: &HardwareConfig,
        thinking_steps: u8,
    ) -> anyhow::Result<Arc<Self>> {
        anyhow::ensure!(
            hardware.effective_accelerator() == AcceleratorKind::MiGraphX
                && hardware.precision == GraphPrecision::Fp32
                && !hardware.graceful_cpu_fallback
                && thinking_steps == 11,
            "fixed MIGraphX requires strict FP32 and --thinking-steps 11"
        );
        let (mut model, _) = super::ModelFiles::read(path, catalog.into())?;
        anyhow::ensure!(
            model.identity.uses_g3_depths()
                && model.encoder_version == 11
                && model.identity.precision.is_none(),
            "fixed MIGraphX requires an FP32 Encoder 11 G3 export"
        );
        model.thinking_steps = thinking_steps;
        let large = migraphx::large_enabled()?;
        let net = Self {
            model,
            limits: MIGRAPHX_LIMITS,
            provider: Provider::MiGraphX {
                hw: hardware.clone(),
                large,
            },
            servers: migraphx::workers(large)?,
            intra: IntraOp4::SINGLE,
            lanes: Mutex::new(BTreeMap::new()),
            groups: Mutex::default(),
        };
        net.open_lanes([0, thinking_steps])?;
        anyhow::ensure!(
            identity::read_model(path)?.2 == net.model.identity,
            "model files changed while opening the fixed MIGraphX sessions"
        );
        Ok(Arc::new(net))
    }

    /// The limits every call keeps.
    #[must_use]
    pub const fn limits(&self) -> BatchLimits4 {
        self.limits
    }

    /// Sessions per depth graph, each answering calls on its own thread.
    #[must_use]
    pub const fn servers(&self) -> usize {
        self.servers
    }

    /// Intra-op threads of each session's calls.
    #[must_use]
    pub const fn intra_threads(&self) -> usize {
        self.intra.threads
    }

    /// Exact model family, architecture and graph/metadata content hashes.
    #[must_use]
    pub const fn model_identity(&self) -> &super::ModelIdentity {
        &self.model.identity
    }

    /// Calls run and rows answered so far, by every lane.
    #[must_use]
    pub fn stats(&self) -> (u64, u64) {
        self.by_depth()
            .values()
            .fold((0, 0), |(calls, rows), lane| {
                (calls + lane.calls, rows + lane.rows)
            })
    }

    /// Seconds spent in calls so far, every lane's and server's added up:
    /// the net's share of a run's work.
    #[must_use]
    pub fn call_seconds(&self) -> f64 {
        self.by_depth().values().map(|lane| lane.call_seconds).sum()
    }

    /// What each depth graph's lane did so far: observation steps run on
    /// depth 0, decisions on their thinking depth.
    #[must_use]
    pub fn by_depth(&self) -> BTreeMap<u8, LaneStats4> {
        self.lanes()
            .iter()
            .map(|(depth, lane)| (*depth, LaneStats4::of(&lane.counters)))
            .collect()
    }

    fn lanes(&self) -> std::sync::MutexGuard<'_, BTreeMap<u8, Lane>> {
        self.lanes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A session of `depth`'s graph, checked against the model.
    fn open_depth(&self, depth: u8) -> anyhow::Result<Session> {
        let path: PathBuf = self.model.model_dir.join(format!("model.k{depth}.onnx"));
        identity::verify_depth_graph(&path, depth, &self.model.identity)?;
        let session = match &self.provider {
            Provider::Driver(hw, slots) => load_session_with_hardware(&path, hw, *slots)?,
            Provider::Threads => load_session_threads(&path, self.intra)?,
            // The final ABI and file checks happen inside the cache lock.
            Provider::CoreMl { hw, .. } => return coreml::open(&self.model, &path, hw, depth),
            Provider::MiGraphX { hw, .. } => {
                migraphx::open(&path, hw, depth, self.model.d_model, migraphx::SHAPE)?
            }
        };
        abi::validate(&session, self.model.encoder_version)?;
        identity::verify_depth_graph(&path, depth, &self.model.identity)?;
        Ok(session)
    }

    /// Starts `depth`'s lane on `session` and, with more than one server,
    /// on as many more sessions of its graph.
    fn start_lane(
        &self,
        lanes: &mut BTreeMap<u8, Lane>,
        depth: u8,
        session: Session,
    ) -> anyhow::Result<()> {
        let mut sessions = vec![session];
        let fixed = matches!(
            self.provider,
            Provider::MiGraphX { .. } | Provider::CoreMl { .. }
        );
        let replicas = if fixed && depth == 0 { 1 } else { self.servers };
        for _ in 1..replicas {
            sessions.push(self.open_depth(depth)?);
        }
        let queue: SharedQueue = Arc::default();
        let counters: Counters = Arc::default();
        let calls_at_once = replicas > 1;
        let large = if let Provider::MiGraphX { hw, large: true } = &self.provider {
            let path = self.model.model_dir.join(format!("model.k{depth}.onnx"));
            let wide = migraphx::open(&path, hw, depth, self.model.d_model, migraphx::LARGE)?;
            abi::validate(&wide, self.model.encoder_version)?;
            Some(wide)
        } else {
            None
        };
        let mut large = large;
        let mut threads = Vec::with_capacity(sessions.len());
        for (server, session) in sessions.into_iter().enumerate() {
            let served = queue.clone();
            let limits = self.limits;
            let d_model = self.model.d_model;
            let profile = match &self.provider {
                Provider::CoreMl { hw, overflow } => fixed::Profile::CoreMl(Box::new(
                    coreml::Overflow::new(&self.model, depth, hw, *overflow),
                )),
                _ => fixed::Profile::MiGraphX(large.take()),
            };
            let counted = counters.clone();
            let thread = std::thread::Builder::new()
                .name(format!("netplay4-k{depth}-{server}"))
                .spawn(move || {
                    if fixed {
                        fixed::serve(session, profile, &served, d_model, &counted, calls_at_once);
                        return;
                    }
                    serve(session, &served, limits, d_model, &counted, calls_at_once);
                });
            match thread {
                Ok(thread) => threads.push(thread),
                Err(error) => {
                    stop(&queue, threads);
                    return Err(error.into());
                }
            }
        }
        lanes.insert(
            depth,
            Lane {
                queue,
                threads,
                counters,
            },
        );
        Ok(())
    }

    /// Opens the lanes that steps of `thinking` thinking steps run on (`0`
    /// for observations) now rather than at their first step, so a provider
    /// that compiles its graph does so before a game waits on it.
    ///
    /// # Errors
    /// A depth graph that does not open.
    pub fn open_lanes(&self, thinking: impl IntoIterator<Item = u8>) -> anyhow::Result<()> {
        for k in thinking {
            if k != 0 {
                self.model.identity.validate_thinking_steps(k)?;
            }
            self.queue_for(self.model.identity.depth_graph(k))?;
        }
        Ok(())
    }

    fn queue_for(&self, depth: u8) -> anyhow::Result<SharedQueue> {
        let mut lanes = self.lanes();
        if let Some(lane) = lanes.get(&depth) {
            return Ok(lane.queue.clone());
        }
        let session = self.open_depth(depth)?;
        self.start_lane(&mut lanes, depth, session)?;
        Ok(lanes[&depth].queue.clone())
    }

    /// Runs one packed step in the next call of its depth graph.
    pub(super) fn run(&self, row: StepRow) -> anyhow::Result<StepOutputs> {
        self.admit(&row)?;
        let queue = self.queue_for(self.model.identity.depth_graph(row.k_val))?;
        let (reply, answer) = mpsc::sync_channel(1);
        {
            let (lock, ready) = &*queue;
            let mut q = lock.lock().unwrap_or_else(PoisonError::into_inner);
            anyhow::ensure!(!q.closed, "the batched net stopped");
            q.jobs.push(Job { row, reply });
            ready.notify_one();
        }
        answer
            .recv()
            .map_err(|_| anyhow!("the batched net stopped"))?
    }

    /// Queues a lockstep group's steps at once, each answered on its own
    /// reply: every lane gets its rows in one go and in the group's order,
    /// so a lane's only server takes them into one call (as far as the
    /// limits allow) and no server starts on part of them. A step whose lane
    /// cannot start, or whose net has stopped, is answered with the error.
    pub(super) fn run_group(&self, steps: Vec<GroupStep4>) {
        *self
            .groups
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(steps.len())
            .or_default() += 1;
        let mut by_depth: BTreeMap<u8, Vec<Job>> = BTreeMap::new();
        for (row, reply) in steps {
            if let Err(error) = self.admit(&row) {
                let _ = reply.send(Err(error));
                continue;
            }
            by_depth
                .entry(self.model.identity.depth_graph(row.k_val))
                .or_default()
                .push(Job { row, reply });
        }
        for (depth, jobs) in by_depth {
            let queue = match self.queue_for(depth) {
                Ok(queue) => queue,
                Err(error) => {
                    for job in jobs {
                        let _ = job.reply.send(Err(anyhow!("{error:#}")));
                    }
                    continue;
                }
            };
            let (lock, ready) = &*queue;
            let mut q = lock.lock().unwrap_or_else(PoisonError::into_inner);
            if q.closed {
                for job in jobs {
                    let _ = job.reply.send(Err(anyhow!("the batched net stopped")));
                }
                continue;
            }
            q.jobs.extend(jobs);
            ready.notify_all();
        }
    }

    /// How many steps the lockstep groups sent at once so far.
    #[must_use]
    pub fn lockstep_groups(&self) -> SizeSummary4 {
        SizeSummary4::of(&self.groups.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

/// One step of a lockstep group and where its outputs go.
pub(super) type GroupStep4 = (StepRow, SyncSender<anyhow::Result<StepOutputs>>);

/// Closes `queue` and waits for the `threads` serving it.
fn stop(queue: &SharedQueue, threads: Vec<JoinHandle<()>>) {
    let (lock, ready) = &**queue;
    lock.lock().unwrap_or_else(PoisonError::into_inner).closed = true;
    ready.notify_all();
    for thread in threads {
        let _ = thread.join();
    }
}

impl Drop for BatchedNet4 {
    /// Stops every lane and waits for it, so the sessions are gone before the
    /// process exits (ONNX Runtime's CUDA teardown aborts otherwise).
    fn drop(&mut self) {
        let lanes = std::mem::take(&mut *self.lanes());
        for lane in lanes.values() {
            let (lock, ready) = &*lane.queue;
            lock.lock().unwrap_or_else(PoisonError::into_inner).closed = true;
            ready.notify_all();
        }
        for (_, lane) in lanes {
            for thread in lane.threads {
                let _ = thread.join();
            }
        }
    }
}

/// A server's thread: takes what is queued, runs it in calls, answers. A
/// lane's only server takes everything queued; one of several takes the
/// rows of one call and leaves the rest to the others (`calls_at_once`).
fn serve(
    mut session: Session,
    queue: &(Mutex<Queue>, Condvar),
    limits: BatchLimits4,
    d_model: usize,
    counters: &LaneCounters,
    calls_at_once: bool,
) {
    let (lock, ready) = queue;
    loop {
        let jobs = {
            let mut q = lock.lock().unwrap_or_else(PoisonError::into_inner);
            while q.jobs.is_empty() && !q.closed {
                q = ready.wait(q).unwrap_or_else(PoisonError::into_inner);
            }
            if q.jobs.is_empty() {
                return;
            }
            if calls_at_once {
                // The oldest rows first, as many as fit one call: no row
                // waits behind rows that came after it.
                let first = calls(&q.jobs, limits).first().map_or(0, |call| call.len());
                let rest = q.jobs.split_off(first);
                let call = std::mem::replace(&mut q.jobs, rest);
                if !q.jobs.is_empty() {
                    ready.notify_one();
                }
                call
            } else {
                // Similar sizes share a call, so little of it is padding.
                q.jobs.sort_by_key(|job| (job.row.k_val, job.row.tokens()));
                std::mem::take(&mut q.jobs)
            }
        };
        for call in calls(&jobs, limits) {
            let rows: Vec<&StepRow> = call.iter().map(|job| &job.row).collect();
            counters.calls.fetch_add(1, Ordering::Relaxed);
            counters
                .rows
                .fetch_add(rows.len() as u64, Ordering::Relaxed);
            *counters
                .rows_per_call
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .entry(rows.len())
                .or_default() += 1;
            let started = Instant::now();
            let outputs = run_rows(&mut session, &rows, d_model);
            let spent = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
            counters.nanos.fetch_add(spent, Ordering::Relaxed);
            match outputs {
                Ok(outputs) => {
                    for (job, out) in call.iter().zip(outputs) {
                        let _ = job.reply.send(Ok(out));
                    }
                }
                Err(e) => {
                    for job in call {
                        let _ = job.reply.send(Err(anyhow!("{e:#}")));
                    }
                }
            }
        }
    }
}

/// Splits sorted jobs into calls within `limits`; a call never mixes depths.
fn calls(jobs: &[Job], limits: BatchLimits4) -> Vec<&[Job]> {
    let mut calls = Vec::new();
    let mut start = 0;
    let mut widest = 0;
    for (i, job) in jobs.iter().enumerate() {
        let rows = i - start;
        let tokens = widest.max(job.row.tokens());
        let fits = rows < limits.max_rows
            && (rows + 1) * tokens <= limits.token_budget
            && jobs[start].row.k_val == job.row.k_val;
        if rows > 0 && !fits {
            calls.push(&jobs[start..i]);
            start = i;
            widest = job.row.tokens();
        } else {
            widest = tokens;
        }
    }
    if start < jobs.len() {
        calls.push(&jobs[start..]);
    }
    calls
}

#[cfg(test)]
mod tests {
    use super::{
        AcceleratorKind, BatchedNet4, GraphPrecision, HardwareConfig, Job, MIGRAPHX_LIMITS, Path,
        StepRow, calls, mpsc,
    };
    use crate::netplay4::CatalogPolicy4;

    #[test]
    fn migraphx_refuses_dynamic_sessions_and_unsupported_depths_before_loading() {
        let hw = HardwareConfig {
            accelerator: AcceleratorKind::MiGraphX,
            precision: GraphPrecision::Fp32,
            graceful_cpu_fallback: false,
            ..HardwareConfig::default()
        };
        let model = Path::new("unused");
        let catalog = CatalogPolicy4::Exact;
        let rejected = BatchedNet4::load_with_hardware(model, MIGRAPHX_LIMITS, catalog, &hw, 1);
        assert!(
            rejected
                .err()
                .unwrap()
                .to_string()
                .contains("fixed input shapes")
        );
        for depth in [0, 2, 3, 5, 7] {
            let rejected = BatchedNet4::load_migraphx_g3(model, catalog, &hw, depth);
            assert!(
                rejected
                    .err()
                    .unwrap()
                    .to_string()
                    .contains("--thinking-steps 11")
            );
        }
    }

    #[test]
    fn simultaneous_migraphx_games_are_always_separate_calls() {
        let jobs = std::array::from_fn::<_, 6, _>(|_| Job {
            row: StepRow::default(),
            reply: mpsc::sync_channel(1).0,
        });
        let split = calls(&jobs, MIGRAPHX_LIMITS);
        assert_eq!(split.len(), jobs.len());
        for (one, job) in split.iter().zip(&jobs) {
            assert_eq!(one.len(), 1);
            assert!(std::ptr::eq(&one[0], job));
        }
    }
}
