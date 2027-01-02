//! How loud a recording is, and making it as loud as the others.
//!
//! The measure is that of broadcasting (ITU-R BS.1770-5): the sound goes
//! through the curve of a head and an ear, blocks of 400 ms are averaged, and
//! pauses do not count. The gain is one for the whole recording, so a voice
//! keeps its rise and fall; the few peaks it lifts too high are held by a
//! limiter that sees them coming.

/// Samples a second, for every sound here.
const RATE: usize = 48_000;

/// How loud a recording is made, in LUFS.
pub const TARGET: f32 = -18.0;
/// The most it is lifted, in dB: a whisper yes, an empty room no.
const MOST: f32 = 30.0;
/// The highest peak, one decibel under full.
pub(crate) const PEAK: f32 = 0.891;

/// A filter of second order: three weights of the input, two of the output.
struct Biquad([f64; 5], [f64; 2]);

impl Biquad {
    fn run(&mut self, x: f64) -> f64 {
        let Self([b0, b1, b2, a1, a2], [s1, s2]) = self;
        let y = *b0 * x + *s1;
        *s1 = *b1 * x - *a1 * y + *s2;
        *s2 = *b2 * x - *a2 * y;
        y
    }
}

/// The curve of a head and an ear (BS.1770-5, tables 1 and 2).
pub(crate) struct Hearing {
    head: Biquad,
    ear: Biquad,
}

impl Default for Hearing {
    fn default() -> Self {
        Self {
            head: Biquad(
                [
                    1.535_124_859_586_97,
                    -2.691_696_189_406_38,
                    1.198_392_810_852_85,
                    -1.690_659_293_182_41,
                    0.732_480_774_215_85,
                ],
                [0.0; 2],
            ),
            ear: Biquad(
                [1.0, -2.0, 1.0, -1.990_047_454_833_98, 0.990_072_250_366_21],
                [0.0; 2],
            ),
        }
    }
}

impl Hearing {
    /// The mean power of the next samples as one hears them.
    pub(crate) fn power(&mut self, sound: &[f32]) -> f64 {
        let squares = sound.iter().map(|x| {
            // A broken driver must not break the filter for good.
            let x = if x.is_finite() { f64::from(*x) } else { 0.0 };
            self.ear.run(self.head.run(x)).powi(2)
        });
        squares.sum::<f64>() / sound.len() as f64
    }
}

/// The loudness of a mono sound at 48 kHz in LUFS, or nothing if no part of it
/// is louder than -70.
pub fn measure(sound: &[f32]) -> Option<f32> {
    let mut hearing = Hearing::default();
    let parts: Vec<f64> = sound
        .chunks(RATE / 10)
        .map(|part| hearing.power(part))
        .collect();
    // Four parts make a block; a shorter sound is one block.
    let blocks: Vec<f64> = parts
        .windows(4.min(parts.len().max(1)))
        .map(|block| block.iter().sum::<f64>() / block.len() as f64)
        .collect();
    let loud = |power: f64| -0.691 + 10.0 * power.log10();
    let over = |least: f64| {
        let (sum, count) = blocks
            .iter()
            .filter(|power| loud(**power) > least)
            .fold((0.0, 0u32), |(sum, count), power| (sum + power, count + 1));
        (count > 0).then(|| loud(sum / f64::from(count)))
    };
    Some(over(over(-70.0)? - 10.0)? as f32)
}

/// Makes a recording as loud as the others.
pub fn settle(sound: &mut [f32]) {
    let Some(loud) = measure(sound) else { return };
    let gain = 10f32.powf((TARGET - loud).min(MOST) / 20.0);
    for sample in &mut *sound {
        *sample *= gain;
    }
    limit(sound);
}

/// Holds every peak under [`PEAK`]. The gain goes down within 5 ms before the
/// peak and comes back behind it, so nothing is cut off.
pub fn limit(sound: &mut [f32]) {
    const WIDE: usize = RATE / 200;
    if sound.iter().all(|x| x.abs() <= PEAK) {
        return;
    }
    let needed: Vec<f32> = sound.iter().map(|x| (PEAK / x.abs()).min(1.0)).collect();
    // The least gain needed in the next `WIDE` samples and the last ones, and
    // its mean over as many: it is never above what the middle one needs.
    let mut least = std::collections::VecDeque::<usize>::new();
    let mut held = vec![1.0f32; sound.len() + WIDE];
    for (at, held) in held.iter_mut().enumerate() {
        if let Some(now) = needed.get(at) {
            while least.back().is_some_and(|last| needed[*last] >= *now) {
                least.pop_back();
            }
            least.push_back(at);
        }
        while least.front().is_some_and(|first| first + WIDE < at) {
            least.pop_front();
        }
        *held = least.front().map_or(1.0, |first| needed[*first]);
    }
    let mut sum: f64 = held[..WIDE].iter().map(|x| f64::from(*x)).sum();
    for (at, sample) in sound.iter_mut().enumerate() {
        sum += f64::from(held[at + WIDE]);
        *sample *= (sum / (WIDE + 1) as f64) as f32;
        sum -= f64::from(held[at]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hertz: f32, size: f32, seconds: usize) -> Vec<f32> {
        (0..seconds * RATE)
            .map(|at| (at as f32 / RATE as f32 * hertz * std::f32::consts::TAU).sin() * size)
            .collect()
    }

    #[test]
    fn the_measure_is_the_standard_s() {
        // EBU Tech 3341: a tone of 1 kHz at -23 dBFS on two channels is
        // -23 LUFS; on one it is 3 dB less.
        let size = 10f32.powf(-23.0 / 20.0);
        let loud = measure(&tone(997.0, size, 5)).expect("a loud tone");
        assert!((loud + 26.0).abs() < 0.1, "{loud}");
        assert_eq!(measure(&vec![0.0; RATE]), None);
        assert_eq!(measure(&[]), None);
    }

    #[test]
    fn pauses_do_not_make_a_voice_quieter() {
        let mut sound = tone(997.0, 0.1, 4);
        let whole = measure(&sound).expect("a loud tone");
        sound.extend(vec![0.0; 20 * RATE]);
        let paused = measure(&sound).expect("a loud tone");
        assert!((whole - paused).abs() < 0.5, "{whole} and {paused}");
    }

    #[test]
    fn a_quiet_recording_comes_up_and_an_empty_room_hardly() {
        let mut quiet = tone(300.0, 0.01, 3);
        settle(&mut quiet);
        let loud = measure(&quiet).expect("a loud tone");
        assert!((loud - TARGET).abs() < 0.2, "{loud}");
        let mut room = tone(300.0, 0.0005, 3);
        settle(&mut room);
        assert!(room.iter().all(|x| x.abs() < 0.02));
    }

    #[test]
    fn a_peak_is_held_without_a_step() {
        let mut sound = tone(200.0, 0.1, 1);
        for (at, sample) in sound[20_000..20_050].iter_mut().enumerate() {
            *sample += 3.0 * (at as f32 / 50.0 * std::f32::consts::PI).sin();
        }
        let before = sound.clone();
        limit(&mut sound);
        assert!(sound.iter().all(|x| x.abs() <= PEAK + 1e-4));
        let gains: Vec<f32> = sound
            .iter()
            .zip(&before)
            .filter(|(_, b)| b.abs() > 1e-3)
            .map(|(a, b)| a / b)
            .collect();
        assert!(
            gains
                .windows(2)
                .all(|pair| (pair[0] - pair[1]).abs() < 0.02)
        );
        assert!(
            (sound[0] - before[0]).abs() < 1e-6 && (sound[47_000] - before[47_000]).abs() < 1e-6
        );
    }
}
