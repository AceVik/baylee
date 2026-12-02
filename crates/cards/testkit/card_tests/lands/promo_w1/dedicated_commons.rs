//! `cards/sets/2026-q4/src/fra/dedicated_commons.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn dedicated_commons() -> CardIndex {
    card_index("d4e0749a-e179-4c19-8536-bf8f1a198549")
}

#[test]
fn dedicated_commons_checks_for_controlled_planeswalker_and_makes_red_or_white() {
    check_planeswalker_dual(
        dedicated_commons(),
        ManaColor::Red,
        ManaColor::White,
        6_000,
    );
}
