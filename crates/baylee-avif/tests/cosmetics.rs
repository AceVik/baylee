//! Offline acceptance check for the two private, operator-supplied carriers.
//! Keep the artwork out of the source tree and test the actual decoder.
#![cfg(not(target_arch = "wasm32"))]

use baylee_avif::{Bounds, Frame, Player, cosmetic_loop};
use std::{path::PathBuf, sync::Arc};

#[test]
#[ignore = "requires BAYLEE_E2E_COSMETICS with the original carriers"]
fn both_carriers_move_and_loop_at_the_declared_cadence() {
    let root = PathBuf::from(std::env::var_os("BAYLEE_E2E_COSMETICS").unwrap());
    for name in ["Sleeve.webp", "Spielmatte.webp"] {
        let file = std::fs::read(root.join(name)).unwrap();
        let data = cosmetic_loop(&file).expect("missing animation");
        let mut player = Player::open(Arc::from(data), &Bounds::COSMETIC, 2).unwrap();
        let seq = player.sequence();
        assert!(seq.repeats);
        assert!(seq.alpha.is_none());
        assert_eq!(seq.colour.duration_ms(), 8000);
        assert_eq!(player.frames(), 240);
        assert!(
            seq.colour
                .samples
                .iter()
                .all(|s| (33_333_332..=33_333_334).contains(&s.duration_ns(seq.colour.timescale)))
        );
        let mut frame = Frame::default();
        player.advance(&mut frame).unwrap();
        let first = frame.y.clone();
        let mut moved = false;
        for index in 1..player.frames() {
            assert_eq!(player.next_index(), index);
            player.advance(&mut frame).unwrap();
            moved |= first != frame.y;
        }
        assert!(moved);
        assert_eq!(player.next_index(), 0);
        player.advance(&mut frame).unwrap();
        assert_eq!(first, frame.y);
    }
}
