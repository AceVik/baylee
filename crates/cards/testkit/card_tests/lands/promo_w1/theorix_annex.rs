//! `cards/sets/2026-q4/src/fra/theorix_annex.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn theorix_annex() -> CardIndex {
    card_index("00ad5200-5179-4d1b-8bb3-a09e1b31be58")
}

#[test]
fn theorix_annex_checks_for_controlled_planeswalker_and_makes_blue_or_black() {
    check_planeswalker_dual(theorix_annex(), ManaColor::Blue, ManaColor::Black, 6_070);
}
