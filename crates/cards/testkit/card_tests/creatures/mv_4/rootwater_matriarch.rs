//! Rootwater Matriarch: a creature is hers for as long as it is enchanted,
//! whatever becomes of the Matriarch.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1d260526-db57-486d-b0bc-d523139a0148")
}

#[test]
fn control_lasts_while_the_creature_is_enchanted() {
    let hand = [index::HOLY_STRENGTH, index::DISENCHANT];
    let own = [card(), index::CLAWS_OF_GIX];
    let mut e = kit::game_now(SEED, &own, &[index::HILL_GIANT], &hand, &[]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let matriarch = kit::obj(&e, P0, card());
    let owner = |e: &Engine<RegistryLookup>| e.state().object(giant).unwrap().controller;
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::HOLY_STRENGTH, &[giant], &[]);
    kit::use_ability(&mut e, P0, card(), 0, &[giant], &[]);
    assert_eq!(owner(&e), P0);
    // The Matriarch is no part of the duration.
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    let claws = kit::obj(&e, P0, index::CLAWS_OF_GIX);
    e.apply(
        P0,
        PlayerAction::ActivateAbility {
            source: claws,
            ability_index: 0,
        },
    )
    .unwrap();
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[matriarch]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, matriarch), Zone::Graveyard);
    assert_eq!(owner(&e), P0);
    let aura = kit::obj(&e, P0, index::HOLY_STRENGTH);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    kit::cast_at(&mut e, P0, index::DISENCHANT, &[aura], &[]);
    assert_eq!(owner(&e), P1, "no longer enchanted");
}

/// CR 611.2b: a duration that is over before it begins does nothing, and an
/// Aura that comes later does not start it.
#[test]
fn a_creature_without_an_aura_is_not_taken() {
    let hand = [index::HOLY_STRENGTH];
    let mut e = kit::game_now(SEED, &[card()], &[index::HILL_GIANT], &hand, &[]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::use_ability(&mut e, P0, card(), 0, &[giant], &[]);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::HOLY_STRENGTH, &[giant], &[]);
    assert_eq!(e.state().object(giant).unwrap().controller, P1);
}
