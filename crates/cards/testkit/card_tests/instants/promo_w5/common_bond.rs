//! `sets/2012/src/rtr/common_bond.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);

fn common_bond() -> CardIndex {
    card_index("d52e9255-62e7-479f-8def-e92b96efdb89")
}

/// Common Bond (`d52e9255-62e7-479f-8def-e92b96efdb89`) — {1}{G}{W} Instant:
/// "Put a +1/+1 counter on target creature. Put a +1/+1 counter on target creature."
#[test]
fn common_bond_can_stack_both_counters_on_one_creature_or_split_across_two() {
    let mut e = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::HILL_GIANT],
        &[],
        &[common_bond(), common_bond()],
        &[],
    );
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&e, P0, index::HILL_GIANT);

    // First cast: target Bears with both independent target slots.
    lk::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, common_bond());
    lk::aim(&mut e, &[bears], &[]);
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert_eq!(
        e.state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        2
    );
    assert_eq!(
        e.state()
            .object(giant)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        0
    );

    // Second cast: target Bears and Giant separately.
    lk::float(&mut e, P0, &[(ManaColor::Green, 2), (ManaColor::White, 1)]);
    cast_with_floating(&mut e, P0, common_bond());
    lk::aim(&mut e, &[bears], &[]);
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);

    assert_eq!(
        e.state()
            .object(bears)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        3
    );
    assert_eq!(
        e.state()
            .object(giant)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
}
