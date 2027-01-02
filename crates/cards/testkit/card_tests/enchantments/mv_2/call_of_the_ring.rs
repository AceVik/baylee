//! `call_of_the_ring.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever you choose a creature as your Ring-bearer, you may pay 2 life. If
/// you do, draw a card", beginning with your next upkeep.
#[test]
fn a_bearer_is_worth_a_card() {
    let call = card_index("9fcb920c-b8d7-4a79-a335-f63050182cca");
    let bears = index::GRIZZLY_BEARS;
    for with_a_creature in [false, true] {
        let board = if with_a_creature { &[bears][..] } else { &[] };
        let mut e = lk::game_now(SEED, board, &[], &[call], &[]);
        lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
        cast_with_floating(&mut e, P0, call);
        lk::settle(&mut e);
        lk::next_main(&mut e, P1);
        let hand = lk::cards_in_hand(&e, P0);
        if with_a_creature {
            pass_until(&mut e, |e| {
                matches!(e.pending(), Pending::ChooseCards { .. })
            });
            let bearer = lk::obj(&e, P0, bears);
            lk::resolve_with(&mut e, &[bearer]);
        } else {
            lk::to_step(&mut e, P0, Step::Upkeep);
            lk::settle(&mut e);
        }
        let paid = usize::from(with_a_creature);
        assert_eq!(lk::cards_in_hand(&e, P0), hand + paid);
        assert_eq!(lk::life(&e, P0), if with_a_creature { 18 } else { 20 });
    }
}
