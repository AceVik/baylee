//! Corpse Explosion, played: as much damage as the exiled creature card had power.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ab715312-0103-4681-b559-520026abd350")
}

/// Raptor Companion is 3/1: three damage to everything, and none to players.
#[test]
fn every_creature_takes_the_exiled_cards_power() {
    let mut e = kit::game_now(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::COLOSSAL_DREADMAW, gray_ogre()],
        &[card(), index::RAPTOR_COMPANION],
        &[],
    );
    let companion = kit::into_graveyard(&mut e, P0, index::RAPTOR_COMPANION);
    let mine = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let dreadmaw = kit::obj(&e, P1, index::COLOSSAL_DREADMAW);
    let ogre = kit::obj(&e, P1, gray_ogre());
    let before = [kit::life(&e, P0), kit::life(&e, P1)];
    kit::float(&mut e, P0, &[(ManaColor::Black, 2), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, card());
    kit::drive(&mut e, &[companion], true, 0);
    assert_eq!(kit::zone_of(&e, companion), Zone::Exile);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard, "yours too");
    assert_eq!(kit::zone_of(&e, ogre), Zone::Graveyard);
    assert_eq!(kit::damage_on(&e, dreadmaw), 3);
    assert_eq!([kit::life(&e, P0), kit::life(&e, P1)], before);
}

#[test]
fn without_a_creature_card_in_your_graveyard_it_cannot_be_cast() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[card(), index::DIVINATION],
        &[index::GRIZZLY_BEARS],
    );
    kit::into_graveyard(&mut e, P0, index::DIVINATION);
    kit::into_graveyard(&mut e, P1, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2), (ManaColor::Red, 1)]);
    assert!(!kit::castable(&e, P0, card()));
}
