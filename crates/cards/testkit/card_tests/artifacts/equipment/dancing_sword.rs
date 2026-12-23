//! Dancing Sword, played: when its bearer dies it may dance on alone.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::subtypes;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("da3b12d1-8867-4063-b50d-3b2f5ce0549f")
}

fn the_bearer_dies(dance: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let mut e = kit::game_now(SEED, &[card(), gray_ogre()], &[], &[], &[lightning_bolt()]);
    let sword = kit::obj(&e, P0, card());
    let ogre = kit::obj(&e, P0, gray_ogre());
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, card(), 2, &[ogre], &[]);
    assert_eq!(pt(&e, ogre), (4, 3));
    kill(&mut e, ogre);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, dance);
    kit::settle(&mut e);
    (e, sword)
}

#[test]
fn it_becomes_a_flying_construct_and_is_no_equipment() {
    let (mut e, sword) = the_bearer_dies(true);
    assert_eq!(pt(&e, sword), (2, 1));
    assert!(keywords(&e, sword).contains(baylee_cards_dsl::KeywordSet::FLYING));
    let now = e.state().object(sword).unwrap().characteristics().clone();
    assert!(now.types.contains(TypeSet::ARTIFACT) && now.types.contains(TypeSet::CREATURE));
    assert!(now.subtypes.contains(subtypes::creature::CONSTRUCT));
    assert!(!now.subtypes.contains(subtypes::artifact::EQUIPMENT));

    // Ward {1}: a Bolt whose controller cannot pay is countered.
    kit::to_step(&mut e, P1, Step::End);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P1, lightning_bolt(), &[sword], &[]);
    assert_eq!(
        kit::zone_of(&e, sword),
        Zone::Battlefield,
        "the ward was not paid"
    );
}

#[test]
fn declined_it_stays_an_equipment() {
    let (e, sword) = the_bearer_dies(false);
    let now = e.state().object(sword).unwrap().characteristics();
    assert!(!now.types.contains(TypeSet::CREATURE));
    assert!(now.subtypes.contains(subtypes::artifact::EQUIPMENT));
}
