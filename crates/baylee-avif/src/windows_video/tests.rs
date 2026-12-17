//! Run these individually on a Windows machine with the named codec and
//! GPU. An ordinary software fallback must not make these tests pass.

use super::{Decoder, api::Runtime, mp4, source};
use crate::{AlignedPlanes, Backend, Bounds, Frame, Hevc, MotionPlayer, Player};
use std::{path::Path, sync::Arc};
use windows::Win32::Media::MediaFoundation::IMFByteStream;

fn shipped(extension: &str) -> Vec<u8> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../baylee-client-table/src/vista/loops");
    std::fs::read(dir.join(format!("world-mobile.{extension}"))).unwrap()
}

fn length(stream: &IMFByteStream) -> u64 {
    // SAFETY: stream is a live local MF byte stream and its Runtime remains
    // owned by the caller throughout the query.
    #[allow(unsafe_code)]
    unsafe {
        stream.GetLength().unwrap()
    }
}

#[test]
fn the_optional_system_factory_exposes_only_the_reconstructed_track() {
    // Windows N without the media pack still needs to run all other tests.
    let Ok(runtime) = Runtime::start() else {
        return;
    };
    let bytes = include_bytes!("../../tests/fixtures/reordered.mp4");
    let movie = Hevc::read(bytes, &Bounds::COSMETIC).unwrap();
    let header = mp4::hevc(bytes, &movie).unwrap();
    let stream = source::movie(&runtime, &header, bytes, &movie.track).unwrap();
    let samples: usize = movie.track.samples.iter().map(|s| s.len).sum();
    assert_eq!(length(&stream), (header.len() + samples) as u64);
    assert!(source::movie(&runtime, &header, &[], &movie.track).is_err());
}

#[test]
#[ignore = "requires a Windows DXVA AV1 profile 0 decoder"]
fn windows_av1_hardware_matches_the_reference_and_seeks_to_the_keyframe() {
    let av1: Arc<[u8]> = shipped("avif").into();
    let mut player = MotionPlayer::open_shipped(Arc::clone(&av1), Backend::HardwareAv1, 1).unwrap();
    assert_eq!(player.backend(), Backend::HardwareAv1);
    let mut reference = Player::open(av1, &Bounds::SHIPPED_LOOP, 1).unwrap();
    let mut expected = Frame::default();
    let mut actual = Frame::default();
    for i in 0..=reference.frames() {
        assert_eq!(player.advance(&mut actual), Ok(i % reference.frames()));
        reference.advance(&mut expected).unwrap();
        assert_eq!(player.backend(), Backend::HardwareAv1);
        assert!(actual.y.iter().eq(&expected.y), "luma at {i}");
        assert!(actual.u.iter().eq(&expected.u), "Cb at {i}");
        assert!(actual.v.iter().eq(&expected.v), "Cr at {i}");
    }
}

#[test]
#[ignore = "requires a Windows DXVA HEVC Main decoder"]
fn windows_hevc_hardware_handles_b_frames_skips_and_two_wraps() {
    let bytes = shipped("mp4");
    let movie = Hevc::read(&bytes, &Bounds::SHIPPED_LOOP).unwrap();
    let mut decoder = Decoder::hevc(&bytes, &movie).unwrap();
    let mut aligned = AlignedPlanes::default();
    decoder.advance_aligned(&mut aligned).unwrap();
    let first = aligned.data.clone();
    let mut frame = Frame::default();
    for _ in 0..2 {
        for _ in 1..movie.track.samples.len() - 1 {
            decoder.discard().unwrap();
        }
        decoder.advance(&mut frame).unwrap();
        assert_eq!((frame.width, frame.height), (aligned.width, aligned.height));
        decoder.advance_aligned(&mut aligned).unwrap();
        assert!(first.iter().eq(&aligned.data));
    }
}
