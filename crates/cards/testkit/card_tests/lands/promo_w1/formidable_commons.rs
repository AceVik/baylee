//! `cards/sets/2026-q4/src/fra/formidable_commons.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn formidable_commons() -> CardIndex {
    card_index("3e51c060-1e86-4a0e-8fee-8b7273161468")
}

#[test]
fn formidable_commons_checks_for_controlled_planeswalker_and_makes_black_or_green() {
    check_planeswalker_dual(
        formidable_commons(),
        ManaColor::Black,
        ManaColor::Green,
        6_020,
    );
}
