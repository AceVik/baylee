//! `cards/sets/2026-q4/src/fra/fatehold_annex.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn fatehold_annex() -> CardIndex {
    card_index("d35876a3-e891-43d3-a50c-69e8469497e0")
}

#[test]
fn fatehold_annex_checks_for_controlled_planeswalker_and_makes_white_or_blue() {
    check_planeswalker_dual(fatehold_annex(), ManaColor::White, ManaColor::Blue, 6_010);
}
