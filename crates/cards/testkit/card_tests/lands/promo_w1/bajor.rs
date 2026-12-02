//! `cards/sets/2026-q4/src/trk/bajor.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn bajor() -> CardIndex {
    card_index("93d7f6e7-b6b0-48f3-891a-73970826af3b")
}

#[test]
fn bajor_enters_tapped_gains_one_life_and_makes_red_or_white() {
    check_gain_planet(bajor(), ManaColor::Red, ManaColor::White, 6_110);
}
