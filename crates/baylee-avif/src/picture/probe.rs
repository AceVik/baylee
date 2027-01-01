//! How finely one picture has to be coded to look like itself.
//!
//! No single quality setting fits all pictures: at the same step a flat
//! drawing shows damage that a photograph of leaves hides. So a sample of the
//! picture is coded at several steps, with a colour sample for each pixel and
//! with one for four, decoded again, and compared with the original by
//! SSIMULACRA2, a measure made from people's judgements of compressed
//! pictures. Between the steps the answer is read off a line.

use super::colour::{self, Yuv};
use super::encode::{Coder, FINEST, Recipe};
use super::file::Chroma;
use super::{BAD, real};
use crate::Error;
use fast_ssim2::{PixelFormat, PixelView, compute_ssimulacra2};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A sample's piece: two of the encoder's largest blocks on each side.
const PIECE: usize = 128;
/// Pieces across and down.
const PIECES: (usize, usize) = (6, 4);
/// The steps tried.
const STEPS: [u8; 4] = [6, 16, 26, 38];
/// The quick look all of them are tried with.
const QUICK: i8 = 8;

/// Smaller than this on one side, a picture is not judged and gets the finest
/// step tried: it is a few hundred bytes either way.
const JUDGED: usize = 16;

/// What was found.
#[derive(Clone, Copy, Debug)]
pub(super) struct Choice {
    /// A colour sample for each pixel.
    pub(super) full: bool,
    pub(super) step: u8,
    /// What a pixel cost one thread.
    pub(super) pace: Duration,
}

/// A sample of a picture: one frame, or stretches of a few.
pub(super) struct Probe {
    clips: Vec<Vec<Vec<u8>>>,
    size: (usize, usize),
}

/// One way of coding one stretch, and what came of it.
struct Trial {
    full: bool,
    step: u8,
    score: f64,
    bytes: usize,
    took: Duration,
}

/// Where the pieces of a sample come from.
#[derive(Clone, Copy)]
struct Cut {
    from: (usize, usize),
    /// Equal to `from` when the whole picture is the sample.
    to: (usize, usize),
}

impl Cut {
    fn new(w: usize, h: usize) -> Self {
        let size = (PIECES.0 * PIECE, PIECES.1 * PIECE);
        // Laid on its side for a tall picture.
        let size = if h > w { (size.1, size.0) } else { size };
        let whole = w <= size.0 && h <= size.1 || w < PIECE || h < PIECE;
        let most = |size: usize, side: usize| size.min(side / PIECE * PIECE);
        Self {
            from: (w, h),
            to: if whole {
                (w, h)
            } else {
                (most(size.0, w), most(size.1, h))
            },
        }
    }

    fn take(&self, rgba: &[u8]) -> Vec<u8> {
        let ((w, h), (across, down)) = (self.from, self.to);
        if self.from == self.to {
            return rgba.to_vec();
        }
        // Each piece from the middle of its own share, on an even pixel.
        let place = |at: usize, of: usize, side: usize| {
            let middle = (2 * at + 1) * side / (2 * of);
            middle.saturating_sub(PIECE / 2).min(side - PIECE) & !1
        };
        let mut out = Vec::with_capacity(across * down * 4);
        for row in 0..down {
            let y = place(row / PIECE, down / PIECE, h) + row % PIECE;
            for piece in 0..across / PIECE {
                let from = (y * w + place(piece, across / PIECE, w)) * 4;
                out.extend_from_slice(&rgba[from..from + PIECE * 4]);
            }
        }
        out
    }
}

/// Collects stretches from all over a film while it goes by, without knowing
/// how long it is: whenever there are too many, every other one goes and new
/// ones come half as often.
pub(super) struct Windows {
    cut: Cut,
    clips: Vec<Vec<Vec<u8>>>,
    at: usize,
    every: usize,
}

/// Frames in a stretch.
const WINDOW: usize = 5;
/// The most stretches kept.
const WINDOWS: usize = 4;

impl Windows {
    pub(super) fn new(w: usize, h: usize) -> Self {
        Self {
            cut: Cut::new(w, h),
            clips: Vec::new(),
            at: 0,
            every: WINDOW,
        }
    }

    /// Whether the next frame will be kept.
    pub(super) fn wants(&self) -> bool {
        self.at % self.every < WINDOW
    }

    pub(super) fn take(&mut self, rgba: &[u8]) {
        if self.at.is_multiple_of(self.every) && self.clips.len() == WINDOWS {
            let mut at = 0;
            self.clips.retain(|_| {
                at += 1;
                at % 2 == 1
            });
            self.every *= 2;
        }
        if self.wants() {
            if self.at.is_multiple_of(self.every) {
                self.clips.push(Vec::with_capacity(WINDOW));
            }
            if let Some(clip) = self.clips.last_mut() {
                clip.push(self.cut.take(rgba));
            }
        }
        self.at += 1;
    }

    pub(super) fn probe(mut self) -> Probe {
        // A stretch of one frame says nothing about change.
        if self.clips.len() > 1 && self.clips.last().is_some_and(|clip| clip.len() < 2) {
            self.clips.pop();
        }
        Probe {
            clips: self.clips,
            size: self.cut.to,
        }
    }
}

impl Probe {
    /// Pieces from all over the picture, or the whole of a small one.
    pub(super) fn still(rgba: &[u8], w: usize, h: usize) -> Self {
        let cut = Cut::new(w, h);
        Self {
            clips: vec![vec![cut.take(rgba)]],
            size: cut.to,
        }
    }

    /// The fewest bytes that reach `target`, or come near the best there is.
    pub(super) fn choose(&self, target: f64, threads: usize) -> Result<Choice, Error> {
        let moving = self.clips.iter().any(|clip| clip.len() > 1);
        // Full colour first: it takes longest, and no thread should be left
        // with that at the end. Films have none.
        let ways = if moving { &[false][..] } else { &[true, false] };
        let mut jobs = Vec::new();
        for full in ways {
            for step in STEPS {
                jobs.extend((0..self.clips.len()).map(|clip| (*full, step, clip)));
            }
        }
        let queue = Mutex::new(jobs.iter().copied());
        let done = Mutex::new(Vec::new());
        let work = || {
            let next = || queue.lock().ok().and_then(|mut queue| queue.next());
            while let Some((full, step, clip)) = next() {
                let trial = self.attempt(full, step, &self.clips[clip]);
                if let Ok(mut done) = done.lock() {
                    done.push(trial);
                }
            }
        };
        std::thread::scope(|scope| {
            for _ in 1..threads.clamp(1, jobs.len()) {
                scope.spawn(work);
            }
            work();
        });
        let trials = done.into_inner().map_err(|_| BAD)?;
        let trials = trials.into_iter().collect::<Result<Vec<_>, _>>()?;
        let frames: usize = self.clips.iter().map(Vec::len).sum();
        let pixels = u32::try_from(self.size.0 * self.size.1 * frames).map_err(|_| BAD)?;
        let pick = |full: bool| {
            let trials = STEPS.map(|step| {
                let mut sum = Trial {
                    full,
                    step,
                    score: 0.,
                    bytes: 0,
                    took: Duration::ZERO,
                };
                for trial in trials.iter().filter(|t| t.full == full && t.step == step) {
                    sum.score += trial.score / real(self.clips.len());
                    sum.bytes += trial.bytes;
                    sum.took += trial.took;
                }
                sum
            });
            let took: Duration = trials.iter().map(|trial| trial.took).sum();
            let best = trials[0].score;
            // Half the colour samples may keep a drawing from ever reaching
            // the target. Chasing it would only cost bytes.
            let within = if moving {
                target.min(best - 2.5)
            } else {
                target
            };
            let (step, size) = read(&trials, within);
            let pace = took / (STEPS.len() as u32) / pixels.max(1);
            (Choice { full, step, pace }, size, best)
        };
        let half = pick(false);
        if moving {
            return Ok(half.0);
        }
        let full = pick(true);
        // Whichever reaches it with less. When neither does, the better one.
        let better = match (half.2 >= target, full.2 >= target) {
            (true, true) => full.1 < half.1 * 0.97,
            (false, false) => full.2 > half.2 + 1.,
            (_, full) => full,
        };
        Ok(if better { full.0 } else { half.0 })
    }

    fn attempt(&self, full: bool, step: u8, clip: &[Vec<u8>]) -> Result<Trial, Error> {
        let (w, h) = self.size;
        let moving = clip.len() > 1;
        let recipe = Recipe {
            step,
            preset: QUICK,
            tiles: 1,
            moving,
        };
        let chroma = if full { Chroma::Full } else { Chroma::Half };
        let mut coder = Coder::new(self.size, chroma, recipe)?;
        let mut trial = Trial {
            full,
            step,
            score: 0.,
            bytes: 0,
            took: Duration::ZERO,
        };
        let mut seen = Vec::new();
        for (at, frame) in clip.iter().enumerate() {
            let yuv = Yuv::colour(frame, w, h, full);
            let start = Instant::now();
            let sample = coder.code(&yuv)?;
            trial.took += start.elapsed();
            trial.bytes += sample.len();
            let back = coder.back(&sample)?;
            // A film is almost all changes, so its first frame has no say.
            if moving && at == 0 || w.min(h) < JUDGED {
                continue;
            }
            colour::rgba(&back, (w as u32, h as u32), &mut seen)?;
            let score = compute_ssimulacra2(&view(frame, self.size)?, &view(&seen, self.size)?);
            let judged = clip.len() - usize::from(moving);
            trial.score += score.map_err(|_| BAD)? / real(judged);
        }
        Ok(trial)
    }
}

/// Opacity is judged apart: here every pixel counts as it is stored.
fn view(rgba: &[u8], (w, h): (usize, usize)) -> Result<PixelView<'_>, Error> {
    PixelView::new(rgba, w as u32, h as u32, w * 4, PixelFormat::RGBX8_SRGB).map_err(|_| BAD)
}

/// The step at which the score falls to `target`, and the size there.
fn read(trials: &[Trial; STEPS.len()], target: f64) -> (u8, f64) {
    let size = |trial: &Trial| real(trial.bytes.max(1)).ln();
    let [first, next, ..] = trials;
    if first.score <= target {
        // Further up the same line, as far as steps go.
        let slope = (first.score - next.score) / f64::from(next.step - first.step);
        let up = (target - first.score) / slope.max(0.2);
        let step = (f64::from(first.step) - up).max(FINEST.into());
        return (step.round() as u8, size(first).exp());
    }
    for pair in trials.windows(2) {
        let [a, b] = pair else { continue };
        if b.score <= target {
            let t = (a.score - target) / (a.score - b.score).max(1e-9);
            let step = f64::from(a.step) + t * f64::from(b.step - a.step);
            let size = size(a) + t * (size(b) - size(a));
            return (step.round() as u8, size.exp());
        }
    }
    let last = &trials[STEPS.len() - 1];
    (last.step, size(last).exp())
}
