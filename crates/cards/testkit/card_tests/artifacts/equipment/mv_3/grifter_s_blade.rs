//! Grifter's Blade: it enters on a creature of yours.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fe8b7835-a9b2-4a8d-964a-471430f1d143")
}

/// The Bears are offered and not their Giant; they carry it without an equip.
/// With no creature of yours it enters alone.
#[test]
fn it_enters_attached() {
    let bears = index::GRIZZLY_BEARS;
    for there in [true, false] {
        let board = [bears];
        let board = &board[..usize::from(there)];
        let mut e = kit::game_now(SEED, board, &[index::HILL_GIANT], &[card()], &[]);
        cast_with_floating(&mut e, P0, card());
        pass_until(&mut e, |e| {
            stack_is_empty(e) || matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert_eq!(matches!(e.pending(), Pending::ChooseCards { .. }), there);
        if there {
            let bear = kit::obj(&e, P0, bears);
            let (_, options) = kit::card_choice(&e);
            assert_eq!(options, vec![bear], "a creature of yours");
            let objects = options;
            e.apply(P0, PlayerAction::ChooseObjects { objects })
                .unwrap();
            assert_eq!(pt(&e, bear), (3, 3));
        }
        let own = kit::obj(&e, P0, card());
        let host = e.state().object(own).unwrap().attached_to;
        assert_eq!(host, there.then(|| kit::obj(&e, P0, bears)));
    }
}
