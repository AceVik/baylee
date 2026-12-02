//! `cards/sets/2026-q4/src/trk/qo_no_s.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn qo_no_s() -> CardIndex {
    card_index("cab718af-8e6f-4766-856e-3a61ba98f94d")
}

#[test]
fn qo_no_s_enters_tapped_gains_one_life_and_makes_black_or_red() {
    check_gain_planet(qo_no_s(), ManaColor::Black, ManaColor::Red, 6_160);
}
