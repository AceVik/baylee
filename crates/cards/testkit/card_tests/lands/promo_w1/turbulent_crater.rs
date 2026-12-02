//! `cards/sets/2026-q4/src/frc/turbulent_crater.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn turbulent_crater() -> CardIndex {
    card_index("e86a0b64-fe4a-4ea8-99e8-35860dbac765")
}

#[test]
fn turbulent_crater_checks_opponents_for_eight_lands_and_makes_black_or_red() {
    use baylee_core::generated::subtypes::land;
    check_turbulent_dual(
        turbulent_crater(),
        land::SWAMP,
        land::MOUNTAIN,
        ManaColor::Black,
        ManaColor::Red,
        6_170,
    );
}
