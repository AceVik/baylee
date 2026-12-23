//! Jin-Gitaxias // The Great Synthesis: a full hand turns it over, and the Saga
//! doubles the hand, clears the board and casts for nothing.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b70c3adb-64ba-49ea-bcf6-6406a58cb453")
}

/// "Whenever you cast a noncreature spell with mana value 3 or greater, draw a
/// card." Divination has 3, Preordain has 1 and Hill Giant is a creature.
#[test]
fn a_weighty_noncreature_spell_draws() {
    let (divination, giant) = (index::DIVINATION, index::HILL_GIANT);
    for (spell, drawn) in [(divination, 3), (index::PREORDAIN, 1), (giant, 0)] {
        let mut e = kit::game_now(SEED, &[card()], &[], &[spell], &[]);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 3), (ManaColor::Red, 1)]);
        cast_with_floating(&mut e, P0, spell);
        if spell == index::PREORDAIN {
            pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
            let Pending::Arrange { cards, .. } = e.pending().clone() else {
                unreachable!()
            };
            let piles = vec![cards, vec![]];
            e.apply(P0, PlayerAction::Arrange { piles }).unwrap();
        }
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P0), drawn);
    }
}

/// "Activate only as a sorcery and only if you have seven or more cards in
/// hand." I doubles the seven cards and lifts the hand limit; II returns the
/// creatures that are no Phyrexians; III casts any number of spells from the
/// hand for nothing, and Jin-Gitaxias comes back.
#[test]
fn the_saga_doubles_the_hand_bounces_and_casts_for_nothing() {
    let (bears, giant, forest) = (index::GRIZZLY_BEARS, index::HILL_GIANT, index::FOREST);
    let hand = [bears, forest, forest, forest, forest, forest, forest];
    let mut e = kit::game_now(SEED, &[card(), giant], &[bears], &hand, &[]);
    let (jin, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, giant));
    let (theirs, held) = (kit::obj(&e, P1, bears), in_hand(&e, P0, bears).unwrap());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    kit::use_ability(&mut e, P0, card(), 2, &[], &[]);
    assert_eq!(e.state().object(jin).unwrap().face_index, 1);
    assert_eq!(kit::cards_in_hand(&e, P0), 14);
    kit::next_main(&mut e, P0);
    assert_eq!(kit::zone_of(&e, mine), Zone::Hand);
    assert_eq!(in_hand(&e, P1, bears), Some(theirs));
    assert_eq!(kit::cards_in_hand(&e, P0), 16, "no discard at the cleanup");
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert!(offer.contains(&held) && offer.contains(&mine));
    assert_eq!(offer.len(), 2, "no land is a spell");
    kit::resolve_with(&mut e, &[held, mine]);
    let landed = [held, mine, jin].map(|id| kit::zone_of(&e, id));
    assert_eq!(landed, [Zone::Battlefield; 3]);
    assert_eq!(e.state().object(jin).unwrap().face_index, 0);
}

/// Six cards are too few.
#[test]
fn six_cards_do_not_turn_it_over() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::FOREST; 6], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    assert!(!kit::offered(&e, card(), P0, 2));
}
