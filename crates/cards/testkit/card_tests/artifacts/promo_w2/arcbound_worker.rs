#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_worker() -> CardIndex {
    card_index("6d9af084-cd5d-4242-b0f0-24a36d0a75d4")
}

#[test]
fn arcbound_worker_enters_with_one_counter_and_modulars_it_on_death() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), ornithopter()])
        .hand(0, &[arcbound_worker()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    cast_from_hand(&mut engine, p0, arcbound_worker());
    pass_until(&mut engine, stack_is_empty);

    let worker = on_battlefield(&engine, p0, arcbound_worker()).unwrap();
    assert_eq!(counters_on(&engine, worker, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, worker), (1, 1));

    kill(&mut engine, worker);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, thopter, CounterKind::P1P1), 1);
}
