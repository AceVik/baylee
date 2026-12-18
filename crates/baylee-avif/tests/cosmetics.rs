//! Offline acceptance check for the two private, operator-supplied carriers.
//! Keep the artwork out of the source tree and test the actual decoder.
#![cfg(not(target_arch = "wasm32"))]

use baylee_avif::{
    Backend, CosmeticTracks, Frame, MotionPlayer, cosmetic_sequence, cosmetic_tracks,
};
use std::path::PathBuf;

#[test]
#[ignore = "requires BAYLEE_E2E_COSMETICS with the original carriers"]
fn both_carriers_move_and_loop_at_the_declared_cadence() {
    let root = PathBuf::from(std::env::var_os("BAYLEE_E2E_COSMETICS").unwrap());
    for name in ["Sleeve.webp", "Spielmatte.webp"] {
        let file = std::fs::read(root.join(name)).unwrap();
        let tracks = cosmetic_tracks(&file).expect("missing animation");
        let hevc_only = matches!(tracks, CosmeticTracks::Hevc(_));
        let seq = cosmetic_sequence(&file).unwrap();
        let mut player = MotionPlayer::open_cosmetic(file).unwrap();
        assert_eq!(player.sequence(), &seq);
        assert!(seq.repeats);
        assert!(seq.alpha.is_none());
        assert_eq!(seq.colour.duration_ms(), 8000);
        assert_eq!(seq.colour.samples.len(), 240);
        assert!(
            seq.colour
                .samples
                .iter()
                .all(|s| (33_333_332..=33_333_334).contains(&s.duration_ns(seq.colour.timescale)))
        );
        let mut frame = Frame::default();
        assert_eq!(player.advance(&mut frame), Ok(0));
        if hevc_only {
            assert_eq!(player.backend(), Backend::HardwareHevc);
        }
        let first = frame.y.clone();
        let mut moved = false;
        for index in 1..seq.colour.samples.len() {
            assert_eq!(player.advance(&mut frame), Ok(index));
            moved |= first != frame.y;
        }
        assert!(moved);
        assert_eq!(player.advance(&mut frame), Ok(0));
        assert_eq!(first, frame.y);
        println!("{name}: {:?}", player.backend());
    }
}
