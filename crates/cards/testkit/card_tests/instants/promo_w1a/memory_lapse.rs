//! `cards/sets/1995/src/hml/memory_lapse.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "bbfb3e4a-b389-4391-8141-13b68c0ef2e0"
fn memory_lapse() -> CardIndex {
    card_index("bbfb3e4a-b389-4391-8141-13b68c0ef2e0")
}

/// `Memory Lapse` ({1}{U}): counters target spell and puts it on top of its
/// owner's library instead of into that player's graveyard.
#[test]
fn memory_lapse_counters_spell_onto_top_of_owners_library() {
    let mut engine = lk::game(SEED, &[], &[], &[index::GRIZZLY_BEARS], &[memory_lapse()]);

    lk::float(&mut engine, P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut engine, P0, index::GRIZZLY_BEARS);
    let spell = on_stack(&engine, index::GRIZZLY_BEARS).expect("Bears on stack");

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P1, memory_lapse(), &[spell], &[]);

    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_none());
    assert!(
        in_graveyard(&engine, P0, index::GRIZZLY_BEARS).is_none(),
        "countered spell skips the graveyard"
    );
    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(P0))
            .last()
            .copied(),
        Some(spell),
        "countered spell is placed on top of its owner's library"
    );
    assert!(in_graveyard(&engine, P1, memory_lapse()).is_some());
}

/// If the target spell cannot be countered, `Memory Lapse` does not move it to
/// the top of its owner's library.
#[test]
fn memory_lapse_does_not_tuck_uncounterable_spell() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[abrupt_decay()],
        &[memory_lapse()],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Black, 1), (ManaColor::Green, 1)],
    );
    cast_with_floating(&mut engine, P0, abrupt_decay());
    lk::aim(&mut engine, &[bears], &[]);
    let decay = on_stack(&engine, abrupt_decay()).expect("Abrupt Decay on stack");

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P1, memory_lapse(), &[decay], &[]);

    assert!(
        in_graveyard(&engine, P1, index::GRIZZLY_BEARS).is_some(),
        "uncounterable spell still resolved"
    );
    assert!(
        in_graveyard(&engine, P0, abrupt_decay()).is_some(),
        "uncountered spell went to graveyard, not top of library"
    );
}
