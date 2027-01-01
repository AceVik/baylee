//! Turns a sound from one number of samples a second into another.
//!
//! Devices record and play at 44.1, 48, 96 or 16 kHz, and no two of them keep
//! exactly the same time. Every sample that comes out is the sum of the ones
//! around it under a windowed sinc (Kaiser, 90 dB), cut below half the lower
//! of both rates, so nothing folds back into the voice. The step may change
//! while the sound runs ([`Resampler::set_speed`]), which is how a call keeps
//! two clocks together.

use std::f64::consts::PI;

/// Zero crossings of the sinc on each side.
const REACH: usize = 32;
/// Places between two samples the curve is known at; in between it is a line.
const PLACES: usize = 512;
/// The window's form, for 90 dB.
const KAISER: f64 = 9.0;

/// The change of one mono sound's rate.
pub struct Resampler {
    /// Samples of the input for one of the output, without the speed.
    ratio: f64,
    step: f64,
    /// Samples on each side that count.
    reach: usize,
    /// `PLACES + 1` rows of `2 * reach` weights.
    curve: Box<[f32]>,
    /// The input that is still needed, and where in it the next sample lies.
    input: Vec<f32>,
    at: f64,
}

impl Resampler {
    /// From one rate to another, both above zero.
    pub fn new(from: u32, to: u32) -> Self {
        let ratio = f64::from(from.max(1)) / f64::from(to.max(1));
        // A lower rate takes a longer curve and a deeper cut.
        let wide = ratio.max(1.0);
        let reach = (REACH as f64 * wide).ceil() as usize;
        // Half the transition of the window lies above the cut.
        let cut = (1.0 - 0.09) / wide;
        let weight = |away: f64| {
            let at = away / reach as f64;
            if at.abs() >= 1.0 {
                return 0.0;
            }
            let sinc = if away == 0.0 {
                cut
            } else {
                (PI * cut * away).sin() / (PI * away)
            };
            sinc * bessel(KAISER * (1.0 - at * at).sqrt()) / bessel(KAISER)
        };
        let mut curve = Vec::with_capacity((PLACES + 1) * 2 * reach);
        for place in 0..=PLACES {
            let past = place as f64 / PLACES as f64;
            let row: Vec<f64> = (0..2 * reach)
                .map(|tap| weight(tap as f64 - (reach - 1) as f64 - past))
                .collect();
            // Silence stays silence and a constant a constant at every place.
            let sum: f64 = row.iter().sum();
            curve.extend(row.iter().map(|weight| (weight / sum) as f32));
        }
        Self {
            ratio,
            step: ratio,
            reach,
            curve: curve.into(),
            input: vec![0.0; reach - 1],
            at: (reach - 1) as f64,
        }
    }

    /// Lets the input run this much faster than its rate says, by up to one
    /// part in a hundred.
    pub fn set_speed(&mut self, speed: f64) {
        self.step = self.ratio * speed.clamp(0.99, 1.01);
    }

    /// How many samples of the input the output lies behind it.
    pub fn delay(&self) -> usize {
        self.reach
    }

    /// Takes the next samples in and appends what they give to `out`.
    pub fn run(&mut self, input: &[f32], out: &mut Vec<f32>) {
        self.input.extend_from_slice(input);
        let taps = 2 * self.reach;
        loop {
            let whole = self.at as usize;
            let first = whole + 1 - self.reach;
            let Some(sound) = self.input.get(first..first + taps) else {
                break;
            };
            let place = (self.at - whole as f64) * PLACES as f64;
            let row = (place as usize).min(PLACES - 1);
            let past = (place - row as f64) as f32;
            let (low, high) = self.curve[row * taps..][..2 * taps].split_at(taps);
            let mut sums = [[0.0f32; 8]; 2];
            let groups = low.as_chunks::<8>().0.iter().zip(high.as_chunks::<8>().0);
            for ((low, high), sound) in groups.zip(sound.as_chunks::<8>().0) {
                for at in 0..8 {
                    sums[0][at] += low[at] * sound[at];
                    sums[1][at] += high[at] * sound[at];
                }
            }
            let done = taps / 8 * 8;
            let [mut a, mut b] = sums.map(|sum| sum.iter().sum::<f32>());
            for at in done..taps {
                a += low[at] * sound[at];
                b += high[at] * sound[at];
            }
            out.push(a + (b - a) * past);
            self.at += self.step;
        }
        let spent = (self.at as usize + 1 - self.reach).min(self.input.len());
        self.input.drain(..spent);
        self.at -= spent as f64;
    }
}

/// The modified Bessel function of order zero.
fn bessel(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..40 {
        term *= (x / 2.0 / f64::from(k)).powi(2);
        sum += term;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: f64, hertz: f64, samples: usize) -> Vec<f32> {
        (0..samples)
            .map(|at| (at as f64 / rate * hertz * 2.0 * PI).sin() as f32 * 0.5)
            .collect()
    }

    fn turned(from: u32, to: u32, hertz: f64) -> Vec<f32> {
        let sound = tone(f64::from(from), hertz, from as usize);
        let mut resampler = Resampler::new(from, to);
        let mut out = vec![];
        for part in sound.chunks(441) {
            resampler.run(part, &mut out);
        }
        out
    }

    #[test]
    fn a_tone_stays_the_tone_at_every_device_rate() {
        for (from, to) in [
            (44_100, 48_000),
            (48_000, 48_000),
            (96_000, 48_000),
            (16_000, 48_000),
            (48_000, 44_100),
        ] {
            let out = turned(from, to, 1000.0);
            let wanted = tone(f64::from(to), 1000.0, out.len());
            let short = to as usize - out.len();
            assert!(short < 400, "{from} to {to}: {short} samples short");
            for (at, (out, wanted)) in out.iter().zip(&wanted).enumerate().skip(400) {
                assert!(
                    (out - wanted).abs() < 5e-4,
                    "{from} to {to} at {at}: {out} for {wanted}"
                );
            }
        }
    }

    #[test]
    fn what_the_lower_rate_cannot_hold_does_not_fold_back() {
        let out = turned(48_000, 16_000, 11_000.0);
        let loud = out[200..].iter().fold(0.0f32, |most, x| most.max(x.abs()));
        assert!(loud < 2e-4, "{loud}");
    }

    #[test]
    fn a_faster_clock_gives_fewer_samples() {
        let mut resampler = Resampler::new(48_000, 48_000);
        resampler.set_speed(1.001);
        let mut out = vec![];
        resampler.run(&vec![0.25; 480_000], &mut out);
        assert!((479_400..479_600).contains(&out.len()), "{}", out.len());
        assert!(out[100..].iter().all(|x| (x - 0.25).abs() < 1e-5));
    }
}
