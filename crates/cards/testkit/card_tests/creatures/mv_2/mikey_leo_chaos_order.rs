//! `mikey_leo_chaos_order.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever you put a counter on a creature you control", and only once each
/// turn: not for a counter an opponent puts there.
#[test]
fn only_your_own_counters_and_only_the_first() {
    let turtles = card_index("a86117c1-b83d-4350-9a10-a23b7e67e1bd");
    let growth = index::BATTLEGROWTH;
    let mut e = lk::game_now(SEED, &[turtles], &[], &[growth, growth], &[growth]);
    let id = lk::obj(&e, P0, turtles);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    lk::cast_at(&mut e, P0, growth, &[id], &[]);
    assert_eq!(lk::cards_in_hand(&e, P0), 2);
    lk::cast_at(&mut e, P0, growth, &[id], &[]);
    assert_eq!(lk::cards_in_hand(&e, P0), 1);
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P1, growth, &[id], &[]);
    assert_eq!(counters_on(&e, id, CounterKind::P1P1), 3);
    assert_eq!(lk::cards_in_hand(&e, P0), 1);
}
