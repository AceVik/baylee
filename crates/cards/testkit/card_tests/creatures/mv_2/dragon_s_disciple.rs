//! Dragon's Disciple: a Dragon shown or on the battlefield is a counter.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3e5d3574-cc92-434a-a210-fcda906391c8")
}

/// "You may reveal a Dragon card from your hand. If you do or if you control a
/// Dragon": shown, not shown, and on the battlefield with nothing to show.
#[test]
fn a_dragon_is_worth_a_counter() {
    let dragon = index::SHIVAN_DRAGON;
    for (held, shown, there, counters) in [
        (true, true, false, 1),
        (true, false, false, 0),
        (false, false, true, 1),
        (false, false, false, 0),
    ] {
        let board = [dragon];
        let hand = [card(), dragon];
        let (board, hand) = (&board[..usize::from(there)], &hand[..1 + usize::from(held)]);
        let mut e = kit::game_now(SEED, board, &[], hand, &[]);
        cast_with_floating(&mut e, P0, card());
        pass_until(&mut e, |e| {
            stack_is_empty(e) || matches!(e.pending(), Pending::ChooseCards { .. })
        });
        assert_eq!(matches!(e.pending(), Pending::ChooseCards { .. }), held);
        if held {
            let (player, options) = kit::card_choice(&e);
            assert_eq!((player, options.len()), (P0, 1), "the Dragon alone");
            let objects = if shown { options } else { vec![] };
            e.apply(P0, PlayerAction::ChooseObjects { objects })
                .unwrap();
        }
        let own = kit::obj(&e, P0, card());
        assert_eq!(counters_on(&e, own, CounterKind::P1P1), counters);
        assert_eq!(in_hand(&e, P0, dragon).is_some(), held, "it stays in hand");
    }
}
