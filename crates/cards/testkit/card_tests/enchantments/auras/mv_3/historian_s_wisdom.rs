//! `cards/enchantments/auras/mv_3/historian_s_wisdom.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn wisdom() -> CardIndex {
    card_index("7c2c460d-8059-41ff-b2d7-374aa498f011")
}

fn board(theirs: CardIndex) -> Engine<RegistryLookup> {
    kit::game_now(
        SEED,
        &[index::SMUGGLER_S_COPTER, index::GRIZZLY_BEARS],
        &[theirs],
        &[wisdom()],
        &[index::GIANT_GROWTH],
    )
}

/// Casts the Aura on `host` and lets the spell resolve, its trigger waiting
/// if it has one.
fn enchant(e: &mut Engine<RegistryLookup>, host: ObjectId) {
    kit::float(e, P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(e, P0, wisdom());
    kit::aim(e, &[host], &[]);
    pass_until(e, |e| on_battlefield(e, P0, wisdom()).is_some());
}

#[test]
fn it_draws_for_the_strongest_creature_counting_its_own_two_power() {
    for (theirs, drawn) in [
        (index::HILL_GIANT, 1),
        (index::AIR_ELEMENTAL, 1), // 4 power each: a tie is the greatest too
        (index::CRAW_WURM, 0),
    ] {
        let mut e = board(theirs);
        let before = library_size(&e, P0);
        let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
        enchant(&mut e, bears);
        kit::settle(&mut e);
        assert_eq!(pt(&e, bears), (4, 3));
        assert_eq!(before - library_size(&e, P0), drawn, "{theirs:?}");
    }
}

#[test]
fn a_stronger_creature_in_response_takes_the_card_away() {
    let mut e = board(index::HILL_GIANT);
    let before = library_size(&e, P0);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    enchant(&mut e, bears);
    assert!(!stack_is_empty(&e), "it triggered");
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::cast_at(&mut e, P1, index::GIANT_GROWTH, &[giant], &[]);
    assert_eq!(library_size(&e, P0), before);
}

/// The Copter prints the greatest power on the table, but it is no creature
/// until it is crewed.
#[test]
fn an_uncrewed_vehicle_is_no_creature_with_the_greatest_power() {
    let mut e = board(index::GRIZZLY_BEARS);
    let before = library_size(&e, P0);
    let copter = kit::obj(&e, P0, index::SMUGGLER_S_COPTER);
    enchant(&mut e, copter);
    assert!(stack_is_empty(&e), "nothing triggered");
    assert_eq!(library_size(&e, P0), before);
    assert_eq!(pt(&e, copter), (3, 3), "nor does it get +2/+1");

    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    activate(&mut e, P0, index::SMUGGLER_S_COPTER, 2);
    let objects = vec![bears];
    e.apply(P0, PlayerAction::ChooseObjects { objects })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(pt(&e, copter), (5, 4), "a creature now");
    assert_eq!(library_size(&e, P0), before, "the Aura entered long ago");
}
