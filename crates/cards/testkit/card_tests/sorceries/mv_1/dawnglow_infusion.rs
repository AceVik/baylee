//! Dawnglow Infusion: X life for green mana spent and X life for white mana
//! spent.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4db813f4-3bd1-4177-9cf7-6c9799a343c5")
}

/// "You gain X life if {G} was spent to cast this spell and X life if {W} was
/// spent to cast this spell."
#[test]
fn each_color_spent_gains_x_life() {
    for (mana, gained) in [
        (&[(ManaColor::Green, 4)][..], 3),
        (&[(ManaColor::White, 4)][..], 3),
        (&[(ManaColor::Green, 1), (ManaColor::White, 3)][..], 6),
    ] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        kit::float(&mut e, P0, mana);
        kit::announce(&mut e, P0, card(), 0, 3, &[], &[]);
        kit::settle(&mut e);
        assert_eq!(kit::life(&e, P0), 20 + gained, "{mana:?}");
    }
}
