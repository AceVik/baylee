//! Earnest Fellowship: each creature has protection from each of its own
//! colors, as they are now.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("26f87a39-29ed-4649-b5d8-204f6a40a41d")
}

/// Two red creatures of two players: the Ogre may not be blocked by the red
/// Giant, the green Bears may be.
#[test]
fn creatures_of_one_color_cannot_block_each_other() {
    let own = [card(), index::GRAY_OGRE, index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &own, &[index::HILL_GIANT], &[], &[]);
    let ogre = kit::obj(&e, P0, index::GRAY_OGRE);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let offer = kit::attack(&mut e, &[ogre, bears]);
    assert!(!kit::may_block(&offer, giant, ogre));
    assert!(kit::may_block(&offer, giant, bears));
}

/// A red spell may aim at the green creature and not at the red one, whoever
/// controls them, and colorless creatures are protected from nothing.
#[test]
fn a_spell_of_its_color_cannot_target_it() {
    let hand = [index::GIANT_GROWTH, index::UNSUMMON];
    let own = [card(), index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::Blue, 1)]);
    assert!(
        !kit::castable(&e, P0, index::GIANT_GROWTH),
        "green at green"
    );
    assert!(kit::castable(&e, P0, index::UNSUMMON), "blue at green");
    let own = [card(), index::ORNITHOPTER];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1), (ManaColor::Blue, 1)]);
    assert!(kit::castable(&e, P0, index::GIANT_GROWTH));
    assert!(kit::castable(&e, P0, index::UNSUMMON));
}

/// Damage from a source of its color is prevented and an Aura of its color
/// falls off (CR 702.16c, 702.16e).
#[test]
fn auras_fall_off_and_damage_is_prevented() {
    let hand = [card(), index::HOLY_STRENGTH, index::PYROCLASM];
    let own = [
        index::ELITE_VANGUARD,
        index::GRAY_OGRE,
        index::GRIZZLY_BEARS,
    ];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    let ogre = kit::obj(&e, P0, index::GRAY_OGRE);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let vanguard = kit::obj(&e, P0, index::ELITE_VANGUARD);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    kit::cast_at(&mut e, P0, index::HOLY_STRENGTH, &[vanguard], &[]);
    assert_eq!(pt(&e, vanguard), (3, 3));
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(pt(&e, vanguard), (2, 1), "Holy Strength is white");
    assert!(on_battlefield(&e, P0, index::HOLY_STRENGTH).is_none());
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    kit::cast_at(&mut e, P0, index::PYROCLASM, &[], &[]);
    assert_eq!(kit::damage_on(&e, ogre), 0, "red damage to a red creature");
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
}
