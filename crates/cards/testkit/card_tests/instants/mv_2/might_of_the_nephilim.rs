//! Might of the Nephilim: two power and toughness for each color of its
//! target.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4fda9b70-8da5-4292-b05a-0a0e5a2ad809")
}

/// "Target creature gets +2/+2 until end of turn for each of its colors."
#[test]
fn each_color_of_the_target_counts() {
    for (name, colors) in [
        (index::DARKSTEEL_MYR, 0),
        (index::GRIZZLY_BEARS, 1),
        (index::AZORIUS_FIRST_WING, 2),
    ] {
        // Creatures of other colors are around and do not count.
        let around = [name, index::HILL_GIANT, index::SERRA_ANGEL];
        let mut e = kit::game_now(SEED, &around, &[], &[card()], &[]);
        let target = kit::obj(&e, P0, name);
        let (power, toughness) = pt(&e, target);
        kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        kit::cast_at(&mut e, P0, card(), &[target], &[]);
        assert_eq!(
            pt(&e, target),
            (power + 2 * colors, toughness + 2 * colors),
            "{name:?}"
        );
    }
}
