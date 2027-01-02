//! `fathom_mage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Whenever a +1/+1 counter is put on this creature": for each counter, not
/// for each time, and a card only for those who want one.
#[test]
fn each_counter_may_draw_a_card() {
    let mage = card_index("93d0e129-e3b5-4aff-9e50-f34771ed00ff");
    let (two, bears) = (index::STAND_TOGETHER, index::GRIZZLY_BEARS);
    let mut e = lk::game_now(SEED, &[mage, bears], &[], &[two], &[]);
    let (id, other) = (lk::obj(&e, P0, mage), lk::obj(&e, P0, bears));
    lk::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    cast_with_floating(&mut e, P0, two);
    lk::aim(&mut e, &[id], &[]);
    lk::aim(&mut e, &[other], &[]);
    lk::go_on(&mut e);
    assert_eq!(
        (
            counters_on(&e, id, CounterKind::P1P1),
            lk::cards_in_hand(&e, P0)
        ),
        (2, 0)
    );
    lk::may(&mut e, P0, true);
    lk::may(&mut e, P0, false);
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, P0), 1);
}
