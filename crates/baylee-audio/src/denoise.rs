//! Takes noise out of a voice: `DeepFilterNet3` (Hendrik Schröter and others,
//! 2023) in an inference of our own.
//!
//! A frame is 10 ms at 48 kHz. Its spectrum goes through the network
//! ([`net`]), which answers with a gain for each of 32 bands and, below
//! 4.8 kHz, a complex filter over five frames that also brings back what the
//! noise covered. Both are applied to the frame two before the newest, so the
//! voice comes out [`Denoiser::DELAY`] samples late.

#![allow(
    clippy::inline_always,
    reason = "the loops take on the instruction set of the function they stand in"
)]

mod kernel;
mod net;
mod small;
pub(crate) mod spectrum;
mod weights;

use std::sync::{Arc, OnceLock};

use crate::echo::{Found, Rest};
use net::{Answer, BANDS, Heard, LOW, Net, TAPS, Weights};
use realfft::num_complex::Complex32;
use spectrum::{BINS, Spectrum, Stft};

/// Samples of a frame: 10 ms at 48 kHz.
pub const FRAME: usize = 480;

/// Frames the network looks ahead.
pub(crate) const AHEAD: usize = 2;

/// The weight of the past in the running means, one second long.
const KEEP: f32 = 0.99;

/// How much noise may be taken out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Strength {
    /// All of it.
    Full,
    /// At most this many decibels; the rest stays as a natural background.
    Limited(f32),
}

impl Strength {
    /// The part of the heard sound that is mixed back in.
    fn rest(self) -> f32 {
        match self {
            Self::Full => 0.0,
            Self::Limited(db) => 10f32.powf(-db.max(0.0) / 20.0),
        }
    }
}

/// The noise suppression of one voice.
pub struct Denoiser {
    weights: Arc<Weights>,
    net: Net,
    /// Of the sound the network listens to, and of the one it is applied to.
    analysed: Stft,
    applied: Stft,
    /// The last five spectra of the applied sound, the newest at `at`.
    past: Box<[Spectrum]>,
    at: usize,
    loudness: [f32; BANDS],
    size: [f32; LOW],
    strength: Strength,
}

impl Denoiser {
    /// Samples the voice comes out late: the frame overlap and the two frames
    /// looked ahead.
    pub const DELAY: usize = FRAME * (1 + AHEAD);

    /// The suppression of a voice that has not begun yet.
    pub fn new(strength: Strength) -> Self {
        /// Read by the first voice and kept: four megabytes, used by all.
        static WEIGHTS: OnceLock<Arc<Weights>> = OnceLock::new();
        let line = |from: f32, to: f32, at: usize, count: usize| {
            from + (to - from) * at as f32 / (count - 1) as f32
        };
        Self {
            weights: WEIGHTS.get_or_init(|| Arc::new(Weights::read())).clone(),
            net: Net::new(),
            analysed: Stft::new(),
            applied: Stft::new(),
            past: vec![[Complex32::ZERO; BINS]; TAPS].into_boxed_slice(),
            at: 0,
            loudness: std::array::from_fn(|band| line(-60.0, -90.0, band, BANDS)),
            size: std::array::from_fn(|bin| line(0.001, 0.0001, bin, LOW)),
            strength,
        }
    }

    /// Changes how much is taken out, from the next frame on.
    pub fn set_strength(&mut self, strength: Strength) {
        self.strength = strength;
    }

    /// Cleans a frame in place. Says how far the voice stands over the noise,
    /// in dB from -15 to 35.
    pub fn run(&mut self, frame: &mut [f32; FRAME]) -> f32 {
        let spectrum = self.analysed.forward(frame);
        let heard = self.hear(&spectrum);
        let answer = self.net.step(&self.weights, &heard);
        self.apply(&answer, &spectrum, true, 1.0, frame);
        answer.speech
    }

    /// Takes what is left of an echo out of the frame, then cleans it.
    pub fn run_after(&mut self, rest: &mut Rest, found: &Found, frame: &mut [f32; FRAME]) -> f32 {
        let mut spectrum = self.analysed.forward(frame);
        let open = rest.run(found, &mut spectrum);
        let heard = self.hear(&spectrum);
        let answer = self.net.step(&self.weights, &heard);
        self.apply(&answer, &spectrum, true, open, frame);
        answer.speech
    }

    /// Listens to `heard`, and applies what it answers to `frame`, which holds
    /// the same voice. `heard` may have been treated more roughly, as by the
    /// suppression of an echo: then the network tells voice from remains on
    /// it, and the voice comes from the gentler signal. The deep filter fits
    /// only the spectrum it was made for, so here the gains work alone.
    pub fn run_beside(&mut self, heard: &[f32; FRAME], frame: &mut [f32; FRAME]) -> f32 {
        let listened = self.analysed.forward(heard);
        let heard = self.hear(&listened);
        let answer = self.net.step(&self.weights, &heard);
        let spectrum = self.applied.forward(frame);
        self.apply(&answer, &spectrum, false, 1.0, frame);
        answer.speech
    }

    /// The network's view of a spectrum: every band's loudness and the low
    /// bins, both against their running mean.
    fn hear(&mut self, spectrum: &Spectrum) -> Heard {
        let mut heard = Heard {
            bands: spectrum::bands(spectrum),
            low: [[0.0; LOW]; 2],
        };
        for (value, mean) in heard.bands.iter_mut().zip(&mut self.loudness) {
            let loudness = 10.0 * (*value + 1e-10).log10();
            *mean = loudness * (1.0 - KEEP) + *mean * KEEP;
            *value = (loudness - *mean) / 40.0;
        }
        let [real, imaginary] = &mut heard.low;
        for (((bin, mean), real), imaginary) in
            spectrum.iter().zip(&mut self.size).zip(real).zip(imaginary)
        {
            *mean = bin.norm() * (1.0 - KEEP) + *mean * KEEP;
            // After a long silence the mean is zero; so is the bin then.
            let scale = if *mean > 0.0 {
                mean.sqrt().recip()
            } else {
                0.0
            };
            *real = bin.re * scale;
            *imaginary = bin.im * scale;
        }
        heard
    }

    /// Filters the frame two before this one and turns it back into sound.
    fn apply(
        &mut self,
        answer: &Answer,
        newest: &Spectrum,
        deep: bool,
        open: f32,
        out: &mut [f32; FRAME],
    ) {
        self.at = (self.at + 1) % TAPS;
        self.past[self.at] = *newest;
        // The oldest frame is number 0, the newest 4.
        let frame = |number: usize| &self.past[(self.at + 1 + number) % TAPS];
        let original = frame(TAPS - 1 - AHEAD);
        let mut clean = *original;
        spectrum::scale_bands(&mut clean, &answer.gains);
        if deep {
            for (bin, taps) in answer.filter.iter().enumerate() {
                clean[bin] = taps
                    .iter()
                    .enumerate()
                    .map(|(number, [re, im])| frame(number)[bin] * Complex32::new(*re, *im))
                    .sum();
            }
        }
        let rest = self.strength.rest();
        if rest > 0.0 {
            for (clean, original) in clean.iter_mut().zip(original) {
                *clean = *clean * (1.0 - rest) + original * rest;
            }
        }
        if open < 1.0 {
            for bin in &mut clean {
                *bin *= open;
            }
        }
        self.applied.backward(&mut clean, out);
    }
}
