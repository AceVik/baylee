//! Everlasting Torment: no life gained, no damage prevented, and every damage
//! to a creature as -1/-1 counters.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("de41081e-713c-4005-90f7-65d9426208f1")
}

/// All damage withers, combat damage too, and only what creatures take: a
/// player still loses life (CR 702.80a).
#[test]
fn damage_to_creatures_comes_as_counters() {
    let theirs = [index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &theirs, &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::attack(&mut e, &[bears]);
    kit::block(&mut e, &[(giant, bears)]);
    kit::through_combat(&mut e);
    assert_eq!(counters_on(&e, giant, CounterKind::M1M1), 2);
    assert_eq!((pt(&e, giant), kit::damage_on(&e, giant)), ((1, 1), 0));
    assert_eq!(kit::zone_of(&e, bears), Zone::Graveyard);
}

#[test]
fn a_player_takes_ordinary_damage() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[index::SHOCK], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[], &[P1]);
    assert_eq!(kit::life(&e, P1), 18);
}

/// "Damage can't be prevented": Holy Day stops nothing.
#[test]
fn holy_day_prevents_nothing() {
    let own = [card(), index::GRIZZLY_BEARS];
    let mut e = kit::game_now(SEED, &own, &[index::HILL_GIANT], &[index::HOLY_DAY], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, index::HOLY_DAY, &[], &[]);
    kit::attack(&mut e, &[bears]);
    kit::block(&mut e, &[]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 18);
}

/// "Players can't gain life."
#[test]
fn nobody_gains_life() {
    let own = [card(), index::ZURAN_ORB, index::FOREST];
    let mut e = kit::game_now(SEED, &own, &[], &[], &[]);
    let forest = kit::obj(&e, P0, index::FOREST);
    activate(&mut e, P0, index::ZURAN_ORB, 0);
    kit::resolve_with(&mut e, &[forest]);
    assert_eq!(kit::zone_of(&e, forest), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), 20);
}
