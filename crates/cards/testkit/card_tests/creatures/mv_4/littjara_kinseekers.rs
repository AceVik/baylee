//! `cards/creatures/mv_4/littjara_kinseekers.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The changeling is one of the three; a creature of each type is not.
#[test]
fn it_counts_itself_among_three_of_a_type() {
    for (board, counter) in [
        ([index::LLANOWAR_ELVES, index::FYNDHORN_ELVES], 1),
        ([index::LLANOWAR_ELVES, index::GRIZZLY_BEARS], 0),
    ] {
        let card = index::LITTJARA_KINSEEKERS;
        let mut e = kit::game_now(SEED, &board, &[], &[card], &[]);
        let id = in_hand(&e, P0, card).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
        cast_with_floating(&mut e, P0, card);
        pass_until(&mut e, |e| {
            stack_is_empty(e) || !matches!(e.pending(), Pending::Priority { .. })
        });
        assert_eq!(counters_on(&e, id, CounterKind::P1P1), counter);
    }
}
