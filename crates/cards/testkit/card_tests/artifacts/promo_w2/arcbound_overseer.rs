#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_overseer() -> CardIndex {
    card_index("d57eb294-9707-4f93-82ad-b22d5f68c6c9")
}

fn arcbound_worker() -> CardIndex {
    card_index("6d9af084-cd5d-4242-b0f0-24a36d0a75d4")
}

#[test]
fn arcbound_overseer_grows_only_your_modular_creatures_each_upkeep() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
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
                ornithopter(),
            ],
        )
        .hand(0, &[arcbound_overseer(), arcbound_worker()])
        .battlefield(1, &[forest()])
        .hand(1, &[arcbound_worker()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    cast_from_hand(&mut engine, p0, arcbound_worker());
    pass_until(&mut engine, stack_is_empty);
    let p0_worker = on_battlefield(&engine, p0, arcbound_worker()).unwrap();

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, arcbound_worker());
    pass_until(&mut engine, stack_is_empty);
    let p1_worker = on_battlefield(&engine, p1, arcbound_worker()).unwrap();

    assert!(walk_to_own_main(&mut engine, p0));
    cast_from_hand(&mut engine, p0, arcbound_overseer());
    pass_until(&mut engine, stack_is_empty);
    let overseer = on_battlefield(&engine, p0, arcbound_overseer()).unwrap();
    assert_eq!(counters_on(&engine, overseer, CounterKind::P1P1), 6);

    // P0's next upkeep puts a +1/+1 counter on Overseer (6 -> 7) and P0's Worker (1 -> 2),
    // but NOT on Ornithopter (no modular) or P1's Worker.
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(counters_on(&engine, overseer, CounterKind::P1P1), 7);
    assert_eq!(counters_on(&engine, p0_worker, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&engine, thopter, CounterKind::P1P1), 0);
    assert_eq!(counters_on(&engine, p1_worker, CounterKind::P1P1), 1);

    // Modular 6 (+1 from upkeep = 7) transfers all 7 counters when Overseer dies.
    kill(&mut engine, overseer);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, p0_worker);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, p0_worker, CounterKind::P1P1), 9);
}
