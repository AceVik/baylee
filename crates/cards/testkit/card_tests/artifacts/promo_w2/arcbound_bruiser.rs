#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_bruiser() -> CardIndex {
    card_index("51577a8b-28d6-4f9e-8d3f-6a1380270fab")
}

#[test]
fn arcbound_bruiser_enters_with_three_counters_and_modular_transfers_them() {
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
                ornithopter(),
                llanowar_elves(),
            ],
        )
        .hand(0, &[arcbound_bruiser()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();

    cast_from_hand(&mut engine, p0, arcbound_bruiser());
    pass_until(&mut engine, stack_is_empty);

    let bruiser = on_battlefield(&engine, p0, arcbound_bruiser()).unwrap();
    assert_eq!(counters_on(&engine, bruiser, CounterKind::P1P1), 3);
    assert_eq!(pt(&engine, bruiser), (3, 3));

    kill(&mut engine, bruiser);
    let options = pass_until_targets(&mut engine, p0);
    assert!(options.contains(&thopter));
    assert!(
        !options.contains(&elves),
        "Modular targets only artifact creatures"
    );
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, thopter, CounterKind::P1P1), 3);
    assert_eq!(pt(&engine, thopter), (3, 5));
}

#[test]
fn arcbound_bruiser_modular_may_be_declined() {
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
                ornithopter(),
            ],
        )
        .hand(0, &[arcbound_bruiser()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    cast_from_hand(&mut engine, p0, arcbound_bruiser());
    pass_until(&mut engine, stack_is_empty);

    let bruiser = on_battlefield(&engine, p0, arcbound_bruiser()).unwrap();
    kill(&mut engine, bruiser);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, thopter, CounterKind::P1P1), 0);
}
