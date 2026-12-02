//! `cards/sets/2026-q4/src/fra/konstrari_annex.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn konstrari_annex() -> CardIndex {
    card_index("31ea4f3f-392a-4319-a95b-eb28790a80e6")
}

#[test]
fn konstrari_annex_checks_for_controlled_planeswalker_and_makes_red_or_green() {
    check_planeswalker_dual(konstrari_annex(), ManaColor::Red, ManaColor::Green, 6_040);
}
