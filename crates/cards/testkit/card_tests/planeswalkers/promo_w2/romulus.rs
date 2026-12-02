//! `cards/sets/2026-q4/src/trk/romulus.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn romulus() -> CardIndex {
    card_index("14c4ad24-7f38-409b-8ef0-341f233982da")
}

#[test]
fn romulus_enters_tapped_gains_one_life_and_makes_blue_or_black() {
    check_gain_planet(romulus(), ManaColor::Blue, ManaColor::Black, 7_240);
}
