//! Helm of Kaldra: with sword and shield beside it, Kaldra rises and wears all three.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::P0;

fn card() -> CardIndex {
    card_index("38a3c87f-006e-4fc2-8c67-77b5bbb0471f")
}

/// Kaldra, if there is one.
fn kaldra(e: &Engine<RegistryLookup>) -> Option<ObjectId> {
    let field = e.state().zones.list(ZoneLocation::Battlefield);
    field.iter().copied().find(|id| {
        let object = e.state().object(*id).unwrap();
        object
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::AVATAR)
    })
}

/// "{1}: If you control Equipment named Helm of Kaldra, Sword of Kaldra, and Shield of Kaldra, create
/// Kaldra, a legendary 4/4 colorless Avatar creature token. Attach those Equipment to it."
#[test]
fn the_three_equipment_make_kaldra_and_go_to_it() {
    let (sword, shield) = (index::SWORD_OF_KALDRA, index::SHIELD_OF_KALDRA);
    let mut e = kit::game_now(SEED, &[card(), sword, shield], &[], &[], &[]);
    let gear = [card(), sword, shield].map(|piece| kit::obj(&e, P0, piece));
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    activate(&mut e, P0, card(), 1);
    kit::resolve_with(&mut e, &gear);

    let avatar = kaldra(&e).expect("Kaldra is there");
    for piece in gear {
        assert_eq!(e.state().object(piece).unwrap().attached_to, Some(avatar));
    }
    assert_eq!(pt(&e, avatar), (9, 9), "the sword's +5/+5 on a 4/4");
    for keyword in [
        KeywordSet::FIRST_STRIKE,
        KeywordSet::TRAMPLE,
        KeywordSet::HASTE,
        KeywordSet::INDESTRUCTIBLE,
    ] {
        assert!(keywords(&e, avatar).contains(keyword));
    }
}

/// The question is asked as the ability resolves: with one of them missing nothing happens.
#[test]
fn without_the_shield_nothing_comes() {
    let mut e = kit::game_now(SEED, &[card(), index::SWORD_OF_KALDRA], &[], &[], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(kaldra(&e), None);
}
