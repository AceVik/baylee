//! Zilortha, Strength Incarnate: what damage kills your creatures is their
//! power, not their toughness.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2dba8d8d-891e-482e-8014-879f701d0619")
}

/// A 7/3 lives through three damage; a 2/4 of yours dies of two, one of an
/// opponent's does not.
#[test]
fn power_decides_what_is_lethal_for_your_creatures() {
    let own = [card(), index::GIANT_SPIDER];
    let hand = [index::LIGHTNING_BOLT, index::SHOCK, index::SHOCK];
    let mut e = kit::game_now(SEED, &own, &[index::GIANT_SPIDER], &hand, &[]);
    let zilortha = kit::obj(&e, P0, card());
    let mine = kit::obj(&e, P0, index::GIANT_SPIDER);
    let theirs = kit::obj(&e, P1, index::GIANT_SPIDER);
    kit::float(&mut e, P0, &[(ManaColor::Red, 3)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[zilortha], &[]);
    assert_eq!(kit::zone_of(&e, zilortha), Zone::Battlefield);
    assert_eq!(kit::damage_on(&e, zilortha), 3);
    kit::cast_at(&mut e, P0, index::SHOCK, &[mine], &[]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[theirs], &[]);
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Battlefield);
}

/// A creature with no power left needs a point of damage to die (CR 120.6):
/// Ornithopter is a 0/2 and stands until something touches it.
#[test]
fn no_power_and_no_damage_is_not_lethal() {
    let own = [card(), index::ORNITHOPTER];
    let mut e = kit::game_now(SEED, &own, &[], &[index::GUT_SHOT], &[]);
    let thopter = kit::obj(&e, P0, index::ORNITHOPTER);
    assert_eq!(kit::zone_of(&e, thopter), Zone::Battlefield);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::GUT_SHOT);
    kit::drive(&mut e, &[thopter], false, 0);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, thopter), Zone::Graveyard);
}

/// Without Zilortha the damage already marked is measured by toughness again.
#[test]
fn the_damage_counts_again_once_zilortha_is_gone() {
    let own = [card(), index::CRAW_WURM];
    let hand = [index::LIGHTNING_BOLT, index::SHOCK, index::UNSUMMON];
    let mut e = kit::game_now(SEED, &own, &[], &hand, &[]);
    let zilortha = kit::obj(&e, P0, card());
    let wurm = kit::obj(&e, P0, index::CRAW_WURM);
    kit::float(&mut e, P0, &[(ManaColor::Red, 2), (ManaColor::Blue, 1)]);
    kit::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[wurm], &[]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[wurm], &[]);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Battlefield, "5 of 6 power");
    kit::cast_at(&mut e, P0, index::UNSUMMON, &[zilortha], &[]);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Graveyard, "5 of 4 toughness");
}
