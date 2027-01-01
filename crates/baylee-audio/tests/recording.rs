//! Recordings as files: what is written is read again, and what a stranger
//! sends does no harm.

#![allow(clippy::cast_precision_loss, reason = "a sound of seconds")]

use baylee_audio::recording::{RATE, Recorder, read, write};

const MOST: usize = 60 * RATE as usize;

/// A tone that swells like a word, twice a second.
fn voice(seconds: usize, rate: u32) -> Vec<f32> {
    (0..seconds * rate as usize)
        .map(|at| {
            let time = at as f32 / rate as f32;
            let tones = [1.0f32, 2.0, 3.0, 4.0, 6.0];
            let sum: f32 = tones
                .iter()
                .map(|n| (time * 150.0 * n * std::f32::consts::TAU).sin() / n)
                .sum();
            sum * 0.1 * (time * std::f32::consts::TAU).sin().abs()
        })
        .collect()
}

fn file(seconds: usize) -> Vec<u8> {
    write(&voice(seconds, RATE), 40_000).expect("a file")
}

#[test]
fn a_recording_comes_back_as_long_and_as_it_was() {
    let sound = voice(3, RATE);
    let file = write(&sound, 40_000).expect("a file");
    assert!(file.len() < 3 * 40_000 / 8 * 3 / 2, "{} bytes", file.len());
    let back = read(&file, MOST).expect("reads");
    assert_eq!(back.len(), sound.len());
    let (mut wrong, mut whole) = (0.0, 0.0);
    for (back, sound) in back.iter().zip(&sound) {
        wrong += (f32::from(*back) / 32_767.0 - sound).powi(2);
        whole += sound * sound;
    }
    let under = 10.0 * (whole / wrong).log10();
    assert!(
        under > 15.0,
        "what is wrong lies only {under} dB under the voice"
    );
}

#[test]
fn every_length_keeps_its_length() {
    for length in [1, 479, 480, 959, 960, 961, 47_999, 48_001] {
        let file = write(&vec![0.1; length], 40_000).expect("a file");
        assert_eq!(read(&file, MOST).expect("reads").len(), length);
    }
    assert!(write(&[], 40_000).is_none());
}

#[test]
fn a_file_names_nobody() {
    let file = file(1);
    let tags = file
        .windows(8)
        .position(|part| part == b"OpusTags")
        .expect("tags");
    assert_eq!(file[tags + 8..tags + 16], [0; 8]);
    assert_eq!(file[14..18], [0; 4], "the stream's number");
}

#[test]
fn a_file_longer_than_allowed_is_refused() {
    let file = file(2);
    assert!(read(&file, 2 * RATE as usize).is_some());
    assert!(read(&file, 2 * RATE as usize - 1).is_none());
}

#[test]
fn a_cut_or_changed_file_is_refused() {
    let file = file(1);
    for cut in (0..file.len()).step_by(7) {
        assert!(read(&file[..cut], MOST).is_none(), "cut at {cut}");
    }
    for at in (0..file.len()).step_by(11) {
        let mut broken = file.clone();
        broken[at] ^= 0x10;
        assert!(read(&broken, MOST).is_none(), "changed at {at}");
    }
}

/// Packets of chance in a file whose sums are right: what a hostile sender
/// would write. Nothing may panic, and the length stays the one that was said.
#[test]
fn hostile_packets_are_noise_or_silence() {
    let mut chance = 0x1234_5678u32;
    let mut next = || {
        chance ^= chance << 13;
        chance ^= chance >> 17;
        chance ^= chance << 5;
        chance
    };
    for _ in 0..400 {
        let packets: Vec<Vec<u8>> = (0..=next() % 12)
            .map(|_| (0..=next() % 400).map(|_| (next() >> 8) as u8).collect())
            .collect();
        let length: usize = packets
            .iter()
            .filter_map(|packet| baylee_audio::ogg::duration(packet))
            .sum();
        let file = baylee_audio::ogg::write(&packets, 0, length);
        if let Some(sound) = read(&file, MOST) {
            assert_eq!(sound.len(), length);
        }
    }
}

#[test]
fn a_microphone_of_any_rate_gives_the_same_recording() {
    for rate in [16_000, 44_100, 48_000, 96_000] {
        let mut recorder = Recorder::new(rate, MOST);
        for part in voice(2, rate).chunks(333) {
            recorder.push(part);
        }
        let heard = recorder.sound().len();
        assert!((90_000..=96_000).contains(&heard), "{rate}: {heard}");
        let sound = recorder.finish();
        assert!(
            sound.len().abs_diff(96_000) < 400,
            "{rate}: {}",
            sound.len()
        );
        let loud = baylee_audio::loudness::measure(&sound);
        assert!(
            loud.is_none_or(|loud| (loud + 18.0).abs() < 1.5),
            "{rate}: {loud:?}"
        );
    }
}

#[test]
fn a_recording_ends_where_it_must() {
    let mut recorder = Recorder::new(RATE, 48_000);
    for part in voice(3, RATE).chunks(480) {
        recorder.push(part);
    }
    assert!(recorder.full());
    assert_eq!(recorder.finish().len(), 48_000);
}
