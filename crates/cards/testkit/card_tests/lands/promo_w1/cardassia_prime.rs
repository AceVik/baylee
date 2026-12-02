//! `cards/sets/2026-q4/src/trk/cardassia_prime.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn cardassia_prime() -> CardIndex {
    card_index("aff720b4-b8ef-46ea-9a3d-e101999e6526")
}

#[test]
fn cardassia_prime_enters_tapped_gains_one_life_and_makes_white_or_black() {
    check_gain_planet(cardassia_prime(), ManaColor::White, ManaColor::Black, 6_120);
}
