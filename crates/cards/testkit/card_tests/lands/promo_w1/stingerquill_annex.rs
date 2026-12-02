//! `cards/sets/2026-q4/src/fra/stingerquill_annex.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn stingerquill_annex() -> CardIndex {
    card_index("26e20ae5-4059-4d63-9db5-6e12421d1aba")
}

#[test]
fn stingerquill_annex_checks_for_controlled_planeswalker_and_makes_black_or_red() {
    check_planeswalker_dual(
        stingerquill_annex(),
        ManaColor::Black,
        ManaColor::Red,
        6_060,
    );
}
