use super::*;

const REORDERED: &[u8] = include_bytes!("../../tests/fixtures/reordered.mp4");

fn hevc_packets(video: &Hevc) -> Result<Packets<Vec<u8>>> {
    Packets::new(REORDERED, &video.track, &Codec::Hevc(video), |unit| {
        Ok(unit.to_vec())
    })
}

#[test]
fn access_units_are_bounded_and_only_the_first_contains_parameters() {
    let mut video = Hevc::read(REORDERED, &Bounds::COSMETIC).unwrap();
    let packets = hevc_packets(&video).unwrap();
    let code = [0, 0, 0, 1];
    let mut prefix = Vec::new();
    for nal in &video.parameter_sets {
        prefix.extend_from_slice(&code);
        prefix.extend_from_slice(nal);
    }
    assert!(packets.units[0].starts_with(&prefix));
    for (unit, sample) in packets.units.iter().skip(1).zip(&video.track.samples[1..]) {
        assert!(unit.starts_with(&code));
        assert_eq!(unit.len(), sample.len);
    }
    video.track.samples[0].offset = usize::MAX;
    assert!(hevc_packets(&video).is_err());
    video.track.samples[0].offset = 0;
    video.track.samples[0].len = usize::MAX;
    assert!(hevc_packets(&video).is_err());
    for short in [&[0; 3][..], &[0; 4], &[0, 0, 0, 1, 0], &[255; 4]] {
        assert!(annex_b(short, &mut Vec::new()).is_err());
    }
}

#[test]
fn av1_units_keep_obus_without_a_container_or_per_frame_conversion() {
    let avif = include_bytes!("../../tests/fixtures/opaque.avif");
    let track = crate::Sequence::read(avif, &Bounds::COSMETIC)
        .unwrap()
        .colour;
    let packets = Packets::new(avif, &track, &Codec::Av1(&[]), |unit| Ok(unit.to_vec())).unwrap();
    for (unit, sample) in packets.units.iter().zip(&track.samples) {
        assert_eq!(unit, &avif[sample.offset..sample.offset + sample.len]);
    }
    let config = [0x12, 0];
    let extra = Packets::new(avif, &track, &Codec::Av1(&config), |unit| Ok(unit.to_vec())).unwrap();
    assert_eq!(
        extra.units[0].strip_prefix(&config),
        Some(packets.units[0].as_slice())
    );
    assert_eq!(extra.units[1..], packets.units[1..]);
}

#[test]
#[ignore = "requires Linux with hardware HEVC decoding and system FFmpeg 7–9"]
fn hardware_decodes_reordered_frames_through_the_seam() {
    let video = Hevc::read(REORDERED, &Bounds::COSMETIC).unwrap();
    let mut decoder = Decoder::hevc(REORDERED, &video).unwrap();
    let mut out = Frame::default();
    decoder.advance(&mut out).unwrap();
    let first = out.y.clone();
    for _ in 1..video.track.samples.len() {
        decoder.discard().unwrap();
    }
    decoder.advance(&mut out).unwrap();
    assert_eq!(out.y, first);
}
