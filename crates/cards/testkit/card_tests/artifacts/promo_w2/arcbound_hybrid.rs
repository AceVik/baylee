#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_hybrid() -> CardIndex {
    card_index("4bd7b380-ed4b-46a1-8211-1c4b651a52c6")
}

#[test]
fn arcbound_hybrid_attacks_immediately_with_haste_and_modulars_two() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest(), ornithopter()])
        .hand(0, &[arcbound_hybrid()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    cast_from_hand(&mut engine, p0, arcbound_hybrid());
    pass_until(&mut engine, stack_is_empty);

    let hybrid = on_battlefield(&engine, p0, arcbound_hybrid()).unwrap();
    assert!(keywords(&engine, hybrid).contains(KeywordSet::HASTE));
    assert_eq!(counters_on(&engine, hybrid, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, hybrid), (2, 2));

    let _ = attack_and_collect_blocks(&mut engine, hybrid, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 18);

    kill(&mut engine, hybrid);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, thopter, CounterKind::P1P1), 2);
}
