//! `cards/sets/2026-q4/src/frc/turbulent_shore.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn turbulent_shore() -> CardIndex {
    card_index("c13c5f07-dac5-47d0-a088-e24b9fbec3c5")
}

#[test]
fn turbulent_shore_checks_opponents_for_eight_lands_and_makes_white_or_blue() {
    use baylee_core::generated::subtypes::land;
    check_turbulent_dual(
        turbulent_shore(),
        land::PLAINS,
        land::ISLAND,
        ManaColor::White,
        ManaColor::Blue,
        6_180,
    );
}
