//! `cards/sets/2026-q4/src/fra/vigorbloom_annex.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn vigorbloom_annex() -> CardIndex {
    card_index("fcb35d42-bcd2-427c-9640-ff3602b79912")
}

#[test]
fn vigorbloom_annex_checks_for_controlled_planeswalker_and_makes_green_or_white() {
    check_planeswalker_dual(
        vigorbloom_annex(),
        ManaColor::Green,
        ManaColor::White,
        6_090,
    );
}
