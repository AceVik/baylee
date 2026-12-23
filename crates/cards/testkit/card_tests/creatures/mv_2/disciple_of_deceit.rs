//! Disciple of Deceit: untapped, it trades a card for one of the same mana
//! value.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("34ace274-8401-4e3c-89cd-75fe2337bf7d")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// P0's Disciple attacked last turn and untaps. P0 is asked for a nonland card
/// and gives Divination or nothing; the game, Divination and the library.
fn untapped(gives: bool) -> (Engine<RegistryLookup>, ObjectId, Vec<ObjectId>) {
    let cards = [
        forest(),
        index::GRIZZLY_BEARS,
        index::GRAY_OGRE,
        index::HILL_GIANT,
        forest(),
    ];
    let hand = [&[index::DIVINATION, forest()], &cards[..]].concat();
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let disciple = kit::obj(&e, P0, card());
    let divination = in_hand(&e, P0, index::DIVINATION).unwrap();
    kit::attack(&mut e, &[disciple]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    let library = wk::replace_library(&mut e, P0, &cards);
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!((player, offer), (P0, vec![divination]), "a nonland card");
    kit::choose(
        &mut e,
        if gives {
            std::slice::from_ref(&divination)
        } else {
            &[]
        },
    );
    (e, divination, library)
}

#[test]
fn it_finds_a_card_of_the_discarded_ones_mana_value() {
    let (mut e, divination, library) = untapped(true);
    assert_eq!(kit::card_choice(&mut e), (P0, vec![library[2]]), "three");
    kit::choose(&mut e, &[library[2]]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, divination), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, library[2]), Zone::Hand);
}

#[test]
fn without_a_discard_there_is_no_search() {
    let (mut e, divination, library) = untapped(false);
    kit::settle(&mut e);
    assert_eq!(e.state().turn.step, Step::Upkeep);
    assert_eq!(kit::zone_of(&e, divination), Zone::Hand);
    assert_eq!(kit::top_of(&e, P0, 5), library, "nor a shuffle");
}
