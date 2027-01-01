//! Takes what the speakers play out of what the microphone hears.
//!
//! The reference is the game's own output mix, sample for sample, so nothing
//! has to be guessed but the way from speaker to microphone. An adaptive
//! filter learns that way over the whole band and subtracts ([`Canceller`]):
//! a partitioned Kalman filter in the frequency domain (Enzner and Vary 2006;
//! Kuech, Mabande and Enzner 2014). It weighs, per frequency, how unsure it is
//! of its path against how loud everything else is, so it learns fast from a
//! clear echo and stands still while somebody talks over it.
//!
//! What no linear filter can take, the speaker's distortion and the end of
//! the room's tail, a gain per band holds down ([`Rest`]): only as far as the
//! echo that is left stands out of the voice.

use std::collections::VecDeque;
use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

use crate::denoise::FRAME;

const BLOCK: usize = 2 * FRAME;
const BINS: usize = FRAME + 1;
type Spectrum = [Complex32; BINS];

/// The transforms and their scratch space.
struct Fourier {
    there: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    sound: Box<[f32; BLOCK]>,
    scratch: Vec<Complex32>,
}

impl Fourier {
    fn new() -> Self {
        let mut planner = RealFftPlanner::new();
        let there = planner.plan_fft_forward(BLOCK);
        let back = planner.plan_fft_inverse(BLOCK);
        Self {
            sound: Box::new([0.0; BLOCK]),
            scratch: vec![Complex32::ZERO; there.get_scratch_len().max(back.get_scratch_len())],
            there,
            back,
        }
    }

    /// The spectrum of two halves.
    fn of(&mut self, first: &[f32; FRAME], second: &[f32; FRAME]) -> Spectrum {
        self.sound[..FRAME].copy_from_slice(first);
        self.sound[FRAME..].copy_from_slice(second);
        let mut out = [Complex32::ZERO; BINS];
        let done =
            self.there
                .process_with_scratch(self.sound.as_mut_slice(), &mut out, &mut self.scratch);
        debug_assert!(done.is_ok());
        out
    }

    /// The sound of a spectrum, in `self.sound`.
    fn sound(&mut self, spectrum: &Spectrum) -> &mut [f32; BLOCK] {
        let mut spectrum = *spectrum;
        spectrum[0].im = 0.0;
        spectrum[BINS - 1].im = 0.0;
        let done = self.back.process_with_scratch(
            &mut spectrum,
            self.sound.as_mut_slice(),
            &mut self.scratch,
        );
        debug_assert!(done.is_ok());
        for sample in self.sound.iter_mut() {
            *sample *= 1.0 / BLOCK as f32;
        }
        &mut self.sound
    }
}

/// One frame's stretch of the way from speaker to microphone.
struct Part {
    way: Box<Spectrum>,
    /// How unsure the filter is of it: the expected square of its error.
    doubt: Box<[f32; BINS]>,
}

/// How a [`Canceller`] learns.
#[derive(Clone, Copy, Debug)]
pub struct Learning {
    /// How much of the path is expected to stay from frame to frame.
    pub keep: f32,
    /// How unsure it is at the start.
    pub doubt: f32,
    /// The share of the past in the estimate of everything that is not echo.
    pub others: f32,
}

impl Default for Learning {
    fn default() -> Self {
        Self {
            keep: 0.9995,
            doubt: 1.0,
            others: 0.8,
        }
    }
}

/// The adaptive filter.
pub struct Canceller {
    fourier: Fourier,
    learning: Learning,
    parts: Vec<Part>,
    /// The speakers' spectra, the newest first, and their last frame.
    played: VecDeque<Box<Spectrum>>,
    before: [f32; FRAME],
    others: Box<[f32; BINS]>,
    /// The part whose sound is cut to its frame next.
    next: usize,
}

/// What [`Canceller::run`] found out about a frame.
pub struct Found {
    /// The echo that was taken out.
    pub echo: [f32; FRAME],
    /// The power of what may be left of it, per bin, from the filter's doubt.
    pub left: Box<[f32; BINS]>,
}

impl Canceller {
    /// A filter that covers `frames` of 10 ms of delay and echo.
    pub fn new(frames: usize, learning: Learning) -> Self {
        let silence = || Box::new([Complex32::ZERO; BINS]);
        Self {
            fourier: Fourier::new(),
            learning,
            parts: (0..frames)
                .map(|_| Part {
                    way: silence(),
                    doubt: Box::new([learning.doubt; BINS]),
                })
                .collect(),
            played: (0..frames).map(|_| silence()).collect(),
            before: [0.0; FRAME],
            others: Box::new([1e-6; BINS]),
            next: 0,
        }
    }

    /// Takes the echo of `played` out of `frame`.
    pub fn run(&mut self, played: &[f32; FRAME], frame: &mut [f32; FRAME]) -> Found {
        if let Some(mut oldest) = self.played.pop_back() {
            *oldest = self.fourier.of(&self.before, played);
            self.played.push_front(oldest);
        }
        self.before = *played;

        // The echo as the filter knows it: of the two halves only the second
        // is whole.
        let mut sum = [Complex32::ZERO; BINS];
        for (part, played) in self.parts.iter().zip(&self.played) {
            for ((sum, way), played) in sum.iter_mut().zip(part.way.iter()).zip(played.iter()) {
                *sum += way * played;
            }
        }
        let mut echo = [0.0; FRAME];
        echo.copy_from_slice(&self.fourier.sound(&sum)[FRAME..]);
        for (sample, echo) in frame.iter_mut().zip(&echo) {
            *sample -= echo;
        }
        let error = self.fourier.of(&[0.0; FRAME], frame);

        // What the filter expects to have missed, and what else there was.
        let mut left = Box::new([0.0; BINS]);
        for (part, played) in self.parts.iter().zip(&self.played) {
            for ((left, doubt), played) in left.iter_mut().zip(part.doubt.iter()).zip(played.iter())
            {
                *left += 0.5 * doubt * played.norm_sqr();
            }
        }
        for (others, error) in self.others.iter_mut().zip(&error) {
            *others =
                self.learning.others * *others + (1.0 - self.learning.others) * error.norm_sqr();
        }

        // Learn: the surer of the way, the less.
        let mut gain = [Complex32::ZERO; BINS];
        for (((gain, error), left), others) in gain
            .iter_mut()
            .zip(&error)
            .zip(left.iter())
            .zip(self.others.iter())
        {
            *gain = *error * (1.0 / (left + others + 1e-9));
        }
        let keep = self.learning.keep * self.learning.keep;
        for (part, played) in self.parts.iter_mut().zip(&self.played) {
            for (bin, ((way, doubt), played)) in part
                .way
                .iter_mut()
                .zip(part.doubt.iter_mut())
                .zip(played.iter())
                .enumerate()
            {
                *way += played.conj() * gain[bin] * *doubt;
                let weight = 1.0 / (left[bin] + self.others[bin] + 1e-9);
                let seen = 0.5 * *doubt * played.norm_sqr() * weight;
                *doubt = keep * (1.0 - seen).max(0.0) * *doubt + (1.0 - keep) * way.norm_sqr();
            }
        }
        // Every part stands for one frame of sound; what the learning put into
        // the other half goes. In turns, as it is the dearest step.
        for _ in 0..4.min(self.parts.len()) {
            let part = &mut self.parts[self.next];
            let sound = self.fourier.sound(&part.way);
            let mut first = [0.0; FRAME];
            first.copy_from_slice(&sound[..FRAME]);
            *part.way = self.fourier.of(&first, &[0.0; FRAME]);
            self.next = (self.next + 1) % self.parts.len();
        }
        Found { echo, left }
    }
}
