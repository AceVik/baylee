//! `cards/sorceries/mv_3/psychic_whorl.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Only with a Rat is there a surveil.
#[test]
fn a_rat_adds_the_surveil() {
    for (board, looks) in [(vec![index::TYPHOID_RATS], true), (vec![], false)] {
        let card = index::PSYCHIC_WHORL;
        let mut e = kit::game_now(
            SEED,
            &board,
            &[],
            &[card],
            &[index::GRIZZLY_BEARS, index::HILL_GIANT, index::SOL_RING],
        );
        kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        cast_with_floating(&mut e, P0, card);
        if matches!(e.pending(), Pending::ChoosePlayer { .. }) {
            e.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
        }
        let hand = [index::GRIZZLY_BEARS, index::HILL_GIANT].map(|c| in_hand(&e, P1, c).unwrap());
        pass_until(&mut e, |e| {
            matches!(
                e.pending(),
                Pending::ChooseCards { .. } | Pending::DiscardChoice { .. }
            )
        });
        e.apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: hand.to_vec(),
            },
        )
        .unwrap();
        assert_eq!(e.state().zones.list(ZoneLocation::Hand(P1)).len(), 1);
        assert_eq!(!stack_is_empty(&e), looks, "{:?}", e.pending());
    }
}
