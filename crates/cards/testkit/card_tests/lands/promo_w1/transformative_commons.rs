//! `cards/sets/2026-q4/src/fra/transformative_commons.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn transformative_commons() -> CardIndex {
    card_index("8ec56e2a-380f-4de7-9fb7-52de803008fc")
}

#[test]
fn transformative_commons_checks_for_controlled_planeswalker_and_makes_green_or_blue() {
    check_planeswalker_dual(
        transformative_commons(),
        ManaColor::Green,
        ManaColor::Blue,
        6_080,
    );
}
