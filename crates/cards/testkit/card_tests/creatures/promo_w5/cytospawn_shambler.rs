//! `dis/cytospawn_shambler.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cytospawn_shambler() -> CardIndex {
    card_index("514c6831-63ac-4fc0-8950-526813591710")
}

/// Graft 6 enters with six +1/+1 counters, grafts onto an entering creature,
/// and `{G}` grants trample until end of turn to a creature with a +1/+1 counter.
#[test]
fn cytospawn_shambler_grafts_six_and_grants_trample() {
    let mut e = lk::game(
        SEED,
        &[],
        &[scathe_zombies()],
        &[cytospawn_shambler(), grizzly_bears()],
        &[],
    );
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 6), (ManaColor::Green, 4)],
    );
    lk::cast_at(&mut e, lk::P0, cytospawn_shambler(), &[], &[]);
    let shambler = lk::obj(&e, lk::P0, cytospawn_shambler());
    assert_eq!(counters_on(&e, shambler, CounterKind::P1P1), 6);
    assert_eq!(pt(&e, shambler), (6, 6));

    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(counters_on(&e, shambler, CounterKind::P1P1), 5);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);

    activate(&mut e, lk::P0, cytospawn_shambler(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&bear));
    assert!(!options.contains(&zombies));
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, bear).contains(KeywordSet::TRAMPLE));
}
