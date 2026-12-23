//! Reward the Faithful (SCG #22), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Any number of target players each gain life equal to the greatest mana
/// value among permanents you control."
#[test]
fn reward_the_faithful_gives_each_target_the_greatest_mana_value() {
    for (targets, gained) in [
        (vec![lk::P0, lk::P1], [3, 3]),
        (vec![lk::P1], [0, 3]),
        (vec![], [0, 0]),
    ] {
        let mut e = lk::game_now(
            SEED,
            &[gray_ogre(), sol_ring()],
            &[index::SERRA_ANGEL],
            &[index::REWARD_THE_FAITHFUL],
            &[],
        );
        lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
        lk::cast_at(&mut e, lk::P0, index::REWARD_THE_FAITHFUL, &[], &targets);
        let now = [lk::P0, lk::P1].map(|seat| lk::life(&e, seat) - 20);
        assert_eq!(now, gained, "{targets:?}");
    }
}
