//! Archfiend's Vessel, played: from the graveyard it makes way for a Demon.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("62c240ac-f2dd-4e39-9e82-50307efa833e")
}

#[test]
fn raised_from_the_graveyard_it_becomes_a_demon() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), index::ZOMBIFY], &[]);
    let vessel = kit::into_graveyard(&mut e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
    kit::cast_at(&mut e, P0, index::ZOMBIFY, &[vessel], &[]);
    assert_eq!(kit::zone_of(&e, vessel), Zone::Exile);
    let demons = tokens_of(&e, P0);
    assert_eq!(demons.len(), 1);
    assert_eq!(pt(&e, demons[0]), (5, 5));
    assert!(keywords(&e, demons[0]).contains(baylee_cards_dsl::KeywordSet::FLYING));
}

#[test]
fn cast_from_the_hand_it_stays() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(
        kit::zone_of(&e, kit::obj(&e, P0, card())),
        Zone::Battlefield
    );
    assert!(tokens_of(&e, P0).is_empty());
}
