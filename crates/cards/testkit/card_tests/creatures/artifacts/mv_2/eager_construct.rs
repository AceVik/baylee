//! Eager Construct: each player may look at their next card.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("39363190-7f79-4fae-bcfc-b17ec4e07bfe")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// "Each player may scry 1": both are asked, and the one who says yes puts
/// their card away.
#[test]
fn each_player_decides_for_their_own_library() {
    for eager in [P0, P1] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
        let tops = [P0, P1].map(|p| kit::top_of(&e, p, 1)[0]);
        kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        cast_with_floating(&mut e, P0, card());
        let mut asked = vec![];
        wk::drive(
            &mut e,
            |e| {
                on_battlefield(e, P0, card()).is_some()
                    && stack_is_empty(e)
                    && matches!(e.pending(), Pending::Priority { .. })
            },
            |_, pending| match pending {
                Pending::YesNo { player, .. } => {
                    asked.push(*player);
                    Some(PlayerAction::YesNo(*player == eager))
                }
                Pending::Arrange { player, cards, .. } => {
                    assert_eq!((*player, cards.len()), (eager, 1));
                    Some(look_answer(cards, cards))
                }
                _ => None,
            },
        );
        assert_eq!(asked, [P0, P1]);
        for (player, top) in [P0, P1].into_iter().zip(tops) {
            let still = kit::top_of(&e, player, 1)[0] == top;
            assert_eq!(still, player != eager);
        }
    }
}
