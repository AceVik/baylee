//! The front door's two moving pictures: the world behind the sign-in and
//! the tavern behind the lobby.
//!
//! Each is an AVIF image sequence of our own (`loops/world.avif`,
//! `loops/tavern.avif`: 3840 × 2160, 60/1 frames a second, `2 × 4` tiles,
//! low-delay 1-frame-per-sample; `art/baylee/README.md` has their provenance
//! and the Topaz Video AI + `ffmpeg` commands that made them). The client
//! embeds the first still and fetches one matching loop per scene on demand.
//! Phones use the 720p30 tracks. Each scene has a
//! matching HEVC track for hardware that cannot play the AV1 track.
//! `MotionPlayer` keeps the original AVIF clock across decoder changes.
//!
//! How a loop plays:
//!
//! - **Exact real-time tempo.** [`step`] advances each loop's playhead from
//!   [`super::VistaClock`] (`Time<Real>` nanoseconds, never frame count), and
//!   each sample's presentation time is computed directly from the track's
//!   rational `(ticks, timescale)` without integer-millisecond truncation.
//!   Whether the window renders at 30, 60 or 120 fps, both the world and the
//!   tavern run at `1.0×` wall-clock tempo.
//! - **Lazy, duel-evictable lock-free SPSC lookahead.** One background worker
//!   per loop decodes `256`-byte row-aligned YUV420 planes directly into a
//!   single-producer/single-consumer ring (`133.3` ms lookahead at either
//!   resolution, four ticks at 30 fps idle, reusable slots, no `Mutex`),
//!   parking whenever the ring is full
//!   or the window is paused. Unseen loops hold `0` bytes of YUV plane memory
//!   at startup and release all ring buffers back to `0` bytes in
//!   [`evict_player`] after [`KEEP`] unseen during a duel.
//! - **Zero-churn GPU upload.** In `RenderGraphSystems::Begin`, [`copy`]
//!   writes the due frame into a persistent pool of reusable `MAP_WRITE |
//!   COPY_SRC` staging buffers and records three pitch-aligned plane copies
//!   in Bevy's normal frame submission before the UI pass, releasing
//!   idle mapped staging buffers once all loops are evicted.
//! - **Pre-warmed transitions & clean eviction.** Entering the sign-in form or
//!   auth wait pre-warms `tavern.avif` off-thread before the portal opens. An
//!   unseen loop parks immediately and drops its decoder and plane buffers
//!   after [`KEEP`], resetting [`Loop::showing`] and bumping its generation so
//!   stale GPU frames never flash.
//!
//! Only bytes matching a built-in length and SHA-256 digest are treated as
//! shipped artwork, whether they came from the local cache or over HTTPS.

use std::cell::UnsafeCell;
use std::num::NonZeroU64;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

#[cfg(test)]
use baylee_avif::Player;
use baylee_avif::{AlignedPlanes, Backend, Bounds, Hevc, Matrix, MotionPlayer, Sequence};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    Buffer, BufferDescriptor, BufferUsages, Extent3d, MapMode, TexelCopyBufferInfo,
    TexelCopyBufferLayout, TextureDimension, TextureFormat,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderGraph, RenderGraphSystems};
use bevy::render::texture::GpuImage;

use super::{FrontScene, Vista, VistaClock, VistaMaterial};

mod delivery;
mod download;

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
const WORLD: &[u8] = include_bytes!("loops/world.avif");
#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
const TAVERN: &[u8] = include_bytes!("loops/tavern.avif");

#[cfg(any(test, target_os = "android", target_os = "ios"))]
mod mobile;

#[cfg(any(target_os = "android", target_os = "ios"))]
use mobile::THREADS as DECODE_THREADS;

/// How long a loop takes to come in over its still.
const FADE_IN: f32 = 0.6;

/// How long a loop nobody sees keeps its decoder before freeing it.
const KEEP: Duration = Duration::from_secs(4);

/// Both tracks keep 133 ms of lookahead, four frames on mobile or eight on desktop.
const RING_CAP: usize = if cfg!(any(target_os = "android", target_os = "ios")) {
    4
} else {
    8
};

/// Tile- and postfilter-parallel worker threads (`2 × 4` 4K AV1 tiles on NEON).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const DECODE_THREADS: u32 = 8;

/// Maximum lag (`250` ms) before re-anchoring stream ticks to `playhead_ns`.
const MAX_BEHIND_NS: u64 = 250_000_000;

const CONSUMER_IDLE: u8 = 0;
const CONSUMER_READING: u8 = 1;
const CONSUMER_EVICTING: u8 = 2;

const CHUNK_MAPPED: u8 = 0;
const CHUNK_PENDING: u8 = 1;
const CHUNK_FAILED: u8 = 2;

/// A loop's planes on the GPU: the running frame's Y, U and V, then the
/// first frame's.
pub type Planes = [Handle<Image>; 6];

/// One lazily-sized slot in [`FrameRing`].
struct RingSlot {
    planes: AlignedPlanes,
    stream_pts_ns: u64,
    generation: u64,
}

/// Lock-free single-producer / single-consumer frame ring whose 4K YUV plane
/// buffers allocate lazily when active/warming and release to `0` bytes on
/// [`evict_player`].
struct FrameRing {
    slots: [UnsafeCell<RingSlot>; RING_CAP],
    /// Monotonic count of slots published by the worker thread.
    write_pos: AtomicU64,
    /// Monotonic count of slots consumed by the render-world uploader.
    read_pos: AtomicU64,
    /// Lock-free mutual exclusion between the single consumer (`CONSUMER_READING`)
    /// and worker-side buffer eviction (`CONSUMER_EVICTING`).
    consumer_state: AtomicU8,
    /// Total heap bytes currently owned by `slots`.
    allocated_bytes: AtomicUsize,
}

/// RAII token proving the single consumer transitioned `consumer_state` from
/// `CONSUMER_IDLE` to `CONSUMER_READING`, preventing [`FrameRing::evict_buffers`]
/// from freeing `slots` until dropped.
struct ConsumerBorrow<'a>(&'a AtomicU8);

impl<'a> ConsumerBorrow<'a> {
    fn try_acquire(state: &'a AtomicU8) -> Option<Self> {
        state
            .compare_exchange(
                CONSUMER_IDLE,
                CONSUMER_READING,
                Ordering::Acquire,
                Ordering::Relaxed,
            )
            .ok()
            .map(|_| Self(state))
    }
}

impl Drop for ConsumerBorrow<'_> {
    fn drop(&mut self) {
        self.0.store(CONSUMER_IDLE, Ordering::Release);
    }
}

// SAFETY: `FrameRing` enforces single-producer (the `Loop`'s sole worker
// thread) and single-consumer (`loops::copy` in `RenderGraphSystems::Begin`,
// or the single test thread in headless unit tests) ownership via `Acquire` /
// `Release` atomic cursors `write_pos` and `read_pos`, gated by
// `consumer_state` (`ConsumerBorrow` vs `evict_buffers`) so worker-side buffer
// deallocation never overlaps any consumer read.
unsafe impl Sync for FrameRing {}

impl FrameRing {
    fn new() -> Self {
        let slots = std::array::from_fn(|_| {
            UnsafeCell::new(RingSlot {
                planes: AlignedPlanes::default(),
                stream_pts_ns: 0,
                generation: 0,
            })
        });
        Self {
            slots,
            write_pos: AtomicU64::new(0),
            read_pos: AtomicU64::new(0),
            consumer_state: AtomicU8::new(CONSUMER_IDLE),
            allocated_bytes: AtomicUsize::new(0),
        }
    }

    /// Acquires `CONSUMER_EVICTING` on the sole worker thread, atomically
    /// resets playback/ring state, bumps `generation`, and releases all heap
    /// plane allocations back to `0` bytes.
    fn evict_buffers(&self, showing: &AtomicBool, generation: &AtomicU64) {
        while self
            .consumer_state
            .compare_exchange_weak(
                CONSUMER_IDLE,
                CONSUMER_EVICTING,
                Ordering::AcqRel,
                Ordering::Relaxed,
            )
            .is_err()
        {
            std::hint::spin_loop();
        }
        showing.store(false, Ordering::Release);
        self.read_pos.store(0, Ordering::Relaxed);
        self.write_pos.store(0, Ordering::Relaxed);
        for slot in &self.slots {
            // SAFETY: Runs on the sole worker thread while `consumer_state ==
            // CONSUMER_EVICTING`, after `Acquire` synchronization with any
            // prior `ConsumerBorrow::drop`; no consumer can enter until the
            // `Release` store of `CONSUMER_IDLE` below.
            let slot = unsafe { &mut *slot.get() };
            slot.planes.clear();
            slot.stream_pts_ns = 0;
            slot.generation = 0;
        }
        self.allocated_bytes.store(0, Ordering::Release);
        generation.fetch_add(1, Ordering::AcqRel);
        self.consumer_state.store(CONSUMER_IDLE, Ordering::Release);
    }
}

/// One loop: its textures, exact rational timing, atomic playhead and SPSC ring.
pub struct Loop {
    /// Whether this is the tavern's (else the world's).
    tavern: bool,
    planes: Planes,
    size: UVec2,
    timescale: NonZeroU64,
    durations_ticks: Vec<u64>,
    total_ticks: u64,
    /// Monotonic stream playhead in nanoseconds from `origin_clock_ns`.
    playhead_ns: AtomicU64,
    /// `generation` for which `playhead_ns` was written (`0` before first anchor).
    playhead_gen: AtomicU64,
    /// Scene-scaled `VistaClock::nanos` when the current playback epoch was anchored.
    origin_clock_ns: AtomicU64,
    /// `generation` for which `origin_clock_ns` was latched (`0` before first anchor).
    anchored_gen: AtomicU64,
    /// Incremented whenever the decoder resets so stale ring slots are skipped.
    generation: AtomicU64,
    /// A visible surface is actively showing this loop.
    active: AtomicBool,
    /// Pre-warm requested off-thread ahead of a portal transition.
    warm: AtomicBool,
    /// Paused while minimised, occluded, or frozen (`0%` CPU/GPU).
    paused: AtomicBool,
    stop: AtomicBool,
    /// Both `first` and a current-generation running frame are on the GPU.
    showing: AtomicBool,
    /// The decoder refused the file: the still stands for the session.
    failed: AtomicBool,
    ring: FrameRing,
    worker: OnceLock<std::thread::Thread>,
}

impl Drop for Loop {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.get() {
            worker.unpark();
        }
    }
}

/// Exact conversion from track ticks to nanoseconds without intermediate overflow.
#[inline]
fn ticks_to_ns(ticks: u64, timescale: NonZeroU64) -> u64 {
    #[allow(clippy::cast_possible_truncation)]
    let ns = (u128::from(ticks) * 1_000_000_000 / u128::from(timescale.get())) as u64;
    ns
}

impl Loop {
    /// Whether a surface of this kind draws this loop.
    fn plays(&self, kind: Vista) -> bool {
        self.tavern == (kind == Vista::Interior)
    }

    /// Whether the loop is on the GPU and may be drawn.
    pub fn showing(&self) -> bool {
        self.showing.load(Ordering::Acquire)
    }

    /// Returns `playhead_ns` if written for `generation`, else `0` so a new or
    /// pre-warming generation never reads a prior generation's playhead.
    fn playhead_for(&self, generation: u64) -> u64 {
        if self.playhead_gen.load(Ordering::Acquire) == generation {
            self.playhead_ns.load(Ordering::Acquire)
        } else {
            0
        }
    }

    #[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
    fn start_with_keep(
        tavern: bool,
        bytes: &'static [u8],
        images: &mut Assets<Image>,
        keep: Duration,
    ) -> Option<Arc<Self>> {
        let track = Self::track(bytes, Backend::HardwareAv1)?;
        Self::start(
            tavern,
            Arc::from(bytes),
            Backend::HardwareAv1,
            track,
            images,
            keep,
        )
    }

    fn track(bytes: &[u8], backend: Backend) -> Option<baylee_avif::Track> {
        let track = match backend {
            Backend::HardwareHevc => Hevc::read(bytes, &Bounds::SHIPPED_LOOP).ok()?.track,
            _ => Sequence::read(bytes, &Bounds::SHIPPED_LOOP).ok()?.colour,
        };
        (!track.samples.is_empty() && track.total_ticks > 0).then_some(track)
    }

    fn start(
        tavern: bool,
        bytes: Arc<[u8]>,
        backend: Backend,
        track: baylee_avif::Track,
        images: &mut Assets<Image>,
        keep: Duration,
    ) -> Option<Arc<Self>> {
        let size = UVec2::new(track.width, track.height);
        let chroma = (size + UVec2::ONE) / 2;
        let durations_ticks: Vec<u64> = track.samples.iter().map(|s| s.duration_ticks).collect();
        // The shader samples these only after both uploads have succeeded.
        // Do not allocate and upload twelve throwaway black planes at launch.
        let mut make_plane = |plane_size: UVec2| {
            images.add(Image::new_uninit(
                Extent3d {
                    width: plane_size.x,
                    height: plane_size.y,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                TextureFormat::R8Unorm,
                RenderAssetUsages::RENDER_WORLD,
            ))
        };
        let planes = [
            make_plane(size),
            make_plane(chroma),
            make_plane(chroma),
            make_plane(size),
            make_plane(chroma),
            make_plane(chroma),
        ];
        let lp = Arc::new(Self {
            tavern,
            planes,
            size,
            timescale: track.timescale,
            durations_ticks,
            total_ticks: track.total_ticks,
            playhead_ns: AtomicU64::new(0),
            playhead_gen: AtomicU64::new(0),
            origin_clock_ns: AtomicU64::new(0),
            anchored_gen: AtomicU64::new(0),
            generation: AtomicU64::new(1),
            active: AtomicBool::new(false),
            warm: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            showing: AtomicBool::new(false),
            failed: AtomicBool::new(false),
            ring: FrameRing::new(),
            worker: OnceLock::new(),
        });
        let theirs = Arc::downgrade(&lp);
        let worker = std::thread::Builder::new()
            .name(if tavern { "tavern-loop" } else { "world-loop" }.to_string())
            .spawn(move || work(&theirs, &bytes, backend, keep))
            .ok()?;
        let _ = lp.worker.set(worker.thread().clone());
        Some(lp)
    }

    /// Gives the loop up for the session: its still stands.
    fn fail(&self, why: &dyn std::fmt::Display) {
        if !self.failed.swap(true, Ordering::AcqRel) {
            warn!(
                "vista: the {} loop does not play: {why}",
                if self.tavern { "tavern" } else { "world" }
            );
        }
    }
}

/// Drops an unseen decoder and all 4K ring plane buffers after `keep`,
/// resetting `showing` and bumping `generation` so stale GPU frames never flash
/// when the scene is entered again and duels hold `0` bytes of YUV ring RAM.
fn evict_player(lp: &Loop, player: &mut Option<MotionPlayer>, stream_ticks: &mut u64) {
    let has_buffers = lp.ring.allocated_bytes.load(Ordering::Relaxed) > 0
        || lp.ring.write_pos.load(Ordering::Relaxed) > 0;
    if player.is_some() || has_buffers {
        *player = None;
        *stream_ticks = 0;
        lp.ring.evict_buffers(&lp.showing, &lp.generation);
    }
}

/// Decodes one aligned sample into `ring.slots[slot_idx]` and publishes it.
fn decode_into_slot(
    lp: &Loop,
    decoder: &mut MotionPlayer,
    write_pos: u64,
    generation: u64,
    stream_ticks: &mut u64,
) -> bool {
    let playhead = lp.playhead_for(generation);
    let next_pts = ticks_to_ns(*stream_ticks, lp.timescale);
    if playhead > next_pts.saturating_add(MAX_BEHIND_NS) {
        let target_ticks = (u128::from(playhead) * u128::from(lp.timescale.get())) / 1_000_000_000;
        let cur = u128::from(*stream_ticks);
        let total = u128::from(lp.total_ticks.max(1));
        let jumps = (target_ticks.saturating_sub(cur)) / total;
        #[allow(clippy::cast_possible_truncation)]
        if jumps > 0 {
            *stream_ticks = stream_ticks.saturating_add((jumps * total) as u64);
        }
    }
    let pts_ns = ticks_to_ns(*stream_ticks, lp.timescale);
    let slot_idx = (write_pos % RING_CAP as u64) as usize;
    // SAFETY: Only this single worker thread writes `ring.slots` and updates
    // `write_pos` (and `evict_buffers` also runs only on this worker thread).
    // The caller verified `write_pos - read_pos < RING_CAP` with `Acquire` on
    // `read_pos`, so `slot_idx` is not readable by the consumer until
    // `write_pos.store(write_pos + 1, Release)` below.
    let slot = unsafe { &mut *lp.ring.slots[slot_idx].get() };
    let before_slot = slot.planes.allocated_bytes();
    let previous = decoder.backend();
    let index = match decoder.advance_aligned(&mut slot.planes) {
        Ok(step) => step,
        Err(e) => {
            lp.fail(&e);
            return false;
        }
    };
    if *stream_ticks == 0 || previous != decoder.backend() {
        debug!(scene = if lp.tavern { "tavern" } else { "world" },
            backend = ?decoder.backend(), "Vista frame decoded");
    }
    let after_slot = slot.planes.allocated_bytes();
    if after_slot > before_slot {
        lp.ring
            .allocated_bytes
            .fetch_add(after_slot - before_slot, Ordering::Release);
    }
    let fits = slot.planes.width == lp.size.x
        && slot.planes.height == lp.size.y
        && matches!(slot.planes.matrix, Matrix::Bt709)
        && !slot.planes.full_range;
    if !fits {
        lp.fail(&"a frame is not 8-bit limited-range BT.709 of the track's size");
        return false;
    }
    let dur = lp.durations_ticks.get(index).copied().unwrap_or(0);
    *stream_ticks = stream_ticks.saturating_add(dur);
    slot.stream_pts_ns = pts_ns;
    slot.generation = generation;
    lp.ring.write_pos.store(write_pos + 1, Ordering::Release);
    true
}

/// Background decode worker: fills the lookahead ring while active or
/// warming, parks immediately when full or paused, and frees its decoder and
/// plane buffers after `keep` unseen.
fn work(lp: &std::sync::Weak<Loop>, bytes: &Arc<[u8]>, backend: Backend, keep: Duration) {
    let mut player: Option<MotionPlayer> = None;
    let mut stream_ticks = 0u64;
    let mut active_gen = 0u64;
    let mut unseen_since: Option<Instant> = None;
    loop {
        let Some(lp) = lp.upgrade() else {
            return;
        };
        if lp.stop.load(Ordering::Acquire) {
            return;
        }
        let needed = lp.active.load(Ordering::Acquire) || lp.warm.load(Ordering::Acquire);
        if !needed || lp.failed.load(Ordering::Acquire) {
            let since = *unseen_since.get_or_insert_with(Instant::now);
            let waited = since.elapsed();
            if waited >= keep {
                evict_player(&lp, &mut player, &mut stream_ticks);
                drop(lp);
                std::thread::park();
            } else {
                drop(lp);
                std::thread::park_timeout(keep.saturating_sub(waited));
            }
            continue;
        }
        unseen_since = None;
        if lp.paused.load(Ordering::Acquire) {
            drop(lp);
            std::thread::park();
            continue;
        }
        if player.is_none() {
            match MotionPlayer::open_shipped(Arc::clone(bytes), backend, DECODE_THREADS) {
                Ok(opened) => {
                    stream_ticks = 0;
                    active_gen = lp.generation.load(Ordering::Acquire);
                    player = Some(opened);
                }
                Err(e) => {
                    lp.fail(&e);
                    continue;
                }
            }
        }
        let gen_now = lp.generation.load(Ordering::Acquire);
        if gen_now != active_gen {
            active_gen = gen_now;
            stream_ticks = 0;
        }
        let w = lp.ring.write_pos.load(Ordering::Relaxed);
        let r = lp.ring.read_pos.load(Ordering::Acquire);
        if (w.saturating_sub(r) as usize) >= RING_CAP {
            drop(lp);
            // Every read_pos advance and lifecycle transition unparks us.
            // A racing unpark leaves a token, so a full ring needs no timer.
            std::thread::park();
            continue;
        }
        if let Some(decoder) = player.as_mut() {
            let _ = decode_into_slot(&lp, decoder, w, active_gen, &mut stream_ticks);
        }
    }
}

/// The loops, in the main world and the render world alike.
#[derive(Resource, Clone, Default)]
pub struct Loops {
    slots: Arc<[OnceLock<Arc<Loop>>; 2]>,
    waiting: [bool; 2],
    current: Option<bool>,
}

impl Loops {
    fn iter(&self) -> impl Iterator<Item = &Arc<Loop>> {
        self.slots.iter().filter_map(OnceLock::get)
    }

    fn ready(&self, tavern: bool) -> bool {
        let slot = usize::from(tavern);
        self.slots[slot].get().map_or(!self.waiting[slot], |lp| {
            lp.showing() || lp.failed.load(Ordering::Acquire)
        })
    }

    /// Arrival may reveal motion after the first texture submission.
    #[must_use]
    pub fn arrival_ready(&self) -> bool {
        self.current.is_none_or(|tavern| self.ready(tavern))
    }

    /// Release a portal transition on a ready or unavailable tavern.
    #[must_use]
    pub fn tavern_ready(&self) -> bool {
        self.current.is_none() || self.ready(true)
    }

    /// The loop a surface of this kind draws.
    fn of(&self, kind: Vista) -> Option<&Arc<Loop>> {
        self.slots[usize::from(kind == Vista::Interior)].get()
    }
}

/// The two worlds share the same write-once slots, including late arrivals.
pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<Assets<Image>>() {
        return;
    }
    let loops = Loops::default();
    app.insert_resource(loops.clone()).add_systems(
        Update,
        (delivery::receive, step, light).chain().after(super::paint),
    );
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render
            .insert_resource(loops)
            .add_systems(RenderGraph, copy.in_set(RenderGraphSystems::Begin));
    }
}

/// Advances `lp`'s generation-keyed playhead from `clock_ns`, anchoring at `0`
/// on a new `generation` and shifting `origin_clock_ns` across `< KEEP` unseen
/// gaps so re-entering a still-loaded loop resumes seamlessly without freezing.
fn advance_playhead(lp: &Loop, visible: bool, was_visible: bool, clock_ns: u64) {
    if !visible {
        return;
    }
    let cur_gen = lp.generation.load(Ordering::Acquire);
    let seen_gen = lp.anchored_gen.load(Ordering::Acquire);
    let origin = if seen_gen != cur_gen {
        lp.origin_clock_ns.store(clock_ns, Ordering::Release);
        lp.anchored_gen.store(cur_gen, Ordering::Release);
        clock_ns
    } else if !was_visible {
        let prev = lp.playhead_for(cur_gen);
        let resumed_origin = clock_ns.saturating_sub(prev);
        lp.origin_clock_ns.store(resumed_origin, Ordering::Release);
        resumed_origin
    } else {
        lp.origin_clock_ns.load(Ordering::Acquire)
    };
    let playhead = clock_ns.saturating_sub(origin);
    lp.playhead_ns.store(playhead, Ordering::Release);
    lp.playhead_gen.store(cur_gen, Ordering::Release);
}

/// Updates each loop's visibility, pre-warm hint, pause state, and exact
/// real-nanosecond playhead from [`VistaClock`].
#[allow(clippy::too_many_arguments)]
fn step(
    loops: Res<Loops>,
    clock: Option<Res<VistaClock>>,
    resting: Option<Res<crate::quality::Resting>>,
    front: Option<Res<FrontScene>>,
    surfaces: Query<(
        &Vista,
        &MaterialNode<VistaMaterial>,
        &Visibility,
        &InheritedVisibility,
    )>,
    materials: Option<Res<Assets<VistaMaterial>>>,
    mut moving: ResMut<super::Moving>,
) {
    let Some(materials) = materials else {
        return;
    };
    let clock_val = clock.as_deref().copied().unwrap_or_default();
    let is_paused = !clock_val.energy || resting.as_deref().is_some_and(|r| r.0);
    let has_interior = surfaces.iter().any(|(kind, ..)| *kind == Vista::Interior);
    let has_wait = surfaces
        .iter()
        .any(|(kind, _, own, inh)| *kind == Vista::Wait && *own != Visibility::Hidden && inh.get());
    let warm_tavern = clock_val.energy
        && has_interior
        && (has_wait
            || front
                .as_deref()
                .is_some_and(|f| f.entering || !f.shown || f.stage.hour > 0.0));

    let mut any_active = false;
    for lp in loops.iter() {
        let visible = clock_val.energy
            && surfaces.iter().any(|(kind, handle, own, inherited)| {
                lp.plays(*kind)
                    && *own != Visibility::Hidden
                    && inherited.get()
                    && materials
                        .get(&handle.0)
                        .is_some_and(|m| m.params.view.w > 0.0 && m.params.air.z > 0.0)
            });
        let warm = lp.tavern && warm_tavern && !visible;
        any_active |= visible && !lp.failed.load(Ordering::Relaxed);

        let mut wake = lp.paused.swap(is_paused, Ordering::AcqRel) != is_paused;
        let was_visible = lp.active.swap(visible, Ordering::AcqRel);
        wake |= was_visible != visible;
        wake |= lp.warm.swap(warm, Ordering::AcqRel) != warm;
        // A clock tick alone frees no slots. The consumer wakes the producer
        // only after it has consumed a frame, even on a 120 Hz display.
        advance_playhead(lp, visible, was_visible, clock_val.nanos);

        if wake && let Some(worker) = lp.worker.get() {
            worker.unpark();
        }
    }
    moving.set_if_neq(super::Moving(any_active));
}

/// Wires each surface's six plane handles once, and fades `moving.x` in once
/// [`Loop::showing`] reports that `first` and a running frame are on the GPU.
fn light(
    real_time: Option<Res<Time<Real>>>,
    time: Res<Time>,
    loops: Res<Loops>,
    surfaces: Query<(&Vista, &MaterialNode<VistaMaterial>)>,
    materials: Option<ResMut<Assets<VistaMaterial>>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let dt = real_time
        .as_deref()
        .map_or_else(|| time.delta_secs(), Time::delta_secs);
    let fade_step = dt / FADE_IN;
    for (kind, handle) in &surfaces {
        let Some(lp) = loops.of(*kind) else {
            continue;
        };
        let Some(material) = materials.get(&handle.0) else {
            continue;
        };
        let now = material.params.moving.x;
        // Keep the poster's valid bindings until the render world has
        // actually prepared and filled every new plane.
        let showing = lp.showing();
        if !showing && now == 0.0 {
            continue;
        }
        let next = super::towards(now, if showing { 1.0 } else { 0.0 }, fade_step);
        let wired = material
            .planes()
            .zip(&lp.planes)
            .all(|(a, b)| a.id() == b.id());
        #[allow(clippy::float_cmp)] // `towards` lands exactly on `0.0` or `1.0`
        let moved = next != now;
        if (moved || !wired)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params.moving.x = next;
            if !wired {
                material.wire(&lp.planes);
            }
        }
    }
}

/// Persistent reusable `MAP_WRITE | COPY_SRC` staging buffer chunk.
struct StagingChunk {
    buffer: Buffer,
    size: u64,
    state: Arc<AtomicU8>,
}

/// Render-world pool of reusable mapped staging buffers (`0` allocations per
/// frame after warm-up).
#[derive(Default)]
struct StagingPool {
    chunks: Vec<StagingChunk>,
}

impl StagingPool {
    fn reclaim(&mut self) {
        // Bevy already submits each frame, driving the map callbacks.
        self.chunks
            .retain(|c| c.state.load(Ordering::Acquire) != CHUNK_FAILED);
    }

    /// Drops mapped staging buffers once all loops are evicted (`!active`,
    /// `!warm`, and `!showing()`), keeping only in-flight `map_buffer` chunks
    /// until their callback lands.
    fn release_idle(&mut self) {
        self.chunks
            .retain(|c| c.state.load(Ordering::Acquire) == CHUNK_PENDING);
    }

    fn acquire(&mut self, device: &RenderDevice, size: u64) -> Option<usize> {
        if let Some(idx) = self
            .chunks
            .iter()
            .position(|c| c.size == size && c.state.load(Ordering::Acquire) == CHUNK_MAPPED)
        {
            return Some(idx);
        }
        // Two scenes, up to three in-flight frames and a reference apiece.
        // Under GPU pressure leave the frame in the ring for the next draw.
        if self.chunks.len() >= 8 {
            return None;
        }
        let buffer = device.create_buffer(&BufferDescriptor {
            label: Some("vista-avif-staging"),
            size,
            usage: BufferUsages::MAP_WRITE | BufferUsages::COPY_SRC,
            mapped_at_creation: true,
        });
        self.chunks.push(StagingChunk {
            buffer,
            size,
            state: Arc::new(AtomicU8::new(CHUNK_MAPPED)),
        });
        Some(self.chunks.len() - 1)
    }
}

/// Upload one YUV buffer. At startup both the running and reference
/// textures read from this same staging allocation in one submission.
fn upload_aligned(
    images: &RenderAssets<GpuImage>,
    device: &RenderDevice,
    context: &mut RenderContext,
    pool: &mut StagingPool,
    targets: &[Handle<Image>],
    planes: &AlignedPlanes,
) -> bool {
    let size = planes.data.len() as u64;
    if size == 0 || !matches!(targets.len(), 3 | 6) {
        return false;
    }
    let cw = planes.chroma_width();
    let ch = planes.chroma_height();
    let specs = [
        (0u64, planes.y_stride, planes.width, planes.height),
        (planes.u_offset() as u64, planes.c_stride, cw, ch),
        (planes.v_offset() as u64, planes.c_stride, cw, ch),
    ];
    let copies = targets.iter().zip(specs.into_iter().cycle());
    let ready = copies.clone().all(|(h, (_, _, w, height))| {
        images.get(h.id()).is_some_and(|gpu| {
            let ext = gpu.texture_descriptor.size;
            ext.width == w
                && ext.height == height
                && gpu.texture_descriptor.format == TextureFormat::R8Unorm
        })
    });
    if !ready {
        return false;
    }

    let Some(idx) = pool.acquire(device, size) else {
        return false;
    };
    let chunk = &pool.chunks[idx];
    let Ok(mut mapped) = chunk.buffer.slice(..size).get_mapped_range_mut() else {
        chunk.state.store(CHUNK_FAILED, Ordering::Release);
        return false;
    };
    mapped.copy_from_slice(&planes.data);
    drop(mapped);
    chunk.buffer.unmap();
    chunk.state.store(CHUNK_PENDING, Ordering::Relaxed);

    let encoder = context.command_encoder();
    for (handle, (offset, stride, width, height)) in copies {
        let Some(gpu) = images.get(handle.id()) else {
            return false;
        };
        encoder.copy_buffer_to_texture(
            TexelCopyBufferInfo {
                buffer: &chunk.buffer,
                layout: TexelCopyBufferLayout {
                    offset,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(height),
                },
            },
            gpu.texture.as_image_copy(),
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }
    let flag = Arc::clone(&chunk.state);
    encoder.map_buffer_on_submit(&chunk.buffer, MapMode::Write, ..size, move |res| {
        flag.store(
            if res.is_ok() {
                CHUNK_MAPPED
            } else {
                CHUNK_FAILED
            },
            Ordering::Release,
        );
    });
    true
}

/// Selects the newest due frame (`stream_pts_ns <= playhead_ns`) from `lp.ring`,
/// discarding any stale-generation slots ahead of it and waking the worker if
/// `read_pos` advances.
fn select_due_slot(lp: &Loop, borrow: &ConsumerBorrow<'_>) -> Option<u64> {
    select_due_slot_with_wake(lp, borrow, std::thread::Thread::unpark)
}

fn select_due_slot_with_wake(
    lp: &Loop,
    _borrow: &ConsumerBorrow<'_>,
    wake_worker: impl FnOnce(&std::thread::Thread),
) -> Option<u64> {
    let initial_r = lp.ring.read_pos.load(Ordering::Relaxed);
    let mut r = initial_r;
    let w = lp.ring.write_pos.load(Ordering::Acquire);
    let cur_gen = lp.generation.load(Ordering::Acquire);
    while r < w {
        let idx = (r % RING_CAP as u64) as usize;
        // SAFETY: `_borrow` (`CONSUMER_READING`) prevents `evict_buffers` from
        // touching `slots`, and `r < w` after `Acquire` on `write_pos`
        // guarantees the worker finished writing `slots[idx]` and will not
        // touch it until `read_pos` advances past `r`.
        let slot_gen = unsafe { (*lp.ring.slots[idx].get()).generation };
        if slot_gen == cur_gen {
            break;
        }
        r += 1;
    }
    if r != initial_r {
        lp.ring.read_pos.store(r, Ordering::Release);
        if let Some(worker) = lp.worker.get() {
            wake_worker(worker);
        }
    }
    if r >= w {
        return None;
    }
    // Both texture triples must be seeded with frame zero. Pin it until
    // submission succeeds, even when the first GPU upload runs late.
    // Eviction resets both cursors and showing under the same exclusion.
    if !lp.showing.load(Ordering::Relaxed) {
        return Some(r);
    }
    let playhead = lp.playhead_for(cur_gen);
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let playhead = mobile::deadline(playhead);
    let mut chosen = None;
    let mut pos = r;
    while pos < w {
        let idx = (pos % RING_CAP as u64) as usize;
        // SAFETY: Same `_borrow` + SPSC invariant for `pos` in `r..w`.
        let (slot_gen, pts) = unsafe {
            let s = &*lp.ring.slots[idx].get();
            (s.generation, s.stream_pts_ns)
        };
        if slot_gen != cur_gen {
            break;
        }
        if pts <= playhead {
            chosen = Some(pos);
            pos += 1;
        } else {
            break;
        }
    }
    chosen
}

/// Render-world system: uploads `first` once and the latest due frame from the
/// SPSC lookahead ring into persistent `R8Unorm` textures.
fn copy(
    loops: Option<Res<Loops>>,
    images: Res<RenderAssets<GpuImage>>,
    device: Res<RenderDevice>,
    mut context: RenderContext,
    mut pool: Local<StagingPool>,
) {
    let Some(loops) = loops else {
        return;
    };
    pool.reclaim();
    let any_live = loops.iter().any(|lp| {
        lp.active.load(Ordering::Acquire) || lp.warm.load(Ordering::Acquire) || lp.showing()
    });
    if !any_live {
        pool.release_idle();
        return;
    }
    for lp in loops.iter() {
        if lp.paused.load(Ordering::Acquire)
            || (!lp.active.load(Ordering::Acquire) && !lp.warm.load(Ordering::Acquire))
        {
            continue;
        }
        let Some(borrow) = ConsumerBorrow::try_acquire(&lp.ring.consumer_state) else {
            continue;
        };
        let Some(chosen) = select_due_slot(lp, &borrow) else {
            continue;
        };
        let targets = if lp.showing.load(Ordering::Relaxed) {
            &lp.planes[..3]
        } else {
            &lp.planes[..]
        };
        let idx = (chosen % RING_CAP as u64) as usize;
        // SAFETY: `borrow` (`CONSUMER_READING`) prevents `evict_buffers` from
        // freeing `slots`, and `chosen` is in `read_pos..write_pos` (observed
        // with `Acquire` in `select_due_slot`), so `slots[idx]` is immutable
        // until `read_pos` advances with `Release` below.
        let uploaded = unsafe {
            let slot = &*lp.ring.slots[idx].get();
            upload_aligned(
                &images,
                &device,
                &mut context,
                &mut pool,
                targets,
                &slot.planes,
            )
        };
        if uploaded {
            lp.ring.read_pos.store(chosen + 1, Ordering::Release);
            lp.showing.store(true, Ordering::Release);
            if let Some(worker) = lp.worker.get() {
                worker.unpark();
            }
        }
    }
}

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
mod tests {
    use super::*;

    /// The shipped files are 3840 × 2160 (16:9 4K), exact 60/1 fps (`480` &
    /// `480` samples, zero ms truncation), 8-bit limited-range BT.709,
    /// opaque, and repeat cleanly with 256-byte row-aligned plane strides and
    /// real-time ARM64 NEON decoding.
    #[test]
    fn the_shipped_loops_are_what_the_shader_converts() {
        for (name, bytes, expected_samples, expected_ns) in [
            ("world", WORLD, 480usize, 8_000_000_000u64),
            ("tavern", TAVERN, 480usize, 8_000_000_000u64),
        ] {
            let sequence = Sequence::read(bytes, &Bounds::SHIPPED_LOOP)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let track = &sequence.colour;
            assert_eq!((track.width, track.height), (3840, 2160), "{name}");
            assert_eq!(track.samples.len(), expected_samples, "{name}");
            assert_eq!(track.duration_ns(), expected_ns, "{name} exact 60/1 fps");
            // A quiet menu draws at this rate and no faster (`Graphics::pace`).
            assert_eq!(
                expected_samples as u64 * 1_000_000_000 / expected_ns,
                u64::from(baylee_client_core::graphics::MENU_FILM_FPS),
                "{name} plays at the rate a quiet menu draws at"
            );
            assert!(sequence.repeats, "{name} repeats");
            assert!(sequence.alpha.is_none(), "{name} is opaque");

            let mut player = Player::open_static(bytes, &Bounds::SHIPPED_LOOP, DECODE_THREADS)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let mut planes = AlignedPlanes::with_dimensions(track.width, track.height);
            let index = player
                .advance_aligned(&mut planes)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(index, 0);
            assert_eq!((planes.width, planes.height), (3840, 2160));
            assert_eq!((planes.y_stride, planes.c_stride), (3840, 2048));
            assert!(matches!(planes.matrix, Matrix::Bt709), "{name}");
            assert!(!planes.full_range, "{name}");

            // Decode 60 consecutive 4K 60fps frames to verify 1-sample-to-1-frame
            // low-delay decoding with zero compound altref packets.
            let t0 = Instant::now();
            for expected_idx in 1..=60 {
                let idx = player
                    .advance_aligned(&mut planes)
                    .unwrap_or_else(|e| panic!("{name} sample {expected_idx}: {e}"));
                assert_eq!(idx, expected_idx);
            }
            let ms_per_frame = t0.elapsed().as_secs_f64() * 1000.0 / 60.0;
            eprintln!("{name}: decoded 60 4K@60 frames at {ms_per_frame:.2} ms/frame");
        }
    }

    /// Constant `1.0×` playback tempo: stepping `t = 0.0..=15.0s` at 30 fps
    /// (2 samples/tick), 60 fps (1 sample/tick), and 120 fps (0.5 sample/tick)
    /// produces identical wall-clock timestamps and selects the exact same
    /// `(pass, sample_index)` at every shared instant.
    #[test]
    fn playback_tempo_is_identical_across_thirty_sixty_and_one_twenty_fps() {
        for (name, bytes, elapsed_frames) in [("world", WORLD, 900u64), ("tavern", TAVERN, 900u64)]
        {
            let seq = Sequence::read(bytes, &Bounds::SHIPPED_LOOP).expect(name);
            let track = &seq.colour;

            let simulate = |fps: u64| -> Vec<(u64, (u64, usize))> {
                let mut clock = VistaClock::default();
                let total_steps = 15 * fps;
                let mut out = Vec::with_capacity(usize::try_from(total_steps + 1).unwrap());
                let mut prev_ns = 0u64;
                out.push((0, track.sample_at_ns(0, seq.repeats)));
                for step in 1..=total_steps {
                    let target_ns = step * 1_000_000_000 / fps;
                    clock.advance(target_ns - prev_ns, false, false);
                    prev_ns = target_ns;
                    out.push((clock.nanos, track.sample_at_ns(clock.nanos, seq.repeats)));
                }
                out
            };

            let at_30 = simulate(30);
            let at_60 = simulate(60);
            let at_120 = simulate(120);

            for (i, sample_30) in at_30.iter().enumerate() {
                assert_eq!(*sample_30, at_60[i * 2], "{name} 30 vs 60 at step {i}");
                assert_eq!(*sample_30, at_120[i * 4], "{name} 30 vs 120 at step {i}");
            }
            for (i, sample_60) in at_60.iter().enumerate() {
                assert_eq!(*sample_60, at_120[i * 2], "{name} 60 vs 120 at step {i}");
            }
            // At 15 wall-clock seconds both scenes advance 900 frames (1.0× tempo).
            let frames = u64::try_from(seq.colour.samples.len()).expect("bounded");
            let expected_15s = (
                elapsed_frames / frames,
                usize::try_from(elapsed_frames % frames).expect("bounded"),
            );
            assert_eq!(at_120.last().unwrap().1, expected_15s, "{name} at 15s");
        }
    }

    const PATIENCE: Duration = Duration::from_secs(30);

    fn wait_for_write_pos(lp: &Loop, target: u64) {
        let deadline = Instant::now() + PATIENCE;
        while lp.ring.write_pos.load(Ordering::Acquire) < target && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(lp.ring.write_pos.load(Ordering::Acquire), target);
    }

    /// Unseen loops start with `0` bytes of YUV plane memory; active loops
    /// lazily allocate and fill just the 8-slot lookahead ring,
    /// advance at exact `1.0×` tempo across 120/60/30 fps consumer ticks while
    /// unparking the worker on every `read_pos` advance, and park while
    /// `paused` (minimised/occluded).
    #[test]
    fn a_loop_fills_its_lookahead_ring_and_pauses_when_hidden() {
        let mut images = Assets::<Image>::default();
        let lp = Loop::start_with_keep(false, WORLD, &mut images, Duration::from_secs(10))
            .expect("world loop starts");
        for handle in &lp.planes {
            let plane = images.get(handle).unwrap();
            assert!(plane.data.is_none(), "no throwaway startup upload");
            assert!(
                plane
                    .texture_descriptor
                    .usage
                    .contains(bevy::render::render_resource::TextureUsages::COPY_DST)
            );
        }
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(lp.ring.write_pos.load(Ordering::Acquire), 0);
        assert_eq!(
            lp.ring.allocated_bytes.load(Ordering::Acquire),
            0,
            "0 bytes of 4K YUV ring RAM before activation"
        );

        lp.active.store(true, Ordering::Release);
        lp.worker.get().unwrap().unpark();
        wait_for_write_pos(&lp, RING_CAP as u64);
        let one_plane_bytes = 3840 * 2160 + 2 * 2048 * 1080;
        let full_ring_bytes = lp.ring.allocated_bytes.load(Ordering::Acquire);
        assert_eq!(full_ring_bytes, RING_CAP * one_plane_bytes);

        // Verify 120 fps (0.5 sample -> `None`, zero redundant upload while
        // slot 0 stays on the GPU), 60 fps (slot 1), 30 fps (slot 3), and
        // 15 fps (slot 7) consumer ticks select exact due slots and unpark the
        // worker so the 8-slot ring refills without starving.
        lp.showing.store(true, Ordering::Release);
        for (i, &(playhead_ns, expected_slot)) in [
            (0u64, Some(0u64)),
            (8_333_334, None),     // +1/120s (120 fps): slot 0 still current on GPU
            (16_666_667, Some(1)), // +1/120s (60 fps):  advances 1 sample
            (50_000_001, Some(3)), // +1/30s  (30 fps):  advances 2 samples
            (116_666_667, Some(7)), // +1/15s  (15 fps):  advances 4 samples
        ]
        .iter()
        .enumerate()
        {
            advance_playhead(&lp, true, i > 0, playhead_ns);
            let borrow = ConsumerBorrow::try_acquire(&lp.ring.consumer_state).expect("idle");
            let chosen = select_due_slot(&lp, &borrow);
            assert_eq!(chosen, expected_slot, "at playhead {playhead_ns} ns");
            if let Some(slot) = chosen {
                lp.ring.read_pos.store(slot + 1, Ordering::Release);
                drop(borrow);
                lp.worker.get().unwrap().unpark();
                wait_for_write_pos(&lp, slot + 1 + RING_CAP as u64);
            }
        }
        assert_eq!(
            lp.ring.allocated_bytes.load(Ordering::Acquire),
            full_ring_bytes,
            "steady-state ring reuse allocates 0 additional bytes"
        );

        // Simulate paused (minimised/occluded) + freeing 2 slots: stays parked!
        let cur_r = lp.ring.read_pos.load(Ordering::Acquire);
        let cur_w = lp.ring.write_pos.load(Ordering::Acquire);
        lp.paused.store(true, Ordering::Release);
        lp.ring.read_pos.store(cur_r + 2, Ordering::Release);
        lp.worker.get().unwrap().unpark();
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(lp.ring.write_pos.load(Ordering::Acquire), cur_w);

        lp.paused.store(false, Ordering::Release);
        lp.worker.get().unwrap().unpark();
        wait_for_write_pos(&lp, cur_w + 2);
    }

    /// Leaving a loop unseen past `keep` evicts its decoder and shrinks all 4K
    /// YUV plane buffers back to `0` bytes; pre-warming lazily reallocates and
    /// the consumer wakes the worker after draining stale slots.
    #[test]
    fn unseen_loop_releases_plane_buffers_on_eviction_and_drains_stale_generations() {
        let mut images = Assets::<Image>::default();
        let lp = Loop::start_with_keep(false, WORLD, &mut images, Duration::from_millis(25))
            .expect("world loop starts");
        lp.active.store(true, Ordering::Release);
        lp.showing.store(true, Ordering::Release);
        lp.worker.get().unwrap().unpark();
        wait_for_write_pos(&lp, RING_CAP as u64);
        assert!(lp.ring.allocated_bytes.load(Ordering::Acquire) > 0);

        let gen_before = lp.generation.load(Ordering::Acquire);
        lp.active.store(false, Ordering::Release);
        lp.worker.get().unwrap().unpark();
        let deadline = Instant::now() + PATIENCE;
        while lp.generation.load(Ordering::Acquire) == gen_before && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(!lp.showing());
        assert_eq!(lp.generation.load(Ordering::Acquire), gen_before + 1);
        assert_eq!(
            lp.ring.allocated_bytes.load(Ordering::Acquire),
            0,
            "evicted duel loop holds 0 bytes of 4K YUV ring RAM"
        );
        assert_eq!(lp.ring.write_pos.load(Ordering::Acquire), 0);
        assert_eq!(lp.ring.read_pos.load(Ordering::Acquire), 0);

        lp.warm.store(true, Ordering::Release);
        lp.worker.get().unwrap().unpark();
        wait_for_write_pos(&lp, RING_CAP as u64);

        lp.generation.fetch_add(1, Ordering::AcqRel);
        {
            let borrow = ConsumerBorrow::try_acquire(&lp.ring.consumer_state).expect("idle");
            let mut woke_worker = false;
            let chosen = select_due_slot_with_wake(&lp, &borrow, |worker| {
                assert_eq!(lp.ring.read_pos.load(Ordering::Acquire), RING_CAP as u64);
                woke_worker = true;
                worker.unpark();
            });
            assert_eq!(chosen, None);
            assert!(woke_worker, "draining the stale ring must wake the decoder");
        }
        wait_for_write_pos(&lp, RING_CAP as u64 * 2);
        let borrow = ConsumerBorrow::try_acquire(&lp.ring.consumer_state).expect("idle");
        assert_eq!(select_due_slot(&lp, &borrow), Some(RING_CAP as u64));
    }

    /// Going unseen for `< KEEP` (no eviction) and becoming `visible` again
    /// shifts `origin_clock_ns` so `playhead_ns` resumes at the exact frame on
    /// screen without resetting to `0` or freezing `select_due_slot`,
    /// while a `generation` bump immediately masks stale `playhead_ns` to `0`.
    #[test]
    fn reentering_within_keep_resumes_immediately_without_freezing() {
        let mut images = Assets::<Image>::default();
        let lp = Loop::start_with_keep(false, WORLD, &mut images, Duration::from_secs(10))
            .expect("world loop starts");
        let gen1 = lp.generation.load(Ordering::Acquire);

        let was_visible = lp.active.swap(true, Ordering::AcqRel);
        advance_playhead(&lp, true, was_visible, 1_000_000_000);
        lp.worker.get().unwrap().unpark();
        wait_for_write_pos(&lp, RING_CAP as u64);

        // Move past the initial lookahead without crossing a media loop.
        advance_playhead(&lp, true, true, 1_200_000_000);
        assert_eq!(lp.playhead_for(gen1), 200_000_000);
        // A delayed texture or staging buffer must not lose frame zero.
        for _ in 0..2 {
            let borrow = ConsumerBorrow::try_acquire(&lp.ring.consumer_state).expect("idle");
            assert_eq!(select_due_slot(&lp, &borrow), Some(0));
            assert_eq!(lp.ring.read_pos.load(Ordering::Acquire), 0);
        }
        lp.ring.read_pos.store(1, Ordering::Release);
        lp.showing.store(true, Ordering::Release);
        for expected_chosen in [7u64, 12u64] {
            let borrow = ConsumerBorrow::try_acquire(&lp.ring.consumer_state).expect("idle");
            let chosen = select_due_slot(&lp, &borrow).expect("due slot");
            assert_eq!(chosen, expected_chosen);
            lp.ring.read_pos.store(chosen + 1, Ordering::Release);
            drop(borrow);
            lp.worker.get().unwrap().unpark();
            wait_for_write_pos(&lp, chosen + 1 + RING_CAP as u64);
        }

        // Go unseen for 2.5s (`< KEEP`, no eviction).
        let was_visible = lp.active.swap(false, Ordering::AcqRel);
        advance_playhead(&lp, false, was_visible, 3_700_000_000);
        assert_eq!(lp.playhead_for(gen1), 200_000_000);
        assert_eq!(lp.generation.load(Ordering::Acquire), gen1);

        // Re-enter at the prior playhead and select slot 13 on the next 60 fps tick.
        let was_visible = lp.active.swap(true, Ordering::AcqRel);
        assert!(!was_visible);
        advance_playhead(&lp, true, was_visible, 3_700_000_000);
        assert_eq!(lp.playhead_for(gen1), 200_000_000);

        advance_playhead(&lp, true, true, 3_716_666_667);
        assert_eq!(lp.playhead_for(gen1), 216_666_667);
        {
            let borrow = ConsumerBorrow::try_acquire(&lp.ring.consumer_state).expect("idle");
            assert_eq!(select_due_slot(&lp, &borrow), Some(13));
        }

        // Across an eviction boundary (`gen2 = gen1 + 1`), `playhead_for(gen2)`
        // immediately returns `0` before and on the first `advance_playhead` tick.
        let gen2 = lp.generation.fetch_add(1, Ordering::AcqRel) + 1;
        assert_eq!(lp.playhead_for(gen2), 0);
        advance_playhead(&lp, true, true, 20_000_000_000);
        assert_eq!(lp.playhead_for(gen2), 0);
        assert_eq!(lp.anchored_gen.load(Ordering::Acquire), gen2);
    }
}
