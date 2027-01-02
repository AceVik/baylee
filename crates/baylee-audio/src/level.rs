//! Keeps a voice equally loud while it is spoken, near the microphone or far
//! from it.
//!
//! A call knows nothing of what will be said, so the gain follows what has
//! been: only while somebody speaks, quickly at first and then so slowly that
//! a voice keeps its rise and fall. It never lifts what is left of the room
//! over a whisper. Peaks are held within the frame, so nothing is delayed.

use crate::{
    denoise::FRAME,
    loudness::{Hearing, PEAK, TARGET},
};

/// The most a voice is lifted and lowered, in dB.
const LIFT: f32 = 30.0;
const LOWER: f32 = -14.0;
/// How loud the room behind the voice may become, in LUFS.
const ROOM: f32 = -58.0;
/// From here on the cleaned sound counts as somebody speaking, in dB over the
/// noise and in LUFS.
const SPOKEN: f32 = 5.0;
const LEAST: f32 = -62.0;
/// The share of the past in the mean loudness of the voice: three seconds of
/// it count.
const KEEP: f32 = 0.9967;
/// Frames of a voice until the gain moves at all, and until it is sure.
const HEARD: f32 = 12.0;
const SURE: f32 = 120.0;
/// The most the gain moves in a frame, in dB, before it is sure and after.
const QUICK: f32 = 0.3;
const SLOW: f32 = 0.04;
/// The same for what is known of the room, whose first second counts more.
const RISE: f32 = 0.1;
const FALL: f32 = 0.5;
const FIRST: f32 = 10.0;
/// Pieces a frame is looked at in for its peaks.
const PIECE: usize = FRAME / 8;
/// How much of the way back to one the limiter goes in each piece: half of it
/// in 50 ms.
const BACK: f32 = 0.017;

/// The gain of one voice.
pub struct Leveller {
    hearing: Hearing,
    /// The power of the voice, and how many frames of it that is.
    voice: f32,
    heard: f32,
    /// How loud it is when nobody speaks, in LUFS.
    room: f32,
    listened: u8,
    gain: f32,
    /// What the last frame ended with.
    applied: f32,
    held: f32,
}

impl Leveller {
    /// Begins with the gain, in dB, that the microphone had the last time.
    pub fn new(gain: f32) -> Self {
        let gain = if gain.is_finite() {
            gain.clamp(LOWER, LIFT)
        } else {
            0.0
        };
        Self {
            hearing: Hearing::default(),
            voice: 0.0,
            heard: 0.0,
            room: -90.0,
            listened: 0,
            gain,
            applied: linear(gain),
            held: 1.0,
        }
    }

    /// The gain now, in dB.
    pub fn gain(&self) -> f32 {
        self.gain
    }

    /// Makes a cleaned frame as loud as it should be. `speech` is what the
    /// [denoiser](crate::denoise::Denoiser::run) said of it.
    pub fn run(&mut self, frame: &mut [f32; FRAME], speech: f32) {
        let power = self.hearing.power(frame) as f32;
        if speech >= SPOKEN && loud(power) > LEAST {
            self.voice = self.voice * KEEP + power;
            self.heard = self.heard * KEEP + 1.0;
            if self.heard >= HEARD {
                self.follow();
            }
        } else if speech < 0.0 {
            // The end of a word still sounds here, so it rises slowly.
            let first = if self.listened < 100 { FIRST } else { 1.0 };
            self.listened = self.listened.saturating_add(1);
            self.room += (loud(power) - self.room).clamp(-FALL * first, RISE * first);
        }
        let gain = linear(self.gain);
        self.apply(frame, gain);
    }

    fn follow(&mut self) {
        let room = (ROOM - self.room).max(0.0);
        let aim = (TARGET - loud(self.voice / self.heard)).clamp(LOWER, LIFT.min(room));
        let step = if self.heard < SURE { QUICK } else { SLOW };
        self.gain += (aim - self.gain).clamp(-step, step);
    }

    fn apply(&mut self, frame: &mut [f32; FRAME], gain: f32) {
        let begun = self.applied;
        for (at, sample) in frame.iter_mut().enumerate() {
            if !sample.is_finite() {
                *sample = 0.0;
            }
            *sample *= begun + (gain - begun) * (at + 1) as f32 / FRAME as f32;
        }
        self.applied = gain;
        for piece in frame.as_chunks_mut::<PIECE>().0 {
            let peak = piece.iter().fold(0.0f32, |most, x| most.max(x.abs()));
            let needed = if peak > PEAK { PEAK / peak } else { 1.0 };
            let (from, to) = (self.held, needed.min(self.held + (1.0 - self.held) * BACK));
            for (at, sample) in piece.iter_mut().enumerate() {
                let held = from + (to - from) * (at + 1) as f32 / PIECE as f32;
                // Only the first peak of a sudden sound gets this far.
                *sample = (*sample * held).clamp(-PEAK, PEAK);
            }
            self.held = to;
        }
    }
}

fn loud(power: f32) -> f32 {
    -0.691 + 10.0 * power.max(1e-12).log10()
}

fn linear(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loudness::measure;

    const RATE: f32 = 48_000.0;

    /// A made-up voice, a second of it and a second of nothing in turn.
    fn voice(frame: usize, size: f32) -> ([f32; FRAME], f32) {
        if frame / 100 % 2 == 1 {
            return ([0.0; FRAME], -15.0);
        }
        let sound = std::array::from_fn(|at| {
            let t = (frame * FRAME + at) as f32 / RATE;
            let swell = 0.6 + 0.4 * (t * 19.0).sin();
            let tone = |k: i32| (std::f32::consts::TAU * 150.0 * k as f32 * t).sin() / k as f32;
            size * swell * (1..9).map(tone).sum::<f32>()
        });
        (sound, 20.0)
    }

    fn levelled(level: &mut Leveller, size: f32, frames: std::ops::Range<usize>) -> Vec<f32> {
        let mut out = Vec::new();
        for at in frames {
            let (mut frame, speech) = voice(at, size);
            level.run(&mut frame, speech);
            out.extend(frame);
        }
        out
    }

    #[test]
    fn near_and_far_voices_become_equally_loud() {
        for size in [0.01, 0.03, 0.15, 0.6] {
            let mut level = Leveller::new(0.0);
            levelled(&mut level, size, 0..600);
            let sound = levelled(&mut level, size, 600..1000);
            let now = measure(&sound).expect("a voice");
            assert!((now - TARGET).abs() < 2.0, "{size}: {now}");
            assert!(sound.iter().all(|x| x.abs() <= PEAK));
        }
    }

    #[test]
    fn most_of_the_way_is_gone_in_the_first_second() {
        let mut level = Leveller::new(0.0);
        let size = 0.02;
        levelled(&mut level, size, 0..100);
        let soon = level.gain();
        levelled(&mut level, size, 100..1500);
        assert!(level.gain() > 10.0, "{}", level.gain());
        assert!(level.gain() - soon < 4.0, "{soon} {}", level.gain());
    }

    #[test]
    fn pauses_and_noise_change_nothing() {
        let mut level = Leveller::new(0.0);
        levelled(&mut level, 0.05, 0..500);
        let before = level.gain();
        for at in 0..1000 {
            let mut frame = [0.004 * if at % 2 == 0 { 1.0 } else { -1.0 }; FRAME];
            level.run(&mut frame, -12.0);
        }
        assert_eq!(level.gain().to_bits(), before.to_bits());
    }

    #[test]
    fn a_loud_room_is_not_lifted_with_the_voice() {
        let mut level = Leveller::new(0.0);
        for at in 0..1000 {
            let (mut frame, speech) = voice(at, 0.01);
            for (at, sample) in frame.iter_mut().enumerate() {
                // -48 LUFS or so.
                *sample += 0.005 * (at as f32 * 0.1).sin();
            }
            level.run(&mut frame, speech);
        }
        assert!(level.gain() < 1.0, "{}", level.gain());
    }

    #[test]
    fn a_shout_is_held_and_nothing_jumps() {
        let mut level = Leveller::new(0.0);
        levelled(&mut level, 0.03, 0..300);
        let lifted = linear(level.gain());
        let shout = levelled(&mut level, 0.9, 400..500);
        assert!(shout.iter().all(|x| x.abs() <= PEAK));
        let plain: Vec<f32> = (400..500).flat_map(|at| voice(at, 0.9).0).collect();
        let steepest = |sound: &[f32]| {
            let steps = sound.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            steps.fold(0.0f32, f32::max)
        };
        assert!(steepest(&shout) <= 1.05 * lifted * steepest(&plain));
    }

    #[test]
    fn nonsense_does_not_stay() {
        let mut level = Leveller::new(f32::NAN);
        let mut frame = [f32::NAN; FRAME];
        level.run(&mut frame, 20.0);
        assert!(frame.iter().all(|x| x.is_finite()));
        let sound = levelled(&mut level, 0.05, 0..600);
        let now = measure(&sound[300 * FRAME..]).expect("a voice");
        assert!((now - TARGET).abs() < 3.0, "{now}");
    }
}
