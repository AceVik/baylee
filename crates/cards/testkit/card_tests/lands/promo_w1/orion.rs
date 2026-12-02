//! `cards/sets/2026-q4/src/trk/orion.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn orion() -> CardIndex {
    card_index("47e3aa22-8806-408f-b93e-0d0b800866f6")
}

#[test]
fn orion_enters_tapped_gains_one_life_and_makes_red_or_green() {
    check_gain_planet(orion(), ManaColor::Red, ManaColor::Green, 6_150);
}
