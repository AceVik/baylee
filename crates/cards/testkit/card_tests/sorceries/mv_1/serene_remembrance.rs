//! Serene Remembrance: it is shuffled away itself, with up to three cards of
//! one graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("f980c8b4-4cd7-42d2-82d5-96e3275b2647")
}

/// "Shuffle Serene Remembrance and up to three target cards from a single
/// graveyard into their owners' libraries."
#[test]
fn it_goes_with_the_cards_of_one_graveyard() {
    let (ogre, bolt) = (index::GRAY_OGRE, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), ogre], &[ogre, bolt]);
    let mine = kit::into_graveyard(&mut e, P0, ogre);
    let theirs = [ogre, bolt].map(|c| kit::into_graveyard(&mut e, P1, c));
    let spell = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, card());
    let Pending::ChooseTargets { min, max, .. } = e.pending().clone() else {
        panic!("targets were expected, got {:?}", e.pending())
    };
    assert_eq!((min, max), (0, 3));
    let mixed = PlayerAction::ChooseTargets {
        objects: vec![mine, theirs[0]],
        players: vec![],
    };
    assert!(e.apply(P0, mixed).is_err(), "two graveyards");
    kit::aim(&mut e, &theirs, &[]);
    kit::settle(&mut e);
    assert!(
        theirs
            .iter()
            .all(|&id| kit::zone_of(&e, id) == Zone::Library)
    );
    assert_eq!(kit::zone_of(&e, spell), Zone::Library);
    assert_eq!(e.state().object(spell).unwrap().zone_owner, Some(P0));
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
}

/// "You may choose zero targets", and the spell is still shuffled away.
#[test]
fn it_is_shuffled_away_alone_as_well() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let spell = in_hand(&e, P0, card()).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(kit::zone_of(&e, spell), Zone::Library);
}
