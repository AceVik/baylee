//! Recordings of a voice: their bars in the conversation, and their file, which
//! is Opus in Ogg at 48 kHz (`baylee_audio::recording`).
use super::{Description, Kind};
use baylee_audio::recording;

/// Always mono, at 48 kHz.
pub const RATE: u32 = recording::RATE;
/// Five minutes.
pub const MAX_SAMPLES: usize = 300 * RATE as usize;
/// The same in milliseconds.
pub const MAX_MS: u32 = 300_000;
/// The number of bars in a message.
pub const BARS: usize = 48;

/// The height of a bar for a stretch of sound: its mean power between a
/// whisper at -50 dB and a raised voice at -8 dB, as an ear would place it.
pub fn bar(samples: &[i16]) -> u8 {
    let squares: f64 = samples.iter().map(|x| f64::from(*x).powi(2)).sum();
    #[allow(clippy::cast_precision_loss, reason = "a part of a recording")]
    let mean = squares / samples.len().max(1) as f64 / 32_768f64.powi(2);
    let db = 10.0 * (mean + 1e-10).log10();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "held between 0 and 255"
    )]
    let level = ((db + 50.0) / 42.0 * 255.0).clamp(0.0, 255.0) as u8;
    level
}

/// A bar for each equal part of the recording. No audio data in the preview.
pub fn bars(samples: &[i16]) -> Vec<u8> {
    let part = |at: usize| at * samples.len() / BARS;
    (0..BARS)
        .map(|at| bar(&samples[part(at)..part(at + 1)]))
        .collect()
}

/// How long a sound of this many samples is, a begun millisecond as a whole.
pub fn millis(samples: usize) -> u32 {
    u32::try_from(samples.div_ceil(RATE as usize / 1000)).unwrap_or(u32::MAX)
}

/// Writes a recording, returning its exact description and file.
// PLATFORM(browser): it records nothing yet (`baylee_audio::recording`).
#[cfg(not(target_arch = "wasm32"))]
pub fn encode(samples: &[i16]) -> Option<(Description, Vec<u8>)> {
    if !(1..=MAX_SAMPLES).contains(&samples.len()) {
        return None;
    }
    let sound: Vec<f32> = samples.iter().map(|x| f32::from(*x) / 32_768.0).collect();
    // Five minutes at 40 kbit/s are 1.5 MB. Where somebody fills them with
    // sounds that take far more, fewer bits still fit the file.
    let file = [40_000, 28_000]
        .into_iter()
        .filter_map(|bits| recording::write(&sound, bits))
        .find(|file| file.len() <= super::MAX_PLAIN as usize)?;
    Some((
        Description {
            what: Kind::Voice,
            width: 0,
            height: 0,
            ms: millis(samples.len()),
            preview: bars(samples),
        },
        file,
    ))
}

/// Reads a verified file, which has to be as long as it said.
pub fn decode(bytes: &[u8], ms: u32) -> Option<Vec<i16>> {
    let sound = recording::read(bytes, MAX_SAMPLES)?;
    (millis(sound.len()) == ms).then_some(sound)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn a_recording_keeps_its_length_and_says_it() {
        for samples in [1, 47, 48, 49, 96_011] {
            let (about, file) = encode(&vec![900; samples]).expect("a recording");
            assert!(about.valid());
            let back = decode(&file, about.ms).expect("reads");
            assert_eq!(back.len(), samples);
            assert!(decode(&file, about.ms + 1).is_none());
        }
        assert!(encode(&[]).is_none());
        assert!(encode(&vec![0; MAX_SAMPLES + 1]).is_none());
    }

    #[test]
    fn the_longest_and_worst_recording_fits_its_file() {
        let mut chance = 7u32;
        let noise: Vec<i16> = (0..MAX_SAMPLES / 10)
            .map(|_| {
                chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (chance >> 18) as i16
            })
            .collect();
        let (_, file) = encode(&noise).expect("a recording");
        assert!(
            file.len() * 10 < super::super::MAX_PLAIN as usize,
            "{}",
            file.len()
        );
    }

    #[test]
    fn bars_rise_with_the_voice() {
        let mut sound = vec![0; 48_000];
        for (at, sample) in sound.iter_mut().enumerate().skip(24_000) {
            *sample = if at % 200 < 100 { 6000 } else { -6000 };
        }
        let bars = bars(&sound);
        assert_eq!(bars.len(), BARS);
        assert!(bars[..24].iter().all(|bar| *bar == 0));
        assert!(bars[24..].iter().all(|bar| *bar > 180), "{bars:?}");
        assert_eq!(super::bars(&[]), vec![0; BARS]);
    }
}
