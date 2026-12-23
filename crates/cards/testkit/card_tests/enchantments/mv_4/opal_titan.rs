//! Opal Titan: a 4/4 Giant with protection from the colors of the creature
//! spell an opponent cast.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ce06fe83-a8c5-46b7-b30c-b8189d217741")
}

#[test]
fn it_wakes_protected_from_the_spells_colors() {
    let theirs = [index::GRAY_OGRE, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &theirs);
    let titan = kit::obj(&e, P0, card());
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 4)]);
    kit::cast_at(&mut e, P1, index::HILL_GIANT, &[], &[]);
    assert_eq!(pt(&e, titan), (4, 4));
    let types = e.state().object(titan).unwrap().characteristics().types;
    assert!(types.contains(TypeSet::CREATURE));
    assert!(!types.contains(TypeSet::ENCHANTMENT));
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::next_main(&mut e, P0);
    let offer = kit::attack(&mut e, &[titan]);
    assert!(!kit::may_block(&offer, giant, titan), "protection from red");
}

/// Your own creature spell, an opponent's Giant Growth and a creature spell
/// after it woke are all no reason to trigger.
#[test]
fn only_an_opponents_creature_spell_wakes_it_and_only_once() {
    let theirs = [index::GIANT_GROWTH, index::GRIZZLY_BEARS, index::GRAY_OGRE];
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::GRIZZLY_BEARS], &theirs);
    let titan = kit::obj(&e, P0, card());
    let asleep = |e: &Engine<RegistryLookup>| {
        let types = e.state().object(titan).unwrap().characteristics().types;
        types.contains(TypeSet::ENCHANTMENT) && !types.contains(TypeSet::CREATURE)
    };
    kit::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    kit::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    assert!(asleep(&e), "your own spell");
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::next_main(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Green, 6)]);
    kit::cast_at(&mut e, P1, index::GIANT_GROWTH, &[bears], &[]);
    assert!(asleep(&e), "no creature spell");
    kit::cast_at(&mut e, P1, index::GRIZZLY_BEARS, &[], &[]);
    assert_eq!(pt(&e, titan), (4, 4));
    kit::float(&mut e, P1, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut e, P1, index::GRAY_OGRE);
    let stack = e
        .state()
        .zones
        .list(baylee_engine::zone::ZoneLocation::Stack);
    assert_eq!(stack.len(), 1, "it is no enchantment any more");
}
