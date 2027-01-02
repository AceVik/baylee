//! `clement_the_worrywort.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// What entered measures what may go back to hand.
#[test]
fn only_a_creature_with_lesser_mana_value_returns() {
    let clement = card_index("57ce5ebd-cfac-4bb9-b010-04d0c285be27");
    let small = index::ORNITHOPTER;
    let mut e = lk::game_now(SEED, &[clement, small], &[], &[index::GRIZZLY_BEARS], &[]);
    let thopter = lk::obj(&e, P0, small);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, P0, index::GRIZZLY_BEARS);
    lk::go_on(&mut e);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    assert_eq!(options, [thopter], "not Clement, nor the Bears themselves");
    lk::aim(&mut e, &[thopter], &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, thopter), Zone::Hand);
}
