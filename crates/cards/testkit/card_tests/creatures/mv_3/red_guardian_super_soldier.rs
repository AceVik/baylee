//! The entry trigger destroys an opposing creature that dealt damage.
use super::{ManaColor, card_index, dealt_damage};

#[test]
fn red_guardian_targets_the_dealer() {
    dealt_damage::play(
        card_index("e85567e8-1102-4d44-a15b-d5f1fdef8465"),
        true,
        &[(ManaColor::White, 3)],
        dealt_damage::remove,
    );
}
