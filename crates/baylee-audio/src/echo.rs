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

use crate::denoise::spectrum::{BANDS, Stft, WIDTHS};
use crate::denoise::{AHEAD, FRAME};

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
        for sample in &mut *self.sound {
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
    /// How many parts are cut to their frame each time.
    pub cut: usize,
    /// How much of the last sample is taken off each one before the filter,
    /// and given back behind it: voices and music fall off so steeply that
    /// their bass would otherwise leak over the treble.
    pub tilt: f32,

    /// How much smaller the doubt starts with each part.
    pub fall: f32,
}

impl Default for Learning {
    fn default() -> Self {
        Self {
            keep: 0.999,
            doubt: 0.03,
            others: 0.8,
            cut: 8,
            tilt: 0.9,

            fall: 0.9,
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
    /// The last samples before the tilt, and behind it.
    tilted: [f32; 2],
    straight: f32,
    others: Box<[f32; BINS]>,
    /// The part whose sound is cut to its frame next.
    next: usize,
}

/// What [`Canceller::run`] found out about a frame.
pub struct Found {
    /// The echo that was taken out.
    pub echo: [f32; FRAME],
}

impl Canceller {
    /// A filter that covers `frames` of 10 ms of delay and echo.
    pub fn new(frames: usize, learning: Learning) -> Self {
        let silence = || Box::new([Complex32::ZERO; BINS]);
        Self {
            fourier: Fourier::new(),
            learning,
            parts: (0..frames)
                .map(|part| Part {
                    way: silence(),
                    doubt: Box::new([learning.doubt * learning.fall.powi(part as i32); BINS]),
                })
                .collect(),
            played: (0..frames).map(|_| silence()).collect(),
            before: [0.0; FRAME],
            tilted: [0.0; 2],
            straight: 0.0,
            others: Box::new([1e-6; BINS]),
            next: 0,
        }
    }

    /// Takes the echo of `played` out of `frame`.
    pub fn run(&mut self, played: &[f32; FRAME], frame: &mut [f32; FRAME]) -> Found {
        let tilt = self.learning.tilt;
        let mut played = *played;
        for (last, sound) in self.tilted.iter_mut().zip([&mut played, &mut *frame]) {
            for sample in sound {
                // A broken driver must not break the filter for good.
                let now = if sample.is_finite() {
                    sample.clamp(-4.0, 4.0)
                } else {
                    0.0
                };
                *sample = now - tilt * *last;
                *last = now;
            }
        }
        let played = &played;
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
        for _ in 0..self.learning.cut.min(self.parts.len()) {
            let part = &mut self.parts[self.next];
            let sound = self.fourier.sound(&part.way);
            let mut first = [0.0; FRAME];
            first.copy_from_slice(&sound[..FRAME]);
            *part.way = self.fourier.of(&first, &[0.0; FRAME]);
            self.next = (self.next + 1) % self.parts.len();
        }
        for sample in frame {
            self.straight = *sample + tilt * self.straight;
            *sample = self.straight;
        }
        Found { echo }
    }
}

/// How a [`Rest`] weighs voice against echo.
#[derive(Clone, Copy, Debug)]
pub struct Weighing {
    /// How many times over the echo that is left counts.
    pub over: f32,
    /// The same for what moves in step with the echo.
    pub coherent: f32,
    /// The share of the last frame in the next one's ratio of voice to echo.
    pub past: f32,
    /// The least gain.
    pub floor: f32,
    /// How fast the leak is believed to grow and to shrink, in dB per frame.
    pub grow: f32,
    /// The same downwards.
    pub shrink: f32,
    /// How much of the echo still rings in the next frame.
    pub ring: f32,
    /// Below this ratio of voice to echo, in dB, nobody speaks here.
    pub shut: f32,
    /// Above this one somebody does.
    pub open: f32,
    /// How much of the door stays open from frame to frame.
    pub close: f32,
}

impl Default for Weighing {
    fn default() -> Self {
        Self {
            over: 2.0,
            coherent: 1.0,
            past: 0.6,
            floor: 0.01,
            grow: 0.05,
            shrink: 0.5,
            ring: 0.3,
            shut: -3.0,
            open: 3.0,
            close: 0.985,
        }
    }
}

/// Holds down the echo the filter could not take: the speaker's distortion, the
/// end of the tail, and everything while the way is being learnt again.
///
/// Two signs tell it. What is left moves in step with the echo that was taken
/// out, bin by bin, as long as it comes from the same sound and the way is
/// wrong: that share is seen within a tenth of a second. And every band leaks a
/// steady share of its echo, seen in the quiet moments of the near voice.
pub struct Rest {
    stft: Stft,
    weighing: Weighing,
    /// The means of error times echo, and of both powers.
    cross: Box<Spectrum>,
    error: Box<[f32; BINS]>,
    echo: Box<[f32; BINS]>,
    ringing: Box<[f32; BINS]>,
    /// What each band leaks, in dB under the echo.
    leak: [f32; BANDS],
    voice: Box<[f32; BINS]>,
    /// The means of voice and echo where voices are, and how far the door
    /// stands open for them.
    near: f32,
    far: f32,
    door: f32,
    doors: [f32; 1 + AHEAD],
}

/// The bins that decide whether somebody speaks: 300 Hz to 6 kHz.
const SPOKEN: std::ops::Range<usize> = 6..120;

impl Rest {
    /// A suppression that has heard nothing yet.
    pub fn new(weighing: Weighing) -> Self {
        Self {
            stft: Stft::new(),
            weighing,
            cross: Box::new([Complex32::ZERO; BINS]),
            error: Box::new([0.0; BINS]),
            echo: Box::new([0.0; BINS]),
            ringing: Box::new([0.0; BINS]),
            leak: [-10.0; BANDS],
            voice: Box::new([0.0; BINS]),
            near: 0.0,
            far: 0.0,
            door: 1.0,
            doors: [1.0; 1 + AHEAD],
        }
    }

    /// Takes the rest of `found`'s echo out of the spectrum of its frame. Says
    /// how much of the voice that comes out now may be heard.
    pub(crate) fn run(&mut self, found: &Found, spectrum: &mut Spectrum) -> f32 {
        const SLOW: f32 = 0.85;
        let way = self.weighing;
        let echo = self.stft.forward(&found.echo);
        for bin in 0..BINS {
            let (error, echo) = (spectrum[bin], echo[bin]);
            self.cross[bin] = self.cross[bin] * SLOW + error * echo.conj() * (1.0 - SLOW);
            self.error[bin] = self.error[bin] * SLOW + error.norm_sqr() * (1.0 - SLOW);
            self.echo[bin] = self.echo[bin] * SLOW + echo.norm_sqr() * (1.0 - SLOW);
            self.ringing[bin] = echo.norm_sqr().max(self.ringing[bin] * way.ring);
        }
        let mut from = 0;
        let (mut near, mut far) = (0.0, 0.0);
        for (leak, width) in self.leak.iter_mut().zip(WIDTHS) {
            let band = from..from + width;
            from += width;
            let mean = |of: &dyn Fn(usize) -> f32| band.clone().map(of).sum::<f32>() / width as f32;
            let error = mean(&|bin| spectrum[bin].norm_sqr());
            let ringing = mean(&|bin| self.ringing[bin]);
            // Only an echo that could be heard says anything about its leak.
            if ringing > 1e-9 {
                let now = 10.0 * ((error + 1e-12) / ringing).log10();
                *leak = if now < *leak {
                    now.max(*leak - way.shrink)
                } else {
                    now.min(*leak + way.grow)
                }
                .clamp(-60.0, 0.0);
            }
            let leak = way.over * 10f32.powf(*leak / 10.0);
            // The share in step, over the band, less what chance would give.
            let (mut both, mut alone) = (0.0, 0.0);
            for bin in band.clone() {
                both += self.cross[bin].norm_sqr() / (self.echo[bin] + 1e-12);
                alone += self.error[bin];
            }
            let step = ((both / (alone + 1e-12) - 0.15) / 0.85).clamp(0.0, 1.0);
            for bin in band {
                let power = spectrum[bin].norm_sqr();
                let echo = leak * self.ringing[bin] + way.coherent * step * self.error[bin] + 1e-12;
                let ratio = way.past * self.voice[bin] / echo
                    + (1.0 - way.past) * (power / echo - 1.0).max(0.0);
                let gain = (ratio / (1.0 + ratio)).max(way.floor);
                spectrum[bin] *= gain;
                self.voice[bin] = power * gain * gain;
                if SPOKEN.contains(&bin) {
                    near += self.voice[bin];
                    far += echo;
                }
            }
        }
        // While only the other side talks, what slips through is no voice.
        self.near = self.near * 0.7 + near * 0.3;
        self.far = self.far * 0.7 + far * 0.3;
        let ratio = 10.0 * ((self.near + 1e-12) / (self.far + 1e-12)).log10();
        let door = ((ratio - way.shut) / (way.open - way.shut)).clamp(0.0, 1.0);
        self.door = door.max(self.door * way.close);
        // The voice comes out two frames late, so a word that opens the door
        // now still finds it open.
        self.doors.rotate_right(1);
        self.doors[0] = self.door;
        let door = self.doors.into_iter().fold(0.0, f32::max);
        way.floor.powf(1.0 - door)
    }
}
