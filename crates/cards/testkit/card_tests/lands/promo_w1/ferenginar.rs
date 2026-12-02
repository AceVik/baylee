//! `cards/sets/2026-q4/src/trk/ferenginar.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn ferenginar() -> CardIndex {
    card_index("2e0753ad-7f76-4d26-8e87-6f201378f333")
}

#[test]
fn ferenginar_enters_tapped_gains_one_life_and_makes_black_or_green() {
    check_gain_planet(ferenginar(), ManaColor::Black, ManaColor::Green, 6_140);
}
