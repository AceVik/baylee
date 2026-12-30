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
//! One player for every platform: which film is fetched and how it is
//! approved ([`delivery`], [`download`]), when it plays, its clock, its pause
//! and its fade are here. What decodes a film and puts its pictures into
//! textures is the platform's [`reel`]:
//!
//! | Reel | Decodes | Pictures arrive as |
//! | --- | --- | --- |
//! | `native.rs` | `baylee_avif::MotionPlayer` on a thread of its own | three planes, copied from staging buffers |
//! | `browser.rs` | the browser's `VideoDecoder`, off its main thread | one RGB picture, drawn from where the decoder left it (`paint.rs`) |
//!
//! How a loop plays:
//!
//! - **Exact real-time tempo.** [`step`] advances each loop's playhead from
//!   [`super::VistaClock`] (`Time<Real>` nanoseconds, never frame count), and
//!   each sample's presentation time is computed directly from the track's
//!   rational `(ticks, timescale)` without integer-millisecond truncation.
//!   Whether the window renders at 30, 60 or 120 fps, both the world and the
//!   tavern run at `1.0×` wall-clock tempo.
//! - **Pre-warmed transitions & clean eviction.** Entering the sign-in form or
//!   auth wait pre-warms the tavern's reel before the portal opens. An
//!   unseen loop rests immediately and drops its decoder and pictures
//!   after [`KEEP`], resetting [`Loop::showing`] and bumping its generation so
//!   stale GPU frames never flash. Its textures go with them: a game holds
//!   none of the films' memory.
//!
//! Only bytes matching a built-in length and SHA-256 digest are treated as
//! shipped artwork, whether they came from the local cache or over HTTPS.

use std::num::NonZeroU64;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use baylee_avif::{Backend, Bounds, Hevc, Sequence, Track};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::renderer::{RenderGraph, RenderGraphSystems};

use super::{FrontScene, Vista, VistaClock, VistaMaterial};

mod delivery;
mod download;
pub(crate) mod plane;
// PLATFORM(browser): the reel is the browser's decoder; everything about a film but that is here.
#[cfg(target_arch = "wasm32")]
#[path = "loops/browser.rs"]
mod reel;
// PLATFORM(browser): the other half of the line above.
#[cfg(not(target_arch = "wasm32"))]
#[path = "loops/native.rs"]
mod reel;

/// How long a loop takes to come in over its still.
const FADE_IN: f32 = 0.6;
/// The same where the film lies inside a larger painting, whose own still
/// stands there already.
const FADE_IN_SET: f32 = 0.4;

/// How long a loop nobody sees keeps its decoder before freeing it.
const KEEP: Duration = Duration::from_secs(4);

/// Maximum lag (`250` ms) before re-anchoring stream ticks to `playhead_ns`.
const MAX_BEHIND_NS: u64 = 250_000_000;

/// A loop's pictures on the GPU: the running frame's three planes, then the
/// first frame's. A reel whose pictures are whole names the same one thrice.
pub type Planes = [Handle<Image>; 6];

/// A film whose bytes were approved, with the track read from them.
struct Film {
    hardware_only: bool,
    bytes: Arc<[u8]>,
    backend: Backend,
    track: Track,
}

impl Film {
    fn read(bytes: Arc<[u8]>, backend: Backend) -> Option<Self> {
        let track = match backend {
            Backend::HardwareHevc => Hevc::read(&bytes, &Bounds::SHIPPED_LOOP).ok()?.track,
            _ => Sequence::read(&bytes, &Bounds::SHIPPED_LOOP).ok()?.colour,
        };
        (!track.samples.is_empty() && track.total_ticks > 0).then_some(Self {
            hardware_only: false,
            bytes,
            backend,
            track,
        })
    }
}

/// One loop: its textures, exact rational timing, atomic playhead and reel.
pub struct Loop {
    /// Whether this is the tavern's (else the world's).
    tavern: bool,
    /// Its textures while a scene shows it or is about to.
    planes: Mutex<Option<Planes>>,
    size: UVec2,
    timescale: NonZeroU64,
    total_ticks: u64,
    /// Monotonic stream playhead in nanoseconds from `origin_clock_ns`.
    playhead_ns: AtomicU64,
    /// `generation` for which `playhead_ns` was written (`0` before first anchor).
    playhead_gen: AtomicU64,
    /// Scene-scaled `VistaClock::nanos` when the current playback epoch was anchored.
    origin_clock_ns: AtomicU64,
    /// `generation` for which `origin_clock_ns` was latched (`0` before first anchor).
    anchored_gen: AtomicU64,
    /// Incremented whenever the decoder resets so stale pictures are skipped.
    generation: AtomicU64,
    /// A visible surface is actively showing this loop.
    active: AtomicBool,
    /// Pre-warm requested ahead of a portal transition.
    warm: AtomicBool,
    /// Paused while minimised, occluded, or frozen (`0%` CPU/GPU).
    paused: AtomicBool,
    /// Both `first` and a current-generation running frame are on the GPU.
    showing: AtomicBool,
    /// The decoder refused the file: the still stands for the session.
    failed: AtomicBool,
    /// It did not refuse, but its pictures came too late: a smaller film may
    /// still play ([`delivery`]).
    late: AtomicBool,
    /// What decodes the film and fills `planes`.
    reel: reel::Reel,
}

/// Exact conversion from track ticks to nanoseconds without intermediate overflow.
#[inline]
fn ticks_to_ns(ticks: u64, timescale: NonZeroU64) -> u64 {
    #[allow(clippy::cast_possible_truncation)]
    let ns = (u128::from(ticks) * 1_000_000_000 / u128::from(timescale.get())) as u64;
    ns
}

/// An unwritten texture of `size`: the shader samples it only once a picture
/// is in it, so nothing is allocated or uploaded for it at launch.
fn blank(images: &mut Assets<Image>, size: UVec2, format: TextureFormat) -> Handle<Image> {
    images.add(Image::new_uninit(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::RENDER_WORLD,
    ))
}

impl Loop {
    /// Whether a surface of this kind draws this loop.
    fn plays(&self, kind: Vista) -> bool {
        self.tavern == (kind == Vista::Interior)
    }

    fn planes(&self) -> Option<Planes> {
        self.planes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Makes the textures ahead of the first picture, and gives them back once
    /// the reel has let go of its own ([`KEEP`] after the last look).
    fn hold(&self, wanted: bool, images: &mut ResMut<Assets<Image>>) {
        let mut planes = self.planes.lock().unwrap_or_else(PoisonError::into_inner);
        if wanted && planes.is_none() {
            *planes = Some(reel::planes(images, self.size));
        } else if !wanted && planes.is_some() && !self.showing() {
            *planes = None;
        }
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

    /// Where a decoder at `stream_ticks` goes on: the same place, or whole
    /// passes further on when it has fallen behind the playhead.
    fn caught_up(&self, stream_ticks: u64, playhead_ns: u64) -> u64 {
        let next = ticks_to_ns(stream_ticks, self.timescale);
        if playhead_ns <= next.saturating_add(MAX_BEHIND_NS) {
            return stream_ticks;
        }
        let target = u128::from(playhead_ns) * u128::from(self.timescale.get()) / 1_000_000_000;
        let pass = u128::from(self.total_ticks.max(1));
        let passes = target.saturating_sub(u128::from(stream_ticks)) / pass;
        stream_ticks.saturating_add(u64::try_from(passes * pass).unwrap_or(u64::MAX))
    }

    fn start(tavern: bool, film: Film, keep: Duration) -> Option<Arc<Self>> {
        let track = &film.track;
        let size = UVec2::new(track.width, track.height);
        let lp = Arc::new(Self {
            tavern,
            planes: Mutex::new(None),
            size,
            timescale: track.timescale,
            total_ticks: track.total_ticks,
            playhead_ns: AtomicU64::new(0),
            playhead_gen: AtomicU64::new(0),
            origin_clock_ns: AtomicU64::new(0),
            anchored_gen: AtomicU64::new(0),
            generation: AtomicU64::new(1),
            active: AtomicBool::new(false),
            warm: AtomicBool::new(false),
            paused: AtomicBool::new(false),
            showing: AtomicBool::new(false),
            failed: AtomicBool::new(false),
            late: AtomicBool::new(false),
            reel: reel::Reel::default(),
        });
        reel::Reel::run(&lp, film, keep)?;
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

/// The loops, in the main world and the render world alike.
#[derive(Resource, Clone, Default)]
pub struct Loops {
    /// Each scene's film, and the smaller one that took its place.
    slots: Arc<[[OnceLock<Arc<Loop>>; 2]; 2]>,
    /// One replaceable reel for the face-up plane. Only the upload pass
    /// visits this slot alongside the permanent ones.
    table: Arc<Mutex<Option<Arc<Loop>>>>,
    waiting: [bool; 2],
    current: Option<bool>,
    /// Why no film was fetched at all.
    still: Option<Still>,
}

/// Why the scenes stand still although nobody chose that in the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Still {
    /// This device plays none of the films there are, or gave up on one.
    NoDecoder,
    /// The browser saves data, or is on a mobile network.
    SavingData,
    /// The system asks every page for less motion.
    LessMotion,
}

impl Loops {
    fn iter(&self) -> impl Iterator<Item = &Arc<Loop>> {
        self.slots.iter().flatten().filter_map(OnceLock::get)
    }

    /// The film a scene has now.
    fn film(&self, tavern: bool) -> Option<&Arc<Loop>> {
        let films = &self.slots[usize::from(tavern)];
        films[1].get().or_else(|| films[0].get())
    }

    fn ready(&self, tavern: bool) -> bool {
        let waiting = self.waiting[usize::from(tavern)];
        self.film(tavern).map_or(!waiting, |lp| {
            lp.showing() || lp.failed.load(Ordering::Acquire)
        })
    }

    /// Arrival may reveal motion after the first texture submission.
    #[must_use]
    pub fn arrival_ready(&self) -> bool {
        !reel::COVERS || self.current.is_none_or(|tavern| self.ready(tavern))
    }

    /// Release a portal transition on a ready or unavailable tavern.
    #[must_use]
    pub fn tavern_ready(&self) -> bool {
        self.current.is_none() || self.ready(true)
    }

    /// The scenes of a session in which no film is fetched, and why.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn standing(still: Still) -> Self {
        Self {
            still: Some(still),
            ..Self::default()
        }
    }

    /// Why the scenes stand still, for the settings to say. Nothing while
    /// they play, or are only on their way.
    #[must_use]
    pub fn stands_still(&self) -> Option<Still> {
        let failed = |lp: &Arc<Loop>| lp.failed.load(Ordering::Acquire);
        let mut films = [false, true].into_iter().filter_map(|t| self.film(t));
        self.still
            .or_else(|| films.any(failed).then_some(Still::NoDecoder))
    }

    /// The loop a surface of this kind draws.
    fn of(&self, kind: Vista) -> Option<&Arc<Loop>> {
        self.film(kind == Vista::Interior)
    }
}

/// The two worlds share the same write-once slots, including late arrivals.
pub(super) fn install(app: &mut App) {
    if !app.world().contains_resource::<Assets<Image>>() {
        return;
    }
    reel::stills(app);
    let loops = Loops::default();
    app.insert_resource(loops.clone()).add_systems(
        Update,
        (delivery::receive, step, light).chain().after(super::paint),
    );
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render
            .insert_resource(loops)
            .add_systems(RenderGraph, reel::copy.in_set(RenderGraphSystems::Begin));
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
    images: Option<ResMut<Assets<Image>>>,
    mut moving: ResMut<super::Moving>,
) {
    let (Some(materials), Some(mut images)) = (materials, images) else {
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
        let failed = lp.failed.load(Ordering::Relaxed);
        any_active |= visible && !failed;
        lp.hold((visible || warm) && !failed, &mut images);

        let mut wake = lp.paused.swap(is_paused, Ordering::AcqRel) != is_paused;
        let was_visible = lp.active.swap(visible, Ordering::AcqRel);
        wake |= was_visible != visible;
        wake |= lp.warm.swap(warm, Ordering::AcqRel) != warm;
        // A clock tick alone frees no slots. The consumer wakes the producer
        // only after it has consumed a frame, even on a 120 Hz display.
        advance_playhead(lp, visible, was_visible, clock_val.nanos);

        if wake {
            lp.reel.wake();
        }
    }
    moving.set_if_neq(super::Moving(any_active));
}

/// Wires each surface's six plane handles, and fades `moving.x` in once
/// [`Loop::showing`] reports that `first` and a running frame are on the GPU.
/// A surface whose loop is gone lets go of its planes, which would otherwise
/// keep them on the GPU.
fn light(
    real_time: Option<Res<Time<Real>>>,
    time: Res<Time>,
    loops: Res<Loops>,
    surfaces: Query<(&Vista, &MaterialNode<VistaMaterial>, Has<super::Inset>)>,
    materials: Option<ResMut<Assets<VistaMaterial>>>,
) {
    let Some(mut materials) = materials else {
        return;
    };
    let dt = real_time
        .as_deref()
        .map_or_else(|| time.delta_secs(), Time::delta_secs);
    for (kind, handle, inset) in &surfaces {
        let fade_step = dt / if inset { FADE_IN_SET } else { FADE_IN };
        let Some(lp) = loops.of(*kind) else {
            continue;
        };
        let Some(material) = materials.get(&handle.0) else {
            continue;
        };
        let now = material.params.moving.x;
        // Keep the poster's valid bindings until the render world has
        // actually prepared and filled every new plane.
        let planes = lp.planes().filter(|_| lp.showing());
        let next = super::towards(now, if planes.is_some() { 1.0 } else { 0.0 }, fade_step);
        // Until the last picture has faded out it stays where it is.
        let planes = match planes {
            None if next == 0.0 => Some(Planes::default()),
            planes => planes,
        };
        let wired = planes
            .as_ref()
            .is_none_or(|planes| material.planes().zip(planes).all(|(a, b)| a.id() == b.id()));
        #[allow(clippy::float_cmp)] // `towards` lands exactly on `0.0` or `1.0`
        let moved = next != now;
        if (moved || !wired)
            && let Some(mut material) = materials.get_mut(&handle.0)
        {
            material.params.moving.x = next;
            if let Some(planes) = planes.filter(|_| !wired) {
                material.wire(&planes, reel::WHOLE);
            }
        }
    }
}
