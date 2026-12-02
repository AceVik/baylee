//! `cards/2004/src/dst/stand_together.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

// oracle_id = "54bfd255-cce6-4c67-8a18-2bc01400f4b6"
fn stand_together() -> CardIndex {
    card_index("54bfd255-cce6-4c67-8a18-2bc01400f4b6")
}

/// Stand Together ({3}{G}{G}): puts two +1/+1 counters on target creature and
/// two +1/+1 counters on another distinct target creature; counters persist.
#[test]
fn stand_together_puts_two_counters_on_two_distinct_creatures() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::SAVANNAH_LIONS],
        &[],
        &[stand_together()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let lions = lk::obj(&engine, P0, index::SAVANNAH_LIONS);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut engine, P0, stand_together());
    lk::aim(&mut engine, &[bears], &[]);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected second target prompt, got {:?}", engine.pending());
    };
    assert!(
        !options.contains(&bears),
        "must choose another distinct creature"
    );
    assert!(options.contains(&lions));
    lk::aim(&mut engine, &[lions], &[]);
    lk::settle(&mut engine);

    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&engine, lions, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, bears), (4, 4));
    assert_eq!(pt(&engine, lions), (4, 3));

    // Counters persist across turns.
    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (4, 4));
    assert_eq!(pt(&engine, lions), (4, 3));
}

/// Negative control: cannot be cast when fewer than two creatures exist.
#[test]
fn stand_together_requires_two_creatures() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS],
        &[],
        &[stand_together()],
        &[],
    );
    let spell = in_hand(&engine, P0, stand_together()).expect("Stand Together in hand");

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Green, 2), (ManaColor::Colorless, 3)],
    );
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority");
    };
    assert!(
        !legal.castable.contains(&spell),
        "needs two distinct creature targets"
    );
}
