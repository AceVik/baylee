use super::*;

#[allow(clippy::cast_precision_loss)] // A second of sound.
/// Two tones that differ in each channel, and a click in the middle.
fn tones(channels: u8, count: usize) -> Vec<f32> {
    (0..count * usize::from(channels))
        .map(|i| {
            let (at, channel) = (i / usize::from(channels), i % usize::from(channels));
            let turn = at as f32 / 48_000. * 440. * (1. + channel as f32);
            let click = if at.abs_diff(count / 2) < 20 { 0.5 } else { 0. };
            (turn * std::f32::consts::TAU).sin() * 0.3 + click
        })
        .collect()
}

#[test]
fn every_kind_has_all_of_the_sound_and_says_what_to_skip() {
    for codec in [Codec::Av1, Codec::H265] {
        for channels in [1, 2] {
            let Ok(track) = encode(codec, channels, &tones(channels, 48_000)) else {
                // Only Opus is ours on every system.
                assert_ne!(codec, Codec::Av1);
                continue;
            };
            let sound = track.sound();
            let each = Sound::samples(codec == Codec::Av1) as usize;
            assert!(sound.packets.len() * each >= 48_000 + usize::from(sound.skip));
            assert!((sound.packets.len() - 3) * each < 48_000 + usize::from(sound.skip));
            assert!(sound.skip > 0 && sound.channels == channels);
            assert!(
                track.len() < 30_000,
                "{codec:?} {channels}: {}",
                track.len()
            );
        }
    }
}

#[test]
fn what_is_no_sound_is_refused() {
    for (channels, samples) in [(0, 10), (3, 9), (2, 9), (1, 0)] {
        assert!(encode(Codec::Av1, channels, &vec![0.; samples]).is_err());
    }
}

/// The decoder that plays messages hears the click where it was.
#[test]
fn opus_is_heard_when_it_was_said() {
    let from = tones(2, 48_000);
    let track = encode(Codec::Av1, 2, &from).unwrap();
    let mut decoder = opus_decoder::OpusDecoder::new(48_000, 2).unwrap();
    let (mut heard, mut frame) = (Vec::new(), vec![0.; 1920]);
    for packet in &track.packets {
        let found = decoder.decode_float(packet, &mut frame, false).unwrap();
        heard.extend_from_slice(&frame[..found * 2]);
    }
    let heard = &heard[usize::from(track.skip) * 2..][..from.len()];
    let (mut off, mut all) = (0., 0.);
    for (a, b) in from.iter().zip(heard) {
        off += (a - b).powi(2);
        all += a * a;
    }
    assert!(all / off > 100., "{} dB", 10. * (all / off).log10());
}
