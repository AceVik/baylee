//! `cards/sets/2026-q4/src/frc/turbulent_wetlands.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn turbulent_wetlands() -> CardIndex {
    card_index("b51c8659-ec4f-4213-beb1-49a7acd7366c")
}

#[test]
fn turbulent_wetlands_checks_opponents_for_eight_lands_and_makes_blue_or_black() {
    use baylee_core::generated::subtypes::land;
    check_turbulent_dual(
        turbulent_wetlands(),
        land::ISLAND,
        land::SWAMP,
        ManaColor::Blue,
        ManaColor::Black,
        6_190,
    );
}
