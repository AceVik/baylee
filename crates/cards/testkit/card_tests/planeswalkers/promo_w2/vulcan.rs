//! `cards/sets/2026-q4/src/trk/vulcan.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn vulcan() -> CardIndex {
    card_index("c7b6bc1f-9161-415e-a097-d9c8cd81d4ae")
}

#[test]
fn vulcan_enters_tapped_gains_one_life_and_makes_white_or_blue() {
    check_gain_planet(vulcan(), ManaColor::White, ManaColor::Blue, 7_350);
}
