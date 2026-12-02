//! `cards/sets/2026-q4/src/trk/andoria.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn andoria() -> CardIndex {
    card_index("79134f5e-94db-4a40-ba75-2569b839cf35")
}

#[test]
fn andoria_enters_tapped_gains_one_life_and_makes_blue_or_red() {
    check_gain_planet(andoria(), ManaColor::Blue, ManaColor::Red, 6_100);
}
