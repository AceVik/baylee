#[allow(clippy::wildcard_imports)]
use super::*;

fn spike_tiller() -> CardIndex {
    card_index("1efe7ed8-4e4a-48db-b1f2-6dfe349b98f5")
}

#[test]
fn spike_tiller_enters_with_three_counters_and_animates_land() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[spike_tiller()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, grizzly_bears()).expect("Bear out");
    let target_forest = on_battlefield(&engine, p0, forest()).expect("Forest out");
    cast_from_hand(&mut engine, p0, spike_tiller());
    pass_until(&mut engine, stack_is_empty);

    let tiller = on_battlefield(&engine, p0, spike_tiller()).expect("Spike Tiller entered");
    assert_eq!(counters_on(&engine, tiller, CounterKind::P1P1), 3);
    assert_eq!(pt(&engine, tiller), (3, 3));

    activate(&mut engine, p0, spike_tiller(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, tiller, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&engine, bear, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, bear), (3, 3));

    activate(&mut engine, p0, spike_tiller(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![target_forest],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let chars = engine
        .state()
        .object(target_forest)
        .unwrap()
        .characteristics();
    assert!(chars.types.contains(TypeSet::LAND));
    assert!(chars.types.contains(TypeSet::CREATURE));
    assert_eq!(counters_on(&engine, target_forest, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, target_forest), (3, 3));
}
