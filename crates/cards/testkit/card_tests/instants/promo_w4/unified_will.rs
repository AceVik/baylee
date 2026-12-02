//! `cards/instants/mv_2/unified_will.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "f90cc072-750c-4a87-bf6c-37192d15e691"
fn unified_will() -> CardIndex {
    card_index("f90cc072-750c-4a87-bf6c-37192d15e691")
}

/// Unified Will (`{1}{U}`): does NOT counter target spell when you control an
/// equal number of creatures as that spell's controller.
#[test]
fn unified_will_does_not_counter_with_equal_creature_counts() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[index::GRIZZLY_BEARS],
        &[unified_will()],
        &[index::SHOCK],
    );
    reach_their_main_phase(&mut engine, P1);

    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P0, unified_will(), &[shock_id], &[]);

    assert_eq!(
        lk::life(&engine, P0),
        18,
        "1 creature vs 1 creature is not strictly more, so Shock resolved"
    );
}

/// Unified Will (`{1}{U}`): counters target spell when you control strictly
/// more creatures than that spell's controller.
#[test]
fn unified_will_counters_when_you_control_more_creatures() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[index::GRIZZLY_BEARS],
        &[unified_will()],
        &[index::SHOCK],
    );
    reach_their_main_phase(&mut engine, P1);

    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    lk::cast_at(&mut engine, P0, unified_will(), &[shock_id], &[]);

    assert_eq!(lk::zone_of(&engine, shock_id), Zone::Graveyard);
    assert_eq!(
        lk::life(&engine, P0),
        20,
        "2 creatures vs 1 creature countered Shock"
    );
}
