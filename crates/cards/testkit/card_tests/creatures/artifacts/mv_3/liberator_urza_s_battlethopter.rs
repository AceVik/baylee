//! `liberator_urza_s_battlethopter.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// More mana than its power makes it grow, and both are compared again as the
/// ability resolves.
#[test]
fn it_grows_by_a_spell_that_cost_more_than_its_power() {
    let liberator = card_index("798a4a6f-7443-4e8e-afcb-0a694fdfcbb3");
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = lk::game_now(
        SEED,
        &[liberator],
        &[],
        &[bears, bears, giant, index::GIANT_GROWTH],
        &[],
    );
    let thopter = lk::obj(&e, P0, liberator);
    // Two is more than one, and then no more than two.
    for _ in 0..2 {
        lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
        lk::cast_at(&mut e, P0, bears, &[], &[]);
        assert_eq!(pt(&e, thopter), (2, 3));
    }
    lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
    let card = in_hand(&e, P0, giant).unwrap();
    lk::cast_card(&mut e, P0, card, &[], &[], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P0, index::GIANT_GROWTH, &[thopter], &[]);
    assert_eq!(counters_on(&e, thopter, CounterKind::P1P1), 1);
}
