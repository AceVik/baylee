//! Pedantic Learning (ODY #90), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Whenever a land card is put into your graveyard from your library, you
/// may pay {1}. If you do, draw a card." Millstone puts a Forest and the Bears
/// there: one question, one mana, one card.
#[test]
fn pedantic_learning_draws_for_a_milled_land() {
    for revision in [5, baylee_core::preset::RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::PEDANTIC_LEARNING, index::MILLSTONE],
            &[],
            &[index::GRIZZLY_BEARS],
            &[],
        );
        let bears = lk::put_on_top(&mut e, lk::P0, index::GRIZZLY_BEARS);
        lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
        activate(&mut e, lk::P0, index::MILLSTONE, 0);
        if matches!(e.pending(), Pending::ChooseTargets { .. }) {
            lk::aim(&mut e, &[], &[lk::P0]);
        } else {
            e.apply(lk::P0, PlayerAction::ChoosePlayer(lk::P0)).unwrap();
        }
        let held = lk::cards_in_hand(&e, lk::P0);
        lk::resolve_with(&mut e, &[]);
        assert_eq!(lk::zone_of(&e, bears), Zone::Graveyard);
        let drawn = usize::from(revision > 5);
        assert_eq!(lk::cards_in_hand(&e, lk::P0) - held, drawn);
        assert_eq!(
            lk::pool_total(&e, lk::P0),
            2 - drawn as u64,
            "revision {revision}: paid once, for the land"
        );
    }
}
