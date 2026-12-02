#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_slith() -> CardIndex {
    card_index("4fa113da-44aa-4c84-8f63-b1cad63da926")
}

#[test]
fn arcbound_slith_grows_on_combat_damage_to_player_and_modulars_accumulated() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), ornithopter()])
        .hand(0, &[arcbound_slith()])
        .battlefield(1, &[canopy_spider()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let spider = on_battlefield(&engine, p1, canopy_spider()).unwrap();
    cast_from_hand(&mut engine, p0, arcbound_slith());
    pass_until(&mut engine, stack_is_empty);
    let slith = on_battlefield(&engine, p0, arcbound_slith()).unwrap();
    assert_eq!(counters_on(&engine, slith, CounterKind::P1P1), 1);

    // Next turn: unblocked attack deals 1 -> Slith grows to 2 counters.
    assert!(walk_to_own_main(&mut engine, p0));
    let _ = attack_and_collect_blocks(&mut engine, slith, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 19);
    assert_eq!(counters_on(&engine, slith, CounterKind::P1P1), 2);

    // Following turn: blocked by Canopy Spider (1/3) -> no combat damage to player, no counter added.
    assert!(walk_to_own_main(&mut engine, p0));
    let _ = attack_and_collect_blocks(&mut engine, slith, p1);
    legends_kit::block(&mut engine, &[(spider, slith)]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(counters_on(&engine, slith, CounterKind::P1P1), 2);

    kill(&mut engine, slith);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, thopter, CounterKind::P1P1), 2);
}
