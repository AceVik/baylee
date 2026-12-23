//! Seasoned Pyromancer: an Elemental for each nonland card discarded, and two
//! more out of the graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("02238355-9c84-4ae0-b850-269f460144a8")
}

/// "Discard two cards, then draw two cards. For each nonland card discarded
/// this way, create a 1/1": the land card discarded makes none.
#[test]
fn only_a_discarded_nonland_card_makes_an_elemental() {
    let bears = index::GRIZZLY_BEARS;
    let hand = [card(), bears, bears, forest()];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let (spell, land) = (
        in_hand(&e, P0, bears).unwrap(),
        in_hand(&e, P0, forest()).unwrap(),
    );
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P0, card());
    let (chooser, offer) = kit::card_choice(&mut e);
    assert_eq!((chooser, offer.len()), (P0, 3));
    kit::choose(&mut e, &[spell, land]);
    kit::settle(&mut e);
    assert_eq!(kit::cards_in_hand(&e, P0), 3, "two went, two came");
    let tokens = tokens_of(&e, P0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (1, 1));
}

/// With no card in hand nothing is discarded, and two are drawn all the same.
#[test]
fn an_empty_hand_still_draws_two() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::cards_in_hand(&e, P0), 2);
    assert!(tokens_of(&e, P0).is_empty());
}

/// "{3}{R}{R}, Exile this card from your graveyard."
#[test]
fn from_the_graveyard_it_makes_two_elementals() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let dead = kit::into_graveyard(&mut e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 5)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(tokens_of(&e, P0).len(), 2);
    assert_eq!(kit::zone_of(&e, dead), Zone::Exile);
}
