//! The suppressor against its original, and what it is for.

#![allow(clippy::cast_precision_loss, reason = "a sound of seconds")]

use baylee_audio::denoise::{Denoiser, FRAME, Strength};

/// A made-up voice: a buzz with a wandering pitch and three formants' worth of
/// overtones, in syllables, and a hiss under it. Seconds of 48 000 samples.
fn sound(samples: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut phase, mut state) = (0f64, 0x9e37_79b9u32);
    let mut low = 0f32;
    (0..samples)
        .map(|at| {
            let time = at as f64 / 48_000.0;
            let pitch = 140.0 + 25.0 * (time * 9.0).sin();
            phase = (phase + pitch / 48_000.0).fract();
            let buzz: f64 = (1..=24)
                .map(|number| {
                    let heard = [(600.0, 1.0), (1_400.0, 0.5), (2_600.0, 0.3)]
                        .map(|(middle, loud)| {
                            loud / (1.0 + ((f64::from(number) * pitch - middle) / 180.0).powi(2))
                        })
                        .iter()
                        .sum::<f64>();
                    heard * (std::f64::consts::TAU * phase * f64::from(number)).sin()
                })
                .sum();
            let syllable = (time * 4.0 * std::f64::consts::PI).sin().max(0.0).powf(0.7);
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            low += 0.3 * ((state >> 8) as f32 / 8_388_608.0 - 1.0 - low);
            ((buzz * syllable * 0.12) as f32, low * 0.06)
        })
        .unzip()
}

fn power(sound: impl IntoIterator<Item = f32>) -> f32 {
    sound.into_iter().map(|sample| sample * sample).sum()
}

fn cleaned(sound: &[f32], strength: Strength) -> Vec<f32> {
    let mut denoiser = Denoiser::new(strength);
    let mut out = sound.to_vec();
    for frame in out.as_chunks_mut::<FRAME>().0 {
        denoiser.run(frame);
    }
    out
}

fn mixed(voice: &[f32], noise: &[f32]) -> Vec<f32> {
    voice
        .iter()
        .zip(noise)
        .map(|(voice, noise)| voice + noise)
        .collect()
}

/// `tests/denoise/original.i16` is what the original network gives for the
/// last half second of [`sound`], computed with tract from the ONNX files.
/// Every layer, every state and the order of all weights are in this number.
#[test]
fn it_answers_like_the_original() {
    let (voice, noise) = sound(96_000);
    let ours = cleaned(&mixed(&voice, &noise), Strength::Full);
    let original: Vec<f32> = include_bytes!("denoise/original.i16")
        .as_chunks::<2>()
        .0
        .iter()
        .map(|sample| f32::from(i16::from_le_bytes(*sample)) / 32_768.0)
        .collect();
    let ours = &ours[ours.len() - original.len()..];
    let off = power(
        ours.iter()
            .zip(&original)
            .map(|(ours, original)| ours - original),
    );
    let level = 10.0 * (power(original) / off).log10();
    assert!(level > 38.0, "only {level:.1} dB under the voice");
}

#[test]
fn noise_goes_and_the_voice_stays() {
    let (voice, noise) = sound(144_000);
    let quiet = cleaned(&noise, Strength::Full);
    let second = 48_000;
    let gone = 10.0 * (power(noise[second..].to_vec()) / power(quiet[second..].to_vec())).log10();
    assert!(gone > 25.0, "only {gone:.1} dB of the noise are gone");

    let limited = cleaned(&noise, Strength::Limited(12.0));
    let gone = 10.0 * (power(noise[second..].to_vec()) / power(limited[second..].to_vec())).log10();
    assert!(
        (11.0..13.5).contains(&gone),
        "a limit of 12 dB took {gone:.1}"
    );

    let clean = cleaned(&mixed(&voice, &noise), Strength::Full);
    let late = &clean[Denoiser::DELAY..];
    let before = power(noise[second..].to_vec());
    let after = power(
        late[second..]
            .iter()
            .zip(&voice[second..])
            .map(|(clean, voice)| clean - voice),
    );
    assert!(after < before * 0.6, "{after} is left of {before}");
}

#[test]
fn silence_and_broken_numbers_do_no_harm() {
    let mut denoiser = Denoiser::new(Strength::Full);
    for _ in 0..3_000 {
        let mut frame = [0.0; FRAME];
        denoiser.run(&mut frame);
        assert!(frame.iter().all(|sample| *sample == 0.0));
    }
    let (voice, _) = sound(FRAME * 100);
    for frame in voice.as_chunks::<FRAME>().0 {
        let mut frame = *frame;
        denoiser.run(&mut frame);
        assert!(frame.iter().all(|sample| sample.is_finite()));
    }
}
