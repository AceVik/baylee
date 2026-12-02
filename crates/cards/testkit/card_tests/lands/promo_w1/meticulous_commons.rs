//! `cards/sets/2026-q4/src/fra/meticulous_commons.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn meticulous_commons() -> CardIndex {
    card_index("7fdd471f-ec95-4aa7-8f8a-ad8946de5ab4")
}

#[test]
fn meticulous_commons_checks_for_controlled_planeswalker_and_makes_white_or_black() {
    check_planeswalker_dual(
        meticulous_commons(),
        ManaColor::White,
        ManaColor::Black,
        6_050,
    );
}
