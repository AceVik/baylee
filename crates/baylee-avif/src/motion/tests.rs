use super::*;
use std::path::Path;

#[test]
fn ordering_is_per_clip_and_retired_implementations_are_never_retried() {
    use Backend::{HardwareAv1 as Av1, HardwareHevc as Hevc};
    for (after, av1, hevc, expected, attempts) in [
        (None, true, true, Some(Av1), vec![Av1]),
        (None, true, false, Some(Av1), vec![Av1]),
        (None, false, true, Some(Hevc), vec![Av1, Hevc]),
        (None, false, false, None, vec![Av1, Hevc]),
        (Some(Av1), true, true, Some(Hevc), vec![Hevc]),
        (Some(Hevc), true, true, None, vec![]),
    ] {
        let mut tried = Vec::new();
        let selection = choose(after, |candidate| {
            tried.push(candidate);
            (if candidate == Av1 { av1 } else { hevc }).then_some(())
        });
        assert_eq!(tried, attempts);
        assert_eq!(selection.map(|s| s.0), expected);
    }
}

#[test]
fn matching_media_must_preserve_shape_and_every_presentation_duration() {
    let movie = include_bytes!("../../tests/fixtures/opaque.avif");
    let a = Sequence::read(movie, &Bounds::COSMETIC).unwrap().colour;
    let mut b = a.clone();
    b.timescale = b.timescale.saturating_mul(2u64.try_into().unwrap());
    for sample in &mut b.samples {
        sample.duration_ticks *= 2;
    }
    assert!(equivalent(&a, &b));
    b.width += 1;
    assert!(!equivalent(&a, &b));
    b.width -= 1;
    b.samples[0].duration_ticks += 1;
    b.samples[1].duration_ticks -= 1;
    assert!(!equivalent(&a, &b));
}

#[test]
fn a_broken_alternative_does_not_prevent_primary_playback() {
    let movie = include_bytes!("../../tests/fixtures/opaque.avif");
    let mut player = MotionPlayer::open_static(movie, b"broken", 1).unwrap();
    let mut frame = Frame::default();
    assert_eq!(player.advance(&mut frame), Ok(0));
    assert_ne!(player.backend(), Backend::HardwareHevc);
    player.discard().unwrap();
    assert_eq!(player.advance(&mut frame), Ok(2));
    assert_eq!((frame.width, frame.height), (256, 256));
    assert!(MotionPlayer::open_cosmetic(b"RIFF".to_vec()).is_err());
}

#[test]
fn a_single_avif_is_shared_across_fallback_and_released_on_eviction() {
    let movie = include_bytes!("../../tests/fixtures/probe.avif");
    for selected in [Backend::HardwareAv1, Backend::SoftwareAv1] {
        let bytes: Arc<[u8]> = movie.as_slice().into();
        let weak = Arc::downgrade(&bytes);
        let mut player = MotionPlayer::open_shipped(bytes, selected, 1).unwrap();
        assert_eq!(weak.strong_count(), 1);
        assert_ne!(player.backend(), Backend::HardwareHevc);
        if player.backend() == Backend::HardwareAv1 {
            player.select(Some(Backend::HardwareAv1)).unwrap();
        }
        assert_eq!(player.backend(), Backend::SoftwareAv1);
        assert_eq!(weak.strong_count(), 1);
        let mut out = AlignedPlanes::default();
        for i in 0..=8 {
            assert_eq!(player.advance_aligned(&mut out), Ok(i % 8));
        }
        drop(player);
        assert!(weak.upgrade().is_none());
    }
}

#[test]
fn single_backgrounds_reject_substitutions_without_an_alternate() {
    let avif = include_bytes!("../../tests/fixtures/probe.avif");
    let hevc = include_bytes!("../../tests/fixtures/probe.mp4");
    for backend in [Backend::HardwareAv1, Backend::SoftwareAv1] {
        assert!(MotionPlayer::open_shipped(hevc.as_slice().into(), backend, 1).is_err());
    }
    assert!(MotionPlayer::open_shipped(avif.as_slice().into(), Backend::HardwareHevc, 1).is_err());
    let bytes: Arc<[u8]> = hevc.as_slice().into();
    let weak = Arc::downgrade(&bytes);
    let media = Media::ShippedHevc(bytes);
    assert_eq!(media.bounds(), &Bounds::SHIPPED_LOOP);
    assert!(matches!(media.tracks(), Ok(CosmeticTracks::Hevc(_))));
    assert!(matches!(
        media.software(),
        Err(Error::Unsupported("no software fallback for HEVC"))
    ));
    assert!(weak.upgrade().is_none());
}

#[test]
fn losing_the_only_hardware_decoder_returns_an_error_instead_of_switching_files() {
    let hevc = include_bytes!("../../tests/fixtures/reordered.mp4");
    let mut webp = b"RIFF\0\0\0\0WEBPVP8 \x02\0\0\0abBHVC".to_vec();
    webp.extend_from_slice(&u32::try_from(hevc.len()).unwrap().to_le_bytes());
    webp.extend_from_slice(hevc);
    if hevc.len() % 2 == 1 {
        webp.push(0);
    }
    let size = u32::try_from(webp.len() - 8).unwrap();
    webp[4..8].copy_from_slice(&size.to_le_bytes());
    let mut player = MotionPlayer {
        sequence: crate::cosmetic_sequence(&webp).unwrap(),
        media: Some(Media::Private(webp)),
        decoder: None,
        next: 3,
    };
    assert_eq!(
        player.select(Some(Backend::HardwareHevc)),
        Err(Error::Unsupported("no software fallback for HEVC"))
    );
    assert_eq!(player.next, 3);
    assert!(player.discard().is_err());
    assert!(player.decoder.is_none());
}

fn shipped(name: &str, extension: &str) -> Vec<u8> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../baylee-client-table/src/vista/loops");
    std::fs::read(dir.join(format!("{name}.{extension}"))).unwrap()
}

const SCENES: [&str; 4] = ["world", "tavern", "world-mobile", "tavern-mobile"];

#[test]
fn every_shipped_primary_has_an_eligible_av1_configuration() {
    for name in SCENES {
        let primary = shipped(name, "avif");
        let track = Sequence::read(&primary, &Bounds::SHIPPED_LOOP)
            .unwrap()
            .colour;
        let result = configuration::av1(&primary, &track);
        assert!(result.is_ok(), "{name}: {result:?}");
    }
}

#[test]
fn native_av1_checks_coded_dimensions_packet_bounds_and_sample_order() {
    let movie = shipped("world-mobile", "avif");
    let mut track = Sequence::read(&movie, &Bounds::SHIPPED_LOOP)
        .unwrap()
        .colour;
    configuration::av1(&movie, &track).unwrap();
    track.width += 2;
    assert!(configuration::av1(&movie, &track).is_err());
    track.width -= 2;
    track.samples[1].offset = track.samples[0].offset;
    assert!(configuration::av1(&movie, &track).is_err());
    track.samples[1].offset = usize::MAX;
    assert!(configuration::av1(&movie, &track).is_err());
    let offset = track.samples[0].offset;
    let mut bad = movie;
    bad[offset..offset + 6].copy_from_slice(&[0x0a, 255, 255, 255, 255, 16]);
    track.samples.truncate(1);
    assert!(configuration::av1(&bad, &track).is_err());
}

#[test]
fn alternate_backgrounds_match_their_presentation_clocks() {
    for name in SCENES {
        let primary = Sequence::read(&shipped(name, "avif"), &Bounds::SHIPPED_LOOP).unwrap();
        let alt = Hevc::read(&shipped(name, "mp4"), &Bounds::SHIPPED_LOOP).unwrap();
        assert!(equivalent(&primary.colour, &alt.track), "{name}");
    }
}

#[test]
#[ignore = "requires an actual hardware decoder and a provisioned pair of private cosmetics"]
fn actual_hardware_decodes_all_six_pairs_through_the_seam() {
    let root = std::path::PathBuf::from(std::env::var_os("BAYLEE_E2E_COSMETICS").unwrap());
    for name in ["Sleeve", "Spielmatte"] {
        let file = std::fs::read(root.join(format!("{name}.webp"))).unwrap();
        let sequence = crate::cosmetic_sequence(&file).unwrap();
        if let CosmeticTracks::Avif { avif, hevc } = crate::cosmetic_tracks(&file).unwrap() {
            configuration::av1(avif, &sequence.colour).unwrap();
            if let Some(alternative) = hevc {
                assert!(equivalent(
                    &sequence.colour,
                    &Hevc::read(alternative, &Bounds::COSMETIC).unwrap().track
                ));
            }
        }
        let mut player = MotionPlayer::open_cosmetic(file).unwrap();
        assert_eq!(player.sequence(), &sequence);
        let track = sequence.colour;
        let mut out = Frame::default();
        assert_eq!(player.advance(&mut out), Ok(0));
        let first = out.clone();
        let backend = player.backend();
        for i in 1..track.samples.len() {
            if i % 3 == 2 {
                player.discard().unwrap();
            } else {
                assert_eq!(player.advance(&mut out), Ok(i));
            }
        }
        assert_ne!(first.y, out.y);
        assert_eq!(player.advance(&mut out), Ok(0));
        assert_eq!(out, first);
        println!(
            "{name}: {:?} across {} frames",
            player.backend(),
            track.samples.len()
        );
        assert_eq!(player.backend(), backend);
        assert_ne!(backend, Backend::SoftwareAv1);
    }
    let chosen = preferred_backend();
    let extension = if chosen == Backend::HardwareHevc {
        "mp4"
    } else {
        "avif"
    };
    for name in SCENES {
        let bytes: Arc<[u8]> = shipped(name, extension).into();
        let weak = Arc::downgrade(&bytes);
        let mut player = MotionPlayer::open_shipped(bytes, chosen, 2).unwrap();
        let mut out = AlignedPlanes::default();
        assert_eq!(player.advance_aligned(&mut out), Ok(0));
        let first = out.data.clone();
        let backend = player.backend();
        assert_eq!(backend, chosen);
        let len = player.sequence().colour.samples.len();
        for i in 1..len {
            assert_eq!(player.advance_aligned(&mut out), Ok(i));
            if i == len / 2 {
                assert_ne!(first, out.data);
            }
        }
        assert_eq!(player.advance_aligned(&mut out), Ok(0));
        assert_eq!(first, out.data);
        println!("{name}: {:?} across {len} frames", player.backend());
        assert_eq!(player.backend(), backend);
        assert_ne!(backend, Backend::SoftwareAv1);
        drop(player);
        assert!(weak.upgrade().is_none());
    }
}
