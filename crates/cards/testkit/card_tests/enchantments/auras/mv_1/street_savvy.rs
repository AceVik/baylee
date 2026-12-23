//! Street Savvy: +0/+2, and landwalk does not get past the enchanted
//! creature.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("5d13386e-faac-4440-96c3-11c60872ceec")
}

/// Bog Wraith walks past player 1's creatures over their Swamp, but not past
/// the enchanted one.
#[test]
fn the_enchanted_creature_blocks_a_landwalker() {
    let theirs = [index::SWAMP, index::GRIZZLY_BEARS, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &[index::BOG_WRAITH], &theirs, &[card()], &[]);
    let wraith = kit::obj(&e, P0, index::BOG_WRAITH);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    assert_eq!(pt(&e, bears), (2, 4));
    let offer = kit::attack(&mut e, &[wraith]);
    assert!(kit::may_block(&offer, bears, wraith));
    assert!(!kit::may_block(&offer, giant, wraith));
    kit::block(&mut e, &[(bears, wraith)]);
    kit::through_combat(&mut e);
    assert_eq!(kit::damage_on(&e, bears), 3);
}

/// It changes nothing about flying: the bears still can't reach a flier.
#[test]
fn flying_stays_out_of_reach() {
    let theirs = [index::GRIZZLY_BEARS, index::GIANT_SPIDER];
    let own = [index::AIR_ELEMENTAL];
    let mut e = kit::game_now(SEED, &own, &theirs, &[card()], &[]);
    let flier = kit::obj(&e, P0, index::AIR_ELEMENTAL);
    let bears = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, card(), &[bears], &[]);
    let offer = kit::attack(&mut e, &[flier]);
    assert!(!kit::may_block(&offer, bears, flier));
}
