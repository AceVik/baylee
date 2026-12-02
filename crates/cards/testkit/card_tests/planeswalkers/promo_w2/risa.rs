//! `cards/sets/2026-q4/src/trk/risa.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn risa() -> CardIndex {
    card_index("365a4644-74f4-4af9-81ab-0d328ca5edce")
}

#[test]
fn risa_enters_tapped_gains_one_life_and_makes_green_or_white() {
    check_gain_planet(risa(), ManaColor::Green, ManaColor::White, 7_230);
}
