//! Destroy the creature that dealt damage.
use super::{ManaColor, card_index, dealt_damage};

#[test]
fn avenging_arrow_targets_the_dealer() {
    dealt_damage::play(
        card_index("6c29add6-8524-4a33-9f2e-f792032dd6cd"),
        false,
        &[(ManaColor::White, 3)],
        dealt_damage::remove,
    );
}
