//! `cards/sets/2026-q4/src/fra/innovative_commons.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn innovative_commons() -> CardIndex {
    card_index("6812e4d3-0034-4fc8-9ee9-520f76a0ea94")
}

#[test]
fn innovative_commons_checks_for_controlled_planeswalker_and_makes_blue_or_red() {
    check_planeswalker_dual(
        innovative_commons(),
        ManaColor::Blue,
        ManaColor::Red,
        6_030,
    );
}
