//! Rescuer Sphinx: a permanent taken back makes it bigger.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d4c4ad11-7e71-4ad0-aee7-58ac7b1b38f8")
}

/// Your Bears are offered, not your Forest and not their Giant; taken back they
/// are a counter, left alone they are none.
#[test]
fn a_permanent_returned_is_a_counter() {
    let bears = index::GRIZZLY_BEARS;
    for back in [true, false] {
        let board = [bears, index::FOREST];
        let mut e = kit::game_now(SEED, &board, &[index::HILL_GIANT], &[card()], &[]);
        let bear = kit::obj(&e, P0, bears);
        cast_with_floating(&mut e, P0, card());
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseCards { .. })
        });
        let (player, options) = kit::card_choice(&e);
        assert_eq!((player, options), (P0, vec![bear]));
        let objects = if back { vec![bear] } else { vec![] };
        e.apply(P0, PlayerAction::ChooseObjects { objects })
            .unwrap();
        let own = kit::obj(&e, P0, card());
        let size = if back { (4, 3) } else { (3, 2) };
        assert_eq!(pt(&e, own), size);
        assert_eq!(in_hand(&e, P0, bears).is_some(), back);
    }
}
