//! Stalwart Valkyrie, played: two mana and a creature card from the graveyard pay for her.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::P0;

fn card() -> CardIndex {
    card_index("b6b4c459-9c8b-4b95-8706-05d972b8daea")
}

#[test]
fn a_dead_creature_pays_half_the_price() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), gray_ogre(), plains()], &[]);
    let ogre = kit::into_graveyard(&mut e, P0, gray_ogre());
    let land = kit::into_graveyard(&mut e, P0, plains());
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[land, ogre]);
    let valkyrie = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, valkyrie), (3, 2));
    assert!(keywords(&e, valkyrie).contains(baylee_cards_dsl::KeywordSet::FLYING));
    assert_eq!(kit::zone_of(&e, ogre), Zone::Exile);
    assert_eq!(
        kit::zone_of(&e, land),
        Zone::Graveyard,
        "a creature card, not a land"
    );
}

#[test]
fn without_a_creature_card_two_mana_are_too_few() {
    let mut e = kit::game_now(SEED, &[], &[], &[card(), plains()], &[]);
    kit::into_graveyard(&mut e, P0, plains());
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    assert!(!kit::castable(&e, P0, card()));
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    assert!(kit::castable(&e, P0, card()));
}
