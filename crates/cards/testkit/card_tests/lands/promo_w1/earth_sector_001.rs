//! `cards/sets/2026-q4/src/trk/earth_sector_001.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn earth_sector_001() -> CardIndex {
    card_index("c75d87b0-7de9-4c50-b781-9749d67c1e07")
}

#[test]
fn earth_sector_001_enters_tapped_gains_one_life_and_makes_green_or_blue() {
    check_gain_planet(earth_sector_001(), ManaColor::Green, ManaColor::Blue, 6_130);
}
