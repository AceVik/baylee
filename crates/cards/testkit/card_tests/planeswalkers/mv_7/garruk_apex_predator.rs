//! `garruk_apex_predator.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever a creature attacks you": the emblem's owner, so Garruk's own
/// creatures grow as they attack and nobody else's do.
#[test]
fn whoever_has_the_emblem_is_attacked_by_bigger_creatures() {
    let garruk = card_index("ef9a8bdc-3361-440d-89f6-0bf5ff7a09e8");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[garruk, bears], &[bears], &[], &[]);
    let walker = lk::obj(&e, P0, garruk);
    lk::set_counters(&mut e, walker, CounterKind::Loyalty, 9);
    lk::use_ability(&mut e, P0, garruk, 3, &[], &[P1]);
    let mine = lk::obj(&e, P0, bears);
    lk::attack(&mut e, &[mine]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, mine), (7, 7));
    assert!(keywords(&e, mine).contains(KeywordSet::TRAMPLE));
    lk::through_combat(&mut e);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 13));
    lk::next_main(&mut e, P1);
    let theirs = lk::obj(&e, P1, bears);
    lk::attack(&mut e, &[theirs]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, theirs), (2, 2));
}
/// "You gain life equal to its toughness": as it last was (CR 608.2h).
#[test]
fn the_destroyed_creature_gives_its_toughness() {
    let garruk = card_index("ef9a8bdc-3361-440d-89f6-0bf5ff7a09e8");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[garruk], &[bears], &[], &[]);
    let theirs = lk::obj(&e, P1, bears);
    lk::use_ability(&mut e, P0, garruk, 2, &[theirs], &[]);
    assert_eq!(lk::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(lk::life(&e, P0), 22);
}
