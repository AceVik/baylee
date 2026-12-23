//! Fumble: a creature goes back to its owner's hand and everything it wore is
//! yours.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("cbf68ddd-596f-4b2d-b93c-3b7976ba4d37")
}
use baylee_card_testkit::card_tests::aura_kit as ak;

/// The opponent's creature wears an Aura and an Equipment: both change hands
/// for good and are put on another creature together.
#[test]
fn what_it_wore_changes_hands() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let (sword, strength) = (index::SHORT_SWORD, index::HOLY_STRENGTH);
    let mut e = kit::game_now(SEED, &[bears], &[giant, sword], &[card()], &[strength]);
    let (bears, giant) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, giant));
    let sword = kit::obj(&e, P1, sword);
    reach_their_main_phase(&mut e, P1);
    let aura = ak::cast_aura(&mut e, P1, strength, giant, &[(ManaColor::White, 1)]);
    kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
    kit::use_ability(&mut e, P1, index::SHORT_SWORD, 0, &[giant], &[]);
    assert_eq!(pt(&e, giant), (5, 6));

    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim(&mut e, &[giant], &[]);
    let (chooser, offer) = kit::card_choice(&mut e);
    assert_eq!((chooser, offer), (P0, vec![bears]), "another creature");
    kit::choose(&mut e, &[bears]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, giant), Zone::Hand);
    for worn in [aura, sword] {
        assert_eq!(ak::attached_to(&e, worn), Some(bears));
        assert_eq!(ak::controller_of(&e, worn), P0);
    }
    assert_eq!(pt(&e, bears), (4, 5));
    kit::next_main(&mut e, P0);
    assert_eq!(ak::controller_of(&e, sword), P0, "for good");
}

/// With no other creature the Equipment is yours unattached, and the Aura,
/// attached to nothing, is put into its owner's graveyard.
#[test]
fn without_another_creature_the_equipment_is_yours_all_the_same() {
    let giant = index::HILL_GIANT;
    let (sword, strength) = (index::SHORT_SWORD, index::HOLY_STRENGTH);
    let mut e = kit::game_now(SEED, &[], &[giant, sword], &[card()], &[strength]);
    let (giant, sword) = (kit::obj(&e, P1, giant), kit::obj(&e, P1, sword));
    reach_their_main_phase(&mut e, P1);
    let aura = ak::cast_aura(&mut e, P1, strength, giant, &[(ManaColor::White, 1)]);
    kit::float(&mut e, P1, &[(ManaColor::White, 1)]);
    kit::use_ability(&mut e, P1, index::SHORT_SWORD, 0, &[giant], &[]);
    kit::pass_once(&mut e);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, card(), &[giant], &[]);
    assert_eq!(kit::zone_of(&e, giant), Zone::Hand);
    assert_eq!(ak::controller_of(&e, sword), P0);
    assert_eq!(ak::attached_to(&e, sword), None);
    assert_eq!(kit::zone_of(&e, aura), Zone::Graveyard);
    assert!(in_graveyard(&e, P1, strength).is_some(), "its owner's");
}
