//! The echo removal on made-up sounds and rooms.

#![allow(clippy::cast_precision_loss, reason = "a sound of seconds")]

use baylee_audio::denoise::{Denoiser, FRAME, Strength};
use baylee_audio::echo::{Canceller, Learning, Rest, Weighing};

/// Chance without a clock: numbers between -1 and 1.
struct Chance(u32);

impl Chance {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 8_388_608.0 - 1.0
    }
}

/// Something like speech: bursts of a falling spectrum, `pace` a second.
fn babble(seconds: usize, pace: f32, seed: u32) -> Vec<f32> {
    let mut chance = Chance(seed);
    let mut low = 0.0;
    (0..seconds * 48_000)
        .map(|at| {
            low += 0.15 * (chance.next() - low);
            let swell = (at as f32 / 48_000.0 * pace * std::f32::consts::PI).sin();
            low * swell.powi(4) * 0.8
        })
        .collect()
}

/// The sound after a made-up room: late, with walls and a tail.
fn in_a_room(sound: &[f32], seed: u32) -> Vec<f32> {
    let mut chance = Chance(seed);
    let mut way = vec![(2400, 0.5)];
    way.extend((0..60).map(|wall| {
        let late = 2450 + wall * 90 + (chance.next().abs() * 80.0) as usize;
        (late, 0.15 * chance.next() * 0.95f32.powi(wall as i32))
    }));
    (0..sound.len())
        .map(|at| {
            let heard = way.iter().filter(|(late, _)| *late <= at);
            heard.map(|(late, size)| sound[at - late] * size).sum()
        })
        .collect()
}

fn power(sound: &[f32]) -> f32 {
    10.0 * (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32 + 1e-12).log10()
}

fn frames(sound: &[f32]) -> &[[f32; FRAME]] {
    sound.as_chunks().0
}

fn cancel(played: &[f32], heard: &[f32]) -> Vec<f32> {
    let mut canceller = Canceller::new(32, Learning::default());
    let mut out = heard.to_vec();
    for (played, frame) in frames(played).iter().zip(out.as_chunks_mut().0) {
        canceller.run(played, frame);
    }
    out
}

#[test]
fn an_echo_goes() {
    let played = babble(6, 3.0, 7);
    let echo = in_a_room(&played, 3);
    let out = cancel(&played, &echo);
    let last = 4 * 48_000..;
    let gone = power(&echo[last.clone()]) - power(&out[last]);
    assert!(gone > 30.0, "only {gone} dB");
}

#[test]
fn a_voice_over_the_echo_stays() {
    let played = babble(8, 3.0, 7);
    let echo = in_a_room(&played, 3);
    let voice = babble(8, 2.3, 99);
    let both: Vec<f32> = voice.iter().zip(&echo).map(|(a, b)| a + b).collect();
    let out = cancel(&played, &both);
    let last = 5 * 48_000..;
    let wrong: Vec<f32> = out.iter().zip(&voice).map(|(a, b)| a - b).collect();
    let gone = power(&echo[last.clone()]) - power(&wrong[last]);
    assert!(gone > 12.0, "only {gone} dB less stand against the voice");
}

#[test]
fn without_an_echo_the_sound_passes_untouched() {
    let voice = babble(2, 2.3, 99);
    let out = cancel(&vec![0.0; voice.len()], &voice);
    for (out, voice) in out.iter().zip(&voice) {
        assert!((out - voice).abs() < 1e-4, "{out} for {voice}");
    }
}

#[test]
fn it_learns_a_new_way() {
    let played = babble(12, 3.0, 7);
    let (mut echo, other) = (in_a_room(&played, 3), in_a_room(&played, 1234));
    let half = echo.len() / 2;
    echo[half..].copy_from_slice(&other[half..]);
    let out = cancel(&played, &echo);
    let last = 10 * 48_000..;
    let gone = power(&echo[last.clone()]) - power(&out[last]);
    assert!(gone > 25.0, "only {gone} dB after the microphone moved");
}

#[test]
fn broken_numbers_are_forgotten() {
    let mut played = babble(8, 3.0, 7);
    let mut echo = in_a_room(&played, 3);
    played[20_000] = f32::NAN;
    echo[30_000] = f32::INFINITY;
    echo[30_001] = 1e30;
    let out = cancel(&played, &echo);
    assert!(out.iter().all(|x| x.is_finite()));
    let last = 6 * 48_000..;
    let gone = power(&echo[last.clone()]) - power(&out[last]);
    assert!(gone > 25.0, "only {gone} dB after the broken numbers");
}

#[test]
fn what_the_filter_leaves_goes_behind_it() {
    let played = babble(6, 3.0, 7);
    // A speaker at its end: no linear filter can take this.
    let bent: Vec<f32> = played.iter().map(|x| (x * 8.0).tanh() / 8.0).collect();
    let echo = in_a_room(&bent, 3);
    let mut canceller = Canceller::new(32, Learning::default());
    let mut rest = Rest::new(Weighing::default());
    let mut denoiser = Denoiser::new(Strength::Full);
    let (mut filtered, mut out) = (echo.clone(), echo.clone());
    for ((played, filtered), out) in frames(&played)
        .iter()
        .zip(filtered.as_chunks_mut().0)
        .zip(out.as_chunks_mut().0)
    {
        let found = canceller.run(played, filtered);
        *out = *filtered;
        denoiser.run_after(&mut rest, &found, out);
    }
    let last = 4 * 48_000..;
    let (filter, both) = (power(&filtered[last.clone()]), power(&out[last.clone()]));
    let echo = power(&echo[last]);
    assert!(
        echo - filter > 10.0,
        "the filter took only {} dB",
        echo - filter
    );
    assert!(
        filter - both > 15.0,
        "the rest took only {} dB",
        filter - both
    );
}
