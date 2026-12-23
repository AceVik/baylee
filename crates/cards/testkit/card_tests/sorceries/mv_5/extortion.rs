//! Extortion: up to two cards of the hand it looked at.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8841fdb9-0565-4ef5-814c-293c14242741")
}

/// "Look at target player's hand and choose up to two cards from it. That player discards those
/// cards."
#[test]
fn up_to_two_chosen_cards_are_discarded() {
    for picks in 0..=2 {
        let hand = [forest(), index::GRIZZLY_BEARS, gray_ogre()];
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &hand);
        kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
        cast_with_floating(&mut e, P0, card());
        kit::aim_player(&mut e, P1);

        let (viewer, seen) = kit::card_choice(&mut e);
        assert_eq!((viewer, seen.len()), (P0, 3), "the whole hand is looked at");
        kit::choose(&mut e, &[]);
        let (chooser, options) = kit::card_choice(&mut e);
        assert_eq!((chooser, options.len()), (P0, 3));
        let Pending::ChooseCards { min, max, .. } = *e.pending() else {
            unreachable!()
        };
        assert_eq!((min, max), (0, 2));
        kit::choose(&mut e, &options[..picks]);
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P1), 3 - picks);
        assert!(
            options[..picks]
                .iter()
                .all(|id| kit::zone_of(&e, *id) == Zone::Graveyard)
        );
    }
}

/// Until rules revision 5 the hand was looked at and nothing was discarded
/// (`COMPAT(rules_revision 6)`).
#[test]
fn a_game_at_revision_five_only_looks() {
    let hand = [forest(), gray_ogre()];
    let mut e = kit::game_at(5, SEED, &[], &[], &[card()], &hand);
    kit::float(&mut e, P0, &[(ManaColor::Black, 5)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim_player(&mut e, P1);
    let (_, seen) = kit::card_choice(&mut e);
    assert_eq!(seen.len(), 2);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P1), 2);
}
