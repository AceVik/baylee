//! `dis/helium_squirter.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn helium_squirter() -> CardIndex {
    card_index("a65ba9bd-1bc6-41c1-a2a4-04b97a5e9541")
}

/// Graft 3 enters with three +1/+1 counters, moves one to an entering creature,
/// and `{1}` grants flying until end of turn to a creature with a +1/+1 counter.
#[test]
fn helium_squirter_grafts_three_and_grants_flying() {
    let mut e = lk::game(
        SEED,
        &[],
        &[scathe_zombies()],
        &[helium_squirter(), grizzly_bears()],
        &[],
    );
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Colorless, 5),
            (ManaColor::Blue, 1),
            (ManaColor::Green, 2),
        ],
    );
    lk::cast_at(&mut e, lk::P0, helium_squirter(), &[], &[]);
    let squirter = lk::obj(&e, lk::P0, helium_squirter());
    assert_eq!(counters_on(&e, squirter, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, squirter), (3, 3));

    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert_eq!(counters_on(&e, squirter, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&e, bear, CounterKind::P1P1), 1);

    activate(&mut e, lk::P0, helium_squirter(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected target choice, got {:?}", e.pending());
    };
    assert!(options.contains(&bear));
    assert!(!options.contains(&zombies));
    lk::aim(&mut e, &[bear], &[]);
    lk::settle(&mut e);
    assert!(keywords(&e, bear).contains(KeywordSet::FLYING));
}
