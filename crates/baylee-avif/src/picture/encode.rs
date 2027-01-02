//! Pixels to a picture of ours. The encoder is `zenav1-svt`, a port of
//! SVT-AV1 to safe Rust: on photographs, drawings and screenshots it needed
//! five to seven per cent fewer bytes than rav1e at the same visible quality,
//! in less than half the time.
//!
//! Nobody picks a quality. [`probe`](super::probe) codes a sample of the
//! picture several ways, looks at the results the way an eye would, and takes
//! the coarsest step that still looks like the original. What was made is
//! decoded again before it is handed over, so a fault of the encoder on some
//! processor shows here and not on a friend's screen.

use super::colour::{Yuv, bleed, same};
use super::file::{Chroma, Plan, Samples};
use super::probe::{Choice, Probe, Windows};
use super::{BAD, MAX_FRAMES, MAX_MS, MIN_FRAME_MS, allowed, real};
use crate::Error;
use rav1d_safe::Decoder;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use svtav1_encoder::entropy::obu::ColorDescription;
use svtav1_encoder::hdr_mode::{HdrForkConfig, SvtHdrMode};
use svtav1_encoder::pipeline::EncodePipeline;
use svtav1_encoder::port_picstruct::{HIERARCHICAL_LEVELS_AUTO, PredStructure};
use svtav1_encoder::rate_control::{RcConfig, RcMode};
use svtav1_encoder::reference::SvtReference;
use svtav1_encoder::speed_config::NativePreset;
use svtav1_types::chroma::ChromaFormat;

/// The finest step a picture is coded with.
pub(super) const FINEST: u8 = 4;
/// Beyond this a picture is made smaller instead.
const COARSEST: u8 = 48;
/// The score of a moving picture's frames: each is seen for a moment only.
const MOVING: f64 = 80.;
/// Frames between two that stand alone. Stretches are coded at once.
const STRETCH: usize = 60;

/// What making a picture may cost.
#[derive(Clone, Copy)]
pub struct Work<'a> {
    /// Threads that may run at once.
    pub threads: usize,
    /// How long it should take on this device. The encoder looks as closely
    /// as fits into it. A moving picture may take four times as long.
    pub time: Duration,
    /// The most bytes the file may have.
    pub limit: usize,
    /// Told how much of a moving picture is done, in hundredths. It answers
    /// whether anybody still wants the rest.
    pub told: &'a (dyn Fn(u8) -> bool + Sync),
}

/// A finished picture, and how it was made.
#[derive(Clone, Debug)]
pub struct Made {
    /// The file.
    pub bytes: Vec<u8>,
    /// What it shows.
    pub plan: Plan,
    /// The quantiser step the probe asked for, and the one used.
    pub steps: (u8, u8),
    /// How closely the encoder looked: lower is slower.
    pub preset: i8,
}

/// How one track is coded.
#[derive(Clone, Copy, Debug)]
pub(super) struct Recipe {
    pub(super) step: u8,
    pub(super) preset: i8,
    /// Threads, each with its own tiles.
    pub(super) tiles: usize,
    pub(super) moving: bool,
}

/// One track's encoder, and a decoder that looks at what it made.
pub(super) struct Coder {
    pipeline: EncodePipeline<'static>,
    chroma: Chroma,
    back: Decoder,
}

impl Coder {
    pub(super) fn new(size: (usize, usize), chroma: Chroma, recipe: Recipe) -> Result<Self, Error> {
        let side = |n: usize| u32::try_from(n).map_err(|_| BAD);
        let rate = RcConfig {
            mode: RcMode::Cqp,
            qp: recipe.step,
            ..RcConfig::default()
        };
        // Full colour exists only in the variant its authors call Ratchet.
        let (reference, mode) = if chroma == Chroma::Full {
            (SvtReference::Ratchet, SvtHdrMode::HdrFork)
        } else {
            (SvtReference::default(), SvtHdrMode::Mainline)
        };
        // A still is a key frame. A film is one, and then only changes, some
        // of them coded with more care for the others to build on.
        let (levels, keys) = if recipe.moving {
            (HIERARCHICAL_LEVELS_AUTO, 0)
        } else {
            (0, 1)
        };
        let mut pipeline = EncodePipeline::new_with_preset(
            side(size.0)?,
            side(size.1)?,
            NativePreset::new(recipe.preset).ok_or(BAD)?,
            rate,
            levels,
            keys,
        )
        .with_thread_count(recipe.tiles.max(1));
        if recipe.tiles > 1 {
            let all = recipe.tiles.next_power_of_two().trailing_zeros();
            let across = all.div_ceil(2);
            pipeline = pipeline
                .with_tile_cols_log2(across as u8)
                .with_tile_rows_log2((all - across) as u8);
        }
        pipeline.bit_depth = 10;
        pipeline.reference = reference;
        pipeline.hdr = HdrForkConfig::defaults_for(reference, mode);
        // 3 is tuned for still pictures, by eye; 1 for films.
        pipeline.hdr.tune = if recipe.moving { 1 } else { 3 };
        pipeline.color_description = ColorDescription {
            color_primaries: 1,
            transfer_characteristics: 13,
            matrix_coefficients: 6,
            full_range: true,
        };
        pipeline = match chroma {
            Chroma::None => pipeline,
            Chroma::Half => pipeline.with_chroma_format(Some(ChromaFormat::Yuv420)),
            Chroma::Full => pipeline.with_chroma_format(Some(ChromaFormat::Yuv444)),
        };
        if recipe.moving {
            pipeline = pipeline
                .with_image_sequence()
                .with_pred_structure(PredStructure::LowDelay);
            pipeline.rc_config.framerate = 30.;
        }
        let mut settings = rav1d_safe::Settings::default();
        settings.threads = u32::try_from(recipe.tiles.max(1)).map_err(|_| BAD)?;
        settings.max_frame_delay = 1;
        Ok(Self {
            pipeline,
            chroma,
            back: Decoder::with_settings(settings)
                .map_err(|_| Error::Decode("no decoder for what was made"))?,
        })
    }

    /// Codes the next frame.
    pub(super) fn code(&mut self, frame: &Yuv) -> Result<Vec<u8>, Error> {
        if frame.chroma != self.chroma {
            return Err(BAD);
        }
        let [y, u, v] = &frame.planes;
        let p = &mut self.pipeline;
        match self.chroma {
            Chroma::None => p.try_encode_frame_hbd(y, frame.width),
            Chroma::Half => p.try_encode_frame_420_hbd(y, u, v, frame.width),
            Chroma::Full => p.try_encode_frame_444_hbd(y, u, v, frame.width),
        }
        .map_err(|_| Error::Decode("the encoder refused a frame"))
    }

    /// Decodes what [`Self::code`] made.
    pub(super) fn back(&mut self, sample: &[u8]) -> Result<rav1d_safe::Frame, Error> {
        let bad = |_| Error::Decode("what was made cannot be read");
        if let Some(frame) = self.back.decode(sample).map_err(bad)? {
            return Ok(frame);
        }
        self.back.flush().map_err(bad)?.pop().ok_or(BAD)
    }

    /// Codes the next frame into `samples` and makes sure it can be seen.
    fn add(&mut self, frame: &Yuv, samples: &mut Samples) -> Result<(), Error> {
        let sample = self.code(frame)?;
        if !same(&self.back(&sample)?, frame) {
            return Err(Error::Decode("what was made shows something else"));
        }
        samples.push(&sample)
    }
}

/// Threads worth giving a picture when each should have so much of it to
/// itself: tiles know nothing of each other, and that costs bytes.
fn tiles(pixels: usize, each: usize, threads: usize) -> usize {
    let most = threads.min(pixels / each).max(1);
    // Down to a power of two.
    1 << most.ilog2()
}

/// The score a still is made to reach. 90 is where people comparing with the
/// original by flicking between the two stop seeing a difference; a large
/// picture is never seen pixel for pixel, so it may have a little less.
#[must_use]
pub fn target(width: u32, height: u32) -> f64 {
    let millions = f64::from(width) * f64::from(height) / 1e6;
    90. - 1.5 * (millions / 2.).log2().clamp(0., 3.)
}

/// An edge of opacity shows more than a shade of colour.
fn opacity_step(step: u8) -> u8 {
    (step / 2).max(FINEST)
}

/// The step that should bring `len` bytes under `limit`, if there is one.
fn coarser(step: u8, len: usize, limit: usize) -> Option<u8> {
    if step >= COARSEST {
        return None;
    }
    // One step saves between five and eight per cent.
    let over = (real(len) / real(limit.max(1))).ln() / 0.055;
    Some(
        step.saturating_add((over.ceil() as u8).max(1))
            .min(COARSEST),
    )
}

fn see_through(rgba: &[u8]) -> bool {
    rgba.as_chunks::<4>().0.iter().any(|p| p[3] != 255)
}

/// Makes a still from straight RGBA, or says `None` when it cannot be small
/// enough at this size.
///
/// # Errors
/// Pixels that do not fit the size, or a size that may not be sent.
pub fn still(
    mut rgba: Vec<u8>,
    width: u32,
    height: u32,
    work: &Work<'_>,
) -> Result<Option<Made>, Error> {
    let (w, h) = (width as usize, height as usize);
    if !allowed(width, height, 1, 0) || rgba.len() != w * h * 4 {
        return Err(BAD);
    }
    let mask = see_through(&rgba).then(|| {
        bleed(&mut rgba, w, h);
        Yuv::opacity(&rgba, w, h)
    });
    let choice = Probe::still(&rgba, w, h).choose(target(width, height), work.threads)?;
    let tiles = tiles(w * h, 300_000, work.threads);
    let preset = choice.still(w * h, tiles, work.time);
    let make = |full, preset, tiles| {
        let colour = Yuv::colour(&rgba, w, h, full);
        let plan = Plan {
            size: (width, height),
            times: vec![0],
            plays: 1,
            chroma: colour.chroma,
        };
        let code = |frame: &Yuv, step| {
            let recipe = Recipe {
                step,
                preset,
                tiles,
                moving: false,
            };
            let mut samples = Samples::default();
            Coder::new((w, h), frame.chroma, recipe)?.add(frame, &mut samples)?;
            Ok::<_, Error>(samples)
        };
        let mut step = choice.step;
        loop {
            let mask = mask.as_ref().map(|mask| code(mask, opacity_step(step)));
            let bytes = plan.write(&code(&colour, step)?, mask.transpose()?.as_ref())?;
            if bytes.len() <= work.limit {
                return Ok(Some(Made {
                    bytes,
                    plan,
                    steps: (choice.step, step),
                    preset,
                }));
            }
            let Some(next) = coarser(step, bytes.len(), work.limit) else {
                return Ok(None);
            };
            step = next;
        }
    };
    // A second way for the day the first one fails on some device.
    make(choice.full, preset, tiles).or_else(|_: Error| make(false, 9, 1))
}

/// Frames of a moving picture from the start, as straight RGBA and the
/// milliseconds each stands. `None` in place of a frame is a broken source.
pub type Frames<'a> = Box<dyn Iterator<Item = Option<(Vec<u8>, u32)>> + 'a>;

/// A source's frames, at most thirty of them in a second, for as long as the
/// source runs. One that would stand for less gives its time to the one
/// before.
fn paced(mut frames: Frames<'_>) -> Frames<'_> {
    // One that stands long enough, and the one after it, which may not yet.
    let mut whole: Option<(Vec<u8>, u32)> = None;
    let mut open: Option<(Vec<u8>, u32)> = None;
    let mut over = false;
    Box::new(std::iter::from_fn(move || {
        while !over {
            match frames.next() {
                Some(Some((_, ms))) if open.as_ref().is_some_and(|o| o.1 < MIN_FRAME_MS) => {
                    if let Some(open) = &mut open {
                        open.1 = open.1.saturating_add(ms);
                    }
                }
                Some(Some(frame)) => {
                    let ready = whole.take();
                    whole = open.replace(frame);
                    if ready.is_some() {
                        return ready.map(Some);
                    }
                }
                Some(None) => {
                    (over, whole, open) = (true, None, None);
                    return Some(None);
                }
                None => {
                    over = true;
                    if let Some(whole) = &mut whole
                        && let Some((_, ms)) = open.take_if(|o| o.1 < MIN_FRAME_MS)
                    {
                        whole.1 = whole.1.saturating_add(ms);
                    }
                }
            }
        }
        let (rgba, ms) = whole.take().or_else(|| open.take())?;
        Some(Some((rgba, ms.max(MIN_FRAME_MS))))
    }))
}

/// Makes a moving picture, or says `None` when it cannot be small enough at
/// this size. `frames` starts the source over each time it is called.
///
/// # Errors
/// A source that breaks off, frames of another size, or more of them or
/// longer ones than may be sent.
pub fn moving<'a>(
    frames: impl Fn() -> Frames<'a> + Sync,
    width: u32,
    height: u32,
    plays: u32,
    work: &Work<'_>,
) -> Result<Option<Made>, Error> {
    let (w, h) = (width as usize, height as usize);
    if !allowed(width, height, 2, MAX_MS) {
        return Err(BAD);
    }
    let Survey {
        times,
        windows,
        masked,
    } = Survey::of(frames(), w, h)?;
    let count = times.len();
    let choice = windows.probe().choose(MOVING, work.threads)?;
    // Coded at once: stretches, and what threads are left over tiles.
    let stretches = (count / STRETCH).clamp(1, work.threads.max(1));
    let tiles = tiles(w * h, 80_000, work.threads / stretches);
    let preset = choice.moving(w * h * count, stretches * tiles, work.time * 4);
    let plan = Plan {
        size: (width, height),
        times,
        plays,
        chroma: Chroma::Half,
    };
    let length = count.div_ceil(stretches);
    let mut step = choice.step;
    loop {
        let done = AtomicUsize::new(0);
        // Half a minute of work is worth stopping when nobody wants it.
        let told = || {
            let done = done.fetch_add(1, Ordering::Relaxed) + 1;
            let share = u8::try_from(done * 100 / count).unwrap_or(100);
            if (work.told)(share) { Ok(()) } else { Err(BAD) }
        };
        let recipe = Recipe {
            step,
            preset,
            tiles,
            moving: true,
        };
        let stretch = |at: usize| {
            let mut colour = (
                Coder::new((w, h), Chroma::Half, recipe)?,
                Samples::default(),
            );
            let mut mask = if masked {
                let step = opacity_step(step);
                let coder = Coder::new((w, h), Chroma::None, Recipe { step, ..recipe })?;
                Some((coder, Samples::default()))
            } else {
                None
            };
            for frame in paced(frames()).skip(at * length).take(length) {
                let (mut rgba, _) = frame.ok_or(BAD)?;
                if let Some((coder, samples)) = &mut mask {
                    bleed(&mut rgba, w, h);
                    coder.add(&Yuv::opacity(&rgba, w, h), samples)?;
                }
                colour
                    .0
                    .add(&Yuv::colour(&rgba, w, h, false), &mut colour.1)?;
                told()?;
            }
            Ok::<_, Error>((colour.1, mask.map(|mask| mask.1)))
        };
        let done = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for at in 0..stretches {
                let (done, stretch) = (&done, &stretch);
                scope.spawn(move || {
                    let made = stretch(at);
                    if let Ok(mut done) = done.lock() {
                        done.push((at, made));
                    }
                });
            }
        });
        let mut done = done.into_inner().map_err(|_| BAD)?;
        done.sort_by_key(|(at, _)| *at);
        let mut colour = Samples::default();
        let mut mask = Samples::default();
        for (_, made) in done {
            let (next, over) = made?;
            colour.extend(&next);
            if let Some(over) = over {
                mask.extend(&over);
            }
        }
        let bytes = plan.write(&colour, masked.then_some(&mask))?;
        if bytes.len() <= work.limit {
            return Ok(Some(Made {
                bytes,
                plan,
                steps: (choice.step, step),
                preset,
            }));
        }
        let Some(next) = coarser(step, bytes.len(), work.limit) else {
            return Ok(None);
        };
        step = next;
    }
}

/// What one pass through a moving picture finds out.
struct Survey {
    times: Vec<u32>,
    /// A sample of its frames.
    windows: Windows,
    /// Something in it can be seen through.
    masked: bool,
}

impl Survey {
    fn of(frames: Frames<'_>, w: usize, h: usize) -> Result<Self, Error> {
        let mut times = Vec::new();
        let mut windows = Windows::new(w, h);
        let mut masked = false;
        let mut all = 0u32;
        for frame in paced(frames) {
            let (mut rgba, ms) = frame.ok_or(BAD)?;
            times.push(ms);
            all = all.saturating_add(ms);
            if rgba.len() != w * h * 4 || times.len() > MAX_FRAMES || all > MAX_MS {
                return Err(BAD);
            }
            masked |= see_through(&rgba);
            if windows.wants() {
                bleed(&mut rgba, w, h);
            }
            windows.take(&rgba);
        }
        if times.len() < 2 {
            return Err(BAD);
        }
        Ok(Self {
            times,
            windows,
            masked,
        })
    }
}

impl Choice {
    /// Seconds the probe's own quick look would take for all of this.
    fn quick(&self, pixels: usize, threads: usize) -> f64 {
        // Tiles never share the work out evenly.
        let share = if threads > 1 { 0.6 * real(threads) } else { 1. };
        self.pace.as_secs_f64() * real(pixels) / share
    }

    /// The closest look at a still that fits into `time`, going by how long
    /// the probe took on this very device.
    fn still(&self, pixels: usize, tiles: usize, time: Duration) -> i8 {
        let quick = self.quick(pixels, tiles);
        // How much longer than the quick one each takes.
        [(4, 18.), (6, 6.2), (7, 1.7)]
            .into_iter()
            .find(|(_, longer)| quick * longer <= time.as_secs_f64())
            .map_or(8, |(preset, _)| preset)
    }

    fn moving(&self, pixels: usize, threads: usize, time: Duration) -> i8 {
        if self.quick(pixels, threads) <= time.as_secs_f64() {
            8
        } else {
            10
        }
    }
}
