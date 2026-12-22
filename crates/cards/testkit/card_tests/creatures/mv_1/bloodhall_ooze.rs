//! `cards/creatures/mv_1/bloodhall_ooze.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn a_black_and_a_green_permanent_are_a_counter_each() {
    for (other, grown) in [
        (vec![index::BLACK_KNIGHT, index::GRIZZLY_BEARS], 2),
        (vec![index::GRIZZLY_BEARS], 1),
        (vec![index::HILL_GIANT], 0),
    ] {
        let card = index::BLOODHALL_OOZE;
        let mut e = kit::game_now(SEED, &other, &[], &[card], &[]);
        let id = in_hand(&e, P0, card).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P0, card);
        kit::settle(&mut e);
        kit::next_main(&mut e, P0);
        assert_eq!(counters_on(&e, id, CounterKind::P1P1), grown);
    }
}
