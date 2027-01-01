//! Plays a recording faster or slower in the same voice.
//!
//! Pieces of 15 ms are laid over each other (WSOLA, Verhelst and Hertz 1993).
//! Each is taken from where the speed says, moved by up to 10 ms to where it
//! best goes on from the last one. At the plain speed that is the sound itself,
//! sample for sample.

/// Samples of a piece, and of the fade into the next one.
pub const PIECE: usize = 720;
/// How far a piece may be moved to fit.
const MOVE: usize = 480;

/// A place in a recording that is being played.
pub struct Stretch {
    /// Where the speed has got to, and where the last piece was taken.
    at: f64,
    last: Option<usize>,
    out: [f32; PIECE],
}

impl Stretch {
    /// Starts at this sample.
    pub fn new(at: usize) -> Self {
        Self {
            at: at as f64,
            last: None,
            out: [0.0; PIECE],
        }
    }

    /// The sample that is being played.
    pub fn at(&self) -> usize {
        self.at as usize
    }

    /// The next 15 ms at this speed (0.5 to 3), or nothing after the end.
    pub fn next(&mut self, sound: &[i16], speed: f32) -> Option<&[f32; PIECE]> {
        let here = self.at as usize;
        if here >= sound.len() {
            return None;
        }
        let sample = |at: usize| f32::from(sound.get(at).copied().unwrap_or(0)) / 32_768.0;
        // What would follow if the last piece just went on.
        let onward = self.last.map(|last| last + PIECE);
        let from = match onward {
            Some(onward) if onward != here => best(sound, onward, here),
            _ => here,
        };
        let onward = onward.unwrap_or(from);
        for (at, out) in self.out.iter_mut().enumerate() {
            let past = (at as f32 + 0.5) / PIECE as f32;
            let fade = 0.5 - 0.5 * (past * std::f32::consts::PI).cos();
            let (old, new) = (sample(onward + at), sample(from + at));
            *out = old + (new - old) * fade;
        }
        self.last = Some(from);
        self.at += PIECE as f64 * f64::from(speed.clamp(0.5, 3.0));
        Some(&self.out)
    }
}

/// The place around `here` whose sound is most like the one at `onward`.
fn best(sound: &[i16], onward: usize, here: usize) -> usize {
    let sample = |at: usize| f32::from(sound.get(at).copied().unwrap_or(0));
    // How alike two places are, from every `thin`-th sample.
    let alike = |place: usize, thin: usize| {
        let (mut both, mut power) = (0.0, 1.0);
        for at in (0..PIECE).step_by(thin) {
            let (a, b) = (sample(onward + at), sample(place + at));
            both += a * b;
            power += b * b;
        }
        both / f32::sqrt(power)
    };
    let pick = |places: &mut dyn Iterator<Item = usize>, thin: usize| {
        places
            .map(|place| (place, alike(place, thin)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(here, |(place, _)| place)
    };
    let coarse = pick(&mut (here.saturating_sub(MOVE)..=here + MOVE).step_by(6), 6);
    pick(&mut (coarse.saturating_sub(5)..=coarse + 5), 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(seconds: usize) -> Vec<i16> {
        (0..seconds * 48_000)
            .map(|at| {
                let time = at as f32 / 48_000.0;
                let tones = [1.0f32, 2.0, 3.0, 5.0];
                let sum: f32 = tones
                    .iter()
                    .map(|n| (time * 140.0 * n * std::f32::consts::TAU).sin() / n)
                    .sum();
                (sum * 6000.0) as i16
            })
            .collect()
    }

    fn played(sound: &[i16], speed: f32) -> Vec<f32> {
        let mut stretch = Stretch::new(0);
        let mut out = vec![];
        while let Some(piece) = stretch.next(sound, speed) {
            out.extend_from_slice(piece);
        }
        out
    }

    /// Crossings of zero upwards, a second.
    fn pitch(sound: &[f32]) -> f32 {
        let count = sound
            .windows(2)
            .filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0)
            .count();
        count as f32 * 48_000.0 / sound.len() as f32
    }

    #[test]
    fn at_the_plain_speed_it_is_the_recording() {
        let sound = voice(1);
        let out = played(&sound, 1.0);
        for (out, sound) in out.iter().zip(&sound) {
            assert!((out - f32::from(*sound) / 32_768.0).abs() < 1e-6);
        }
    }

    #[test]
    fn faster_is_shorter_in_the_same_voice() {
        let sound = voice(3);
        let plain = pitch(&played(&sound, 1.0));
        for speed in [0.75, 1.5, 2.0] {
            let out = played(&sound, speed);
            let length = out.len() as f32 / sound.len() as f32 * speed;
            assert!((length - 1.0).abs() < 0.02, "{speed}: {length}");
            let found = pitch(&out[..out.len() - 2 * PIECE]);
            assert!(
                (found / plain - 1.0).abs() < 0.02,
                "{speed}: {found} for {plain}"
            );
            // No step between two pieces.
            let most = out
                .windows(2)
                .map(|pair| (pair[0] - pair[1]).abs())
                .fold(0.0, f32::max);
            assert!(most < 0.05, "{speed}: {most}");
        }
    }

    #[test]
    fn the_end_and_an_empty_recording_are_quiet() {
        assert!(Stretch::new(0).next(&[], 1.0).is_none());
        assert!(Stretch::new(5).next(&[1; 5], 2.0).is_none());
        let mut near = Stretch::new(4);
        assert!(near.next(&[i16::MAX; 5], 3.0).is_some());
        assert!(near.next(&[i16::MAX; 5], 3.0).is_none());
    }
}
