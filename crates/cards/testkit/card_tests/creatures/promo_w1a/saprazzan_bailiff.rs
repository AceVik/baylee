//! `cards/creatures/promo_w1a/saprazzan_bailiff.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn saprazzan_bailiff() -> CardIndex {
    card_index("1f861517-ac53-4218-b62e-35e971098b6d")
}

/// Saprazzan Bailiff ({3}{U}{U} 2/2 Merfolk):
/// "When this creature enters, exile all artifact and enchantment cards from
/// all graveyards.
/// When this creature leaves the battlefield, return all artifact and
/// enchantment cards from all graveyards to their owners' hands."
#[test]
fn saprazzan_bailiff_exiles_on_entry_and_returns_to_owners_hands_on_departure() {
    let mut e = lk::game(
        SEED,
        &[sol_ring(), index::MIND_STONE, grizzly_bears()],
        &[sylvan_library(), sterling_grove(), gray_ogre()],
        &[saprazzan_bailiff(), unsummon()],
        &[],
    );
    let ring = lk::obj(&e, lk::P0, sol_ring());
    let stone = lk::obj(&e, lk::P0, index::MIND_STONE);
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let library = lk::obj(&e, lk::P1, sylvan_library());
    let grove = lk::obj(&e, lk::P1, sterling_grove());
    let ogre = lk::obj(&e, lk::P1, gray_ogre());

    // Seed both graveyards with an artifact/enchantment and a creature before entry.
    bury(&mut e, &[ring, bears, library, ogre]);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 6)]);
    cast_with_floating(&mut e, lk::P0, saprazzan_bailiff());
    lk::settle(&mut e);
    let bailiff = lk::obj(&e, lk::P0, saprazzan_bailiff());

    assert_eq!(lk::zone_of(&e, ring), Zone::Exile);
    assert_eq!(lk::zone_of(&e, library), Zone::Exile);
    assert!(in_graveyard(&e, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&e, lk::P1, gray_ogre()).is_some());

    // Put a second artifact (P0) and enchantment (P1) into graveyards, then bounce Bailiff.
    bury(&mut e, &[stone, grove]);
    lk::cast_at(&mut e, lk::P0, unsummon(), &[bailiff], &[]);

    assert!(in_hand(&e, lk::P0, index::MIND_STONE).is_some());
    assert!(in_hand(&e, lk::P1, sterling_grove()).is_some());
    assert!(in_graveyard(&e, lk::P0, grizzly_bears()).is_some());
    assert!(in_graveyard(&e, lk::P1, gray_ogre()).is_some());
    assert_eq!(lk::zone_of(&e, ring), Zone::Exile);
    assert_eq!(lk::zone_of(&e, library), Zone::Exile);
}
