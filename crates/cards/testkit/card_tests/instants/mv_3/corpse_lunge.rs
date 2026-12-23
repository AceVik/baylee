//! Corpse Lunge, played: the card it was paid with says how much, for its copy as well.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1392cfbc-ea8a-4eb3-8680-ddd12a3bbb6d")
}

#[test]
fn the_target_takes_the_exiled_cards_power() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::COLOSSAL_DREADMAW, gray_ogre()],
        &[card(), index::RAPTOR_COMPANION, index::GRIZZLY_BEARS],
        &[],
    );
    let companion = kit::into_graveyard(&mut e, P0, index::RAPTOR_COMPANION);
    let bears = kit::into_graveyard(&mut e, P0, index::GRIZZLY_BEARS);
    let dreadmaw = kit::obj(&e, P1, index::COLOSSAL_DREADMAW);
    let ogre = kit::obj(&e, P1, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::drive(&mut e, &[dreadmaw, companion], true, 0);
    assert_eq!(kit::zone_of(&e, companion), Zone::Exile);
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard, "one card");
    kit::settle(&mut e);
    assert_eq!(kit::damage_on(&e, dreadmaw), 3);
    assert_eq!(kit::damage_on(&e, ogre), 0);
}

/// CR 707.10: Fork's copy uses the card that paid for the original.
#[test]
fn a_copy_deals_as_much() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::COLOSSAL_DREADMAW],
        &[card(), index::RAPTOR_COMPANION, index::FORK],
        &[],
    );
    let companion = kit::into_graveyard(&mut e, P0, index::RAPTOR_COMPANION);
    let dreadmaw = kit::obj(&e, P1, index::COLOSSAL_DREADMAW);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::drive(&mut e, &[dreadmaw, companion], true, 0);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, index::FORK);
    let lunge = e.state().zones.list(ZoneLocation::Stack)[0];
    kit::aim(&mut e, &[lunge], &[]);
    kit::resolve_with(&mut e, &[dreadmaw]);
    assert_eq!(
        kit::zone_of(&e, dreadmaw),
        Zone::Graveyard,
        "three and three"
    );
}
