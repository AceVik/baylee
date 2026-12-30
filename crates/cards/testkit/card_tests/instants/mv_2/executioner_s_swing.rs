//! The creature that dealt damage gets -5/-5.
use super::{ManaColor, card_index, dealt_damage};

#[test]
fn executioners_swing_targets_the_dealer() {
    dealt_damage::play(
        card_index("bd9ab645-d8ed-4cdd-8d8e-53383b5501ba"),
        false,
        &[(ManaColor::White, 1), (ManaColor::Black, 1)],
        dealt_damage::remove,
    );
}
