//! Between sound and spectrum, as the network was trained: frames of 960
//! samples, half of them new, under the Vorbis window.

use std::f64::consts::PI;
use std::sync::Arc;

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

use super::FRAME;
pub use super::net::BANDS;

const WINDOW: usize = 2 * FRAME;
pub const BINS: usize = FRAME + 1;

pub type Spectrum = [Complex32; BINS];

/// How many bins each band takes, on the scale of hearing. The network's
/// original computes them from 24.7 * 9.265 and a least width of two.
pub const WIDTHS: [usize; BANDS] = [
    2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 5, 5, 7, 7, 8, 10, 12, 13, 15, 18, 20, 24, 28, 31, 37,
    42, 50, 56, 67,
];

/// The mean power of each band.
pub fn bands(spectrum: &Spectrum) -> [f32; BANDS] {
    let mut rest = spectrum.as_slice();
    WIDTHS.map(|width| {
        let (band, after) = rest.split_at(width);
        rest = after;
        band.iter().map(Complex32::norm_sqr).sum::<f32>() / width as f32
    })
}

/// Every band times its gain.
pub fn scale_bands(spectrum: &mut Spectrum, gains: &[f32; BANDS]) {
    let mut rest = spectrum.as_mut_slice();
    for (width, gain) in WIDTHS.into_iter().zip(gains) {
        let (band, after) = rest.split_at_mut(width);
        for bin in band {
            *bin *= gain;
        }
        rest = after;
    }
}

/// A running transform there and back.
pub struct Stft {
    there: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    window: Box<[f32; WINDOW]>,
    /// The half frame before, and what the last one left to add.
    before: [f32; FRAME],
    left: [f32; FRAME],
    sound: Box<[f32; WINDOW]>,
    scratch: Vec<Complex32>,
}

impl Stft {
    pub fn new() -> Self {
        let mut planner = RealFftPlanner::new();
        let there = planner.plan_fft_forward(WINDOW);
        let back = planner.plan_fft_inverse(WINDOW);
        let scratch = there.get_scratch_len().max(back.get_scratch_len());
        Self {
            window: Box::new(std::array::from_fn(|at| {
                let sine = (0.5 * PI * (at as f64 + 0.5) / FRAME as f64).sin();
                (0.5 * PI * sine * sine).sin() as f32
            })),
            before: [0.0; FRAME],
            left: [0.0; FRAME],
            sound: Box::new([0.0; WINDOW]),
            scratch: vec![Complex32::ZERO; scratch],
            there,
            back,
        }
    }

    /// The spectrum of this frame and the one before.
    pub fn forward(&mut self, frame: &[f32; FRAME]) -> Spectrum {
        let (first, second) = self.sound.split_at_mut(FRAME);
        let (rise, fall) = self.window.split_at(FRAME);
        for ((out, sample), window) in first.iter_mut().zip(&self.before).zip(rise) {
            *out = sample * window;
        }
        for ((out, sample), window) in second.iter_mut().zip(frame).zip(fall) {
            *out = sample * window;
        }
        self.before = *frame;
        let mut spectrum = [Complex32::ZERO; BINS];
        // The lengths are the plan's own, which is all it can refuse.
        let done = self.there.process_with_scratch(
            self.sound.as_mut_slice(),
            &mut spectrum,
            &mut self.scratch,
        );
        debug_assert!(done.is_ok());
        for bin in &mut spectrum {
            *bin *= 1.0 / WINDOW as f32;
        }
        spectrum
    }

    /// The sound of a spectrum, overlapped with the one before. Leaves
    /// `spectrum` in disorder.
    pub fn backward(&mut self, spectrum: &mut Spectrum, out: &mut [f32; FRAME]) {
        // A real sound has no imaginary part at either end.
        spectrum[0].im = 0.0;
        spectrum[BINS - 1].im = 0.0;
        let done =
            self.back
                .process_with_scratch(spectrum, self.sound.as_mut_slice(), &mut self.scratch);
        debug_assert!(done.is_ok());
        for (sample, window) in self.sound.iter_mut().zip(self.window.iter()) {
            *sample *= window;
        }
        let (first, second) = self.sound.split_at(FRAME);
        for ((out, now), left) in out.iter_mut().zip(first).zip(&self.left) {
            *out = now + left;
        }
        self.left.copy_from_slice(second);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_and_back_is_the_sound_one_frame_later() {
        let mut stft = Stft::new();
        let sound: Vec<f32> = (0..FRAME * 6)
            .map(|at| (at as f32 * 0.07).sin() * 0.4)
            .collect();
        let mut back = Vec::new();
        for frame in sound.as_chunks::<FRAME>().0 {
            let mut spectrum = stft.forward(frame);
            let mut out = [0.0; FRAME];
            stft.backward(&mut spectrum, &mut out);
            back.extend(out);
        }
        for (at, (found, sent)) in back[FRAME..].iter().zip(&sound).enumerate() {
            assert!((found - sent).abs() < 1e-5, "sample {at}: {found}, {sent}");
        }
    }

    #[test]
    fn the_bands_cover_the_spectrum() {
        assert_eq!(WIDTHS.iter().sum::<usize>(), BINS);
        let mut spectrum = [Complex32::new(3.0, 4.0); BINS];
        assert!(
            bands(&spectrum)
                .iter()
                .all(|power| (power - 25.0).abs() < 1e-4)
        );
        scale_bands(&mut spectrum, &[0.5; BANDS]);
        assert!(spectrum.iter().all(|bin| (bin.norm() - 2.5).abs() < 1e-6));
    }
}
