//! Ezuri's Predation: a Beast for each of their creatures, and every one has
//! its own fight.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d0dd425b-fdba-41b4-b9e6-f5161610bd7e")
}

/// "For each creature your opponents control, create a 4/4 green Phyrexian
/// Beast creature token. Each of those tokens fights a different one of those
/// creatures." The ogre loses its fight, the angel takes its Beast with it, and
/// your own creatures have no part in it.
#[test]
fn every_beast_has_a_creature_of_its_own_to_fight() {
    let (ogre, angel, giant) = (index::GRAY_OGRE, index::SERRA_ANGEL, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[giant], &[ogre, angel], &[card()], &[]);
    let theirs = [kit::obj(&e, P1, ogre), kit::obj(&e, P1, angel)];
    kit::float(&mut e, P0, &[(ManaColor::Green, 8)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert_eq!(theirs.map(|c| kit::zone_of(&e, c)), [Zone::Graveyard; 2]);
    let beasts = tokens_of(&e, P0);
    assert_eq!(beasts.len(), 1, "one fell to the angel");
    assert_eq!(
        (pt(&e, beasts[0]), kit::damage_on(&e, beasts[0])),
        ((4, 4), 2)
    );
    assert_eq!(kit::damage_on(&e, kit::obj(&e, P0, giant)), 0);
}

/// Nobody to hunt, so there are no hunters.
#[test]
fn no_creature_no_beast() {
    let mut e = kit::game_now(SEED, &[index::HILL_GIANT], &[], &[card()], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Green, 8)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    assert!(tokens_of(&e, P0).is_empty());
}
