#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_stinger() -> CardIndex {
    card_index("7e6e2c37-3a06-456a-ae0f-37b7dc1a3e2b")
}

#[test]
fn arcbound_stinger_flies_over_ground_and_modulars_one_counter() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), ornithopter()])
        .hand(0, &[arcbound_stinger()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    cast_from_hand(&mut engine, p0, arcbound_stinger());
    pass_until(&mut engine, stack_is_empty);

    let stinger = on_battlefield(&engine, p0, arcbound_stinger()).unwrap();
    assert!(keywords(&engine, stinger).contains(KeywordSet::FLYING));
    assert_eq!(counters_on(&engine, stinger, CounterKind::P1P1), 1);

    assert!(walk_to_own_main(&mut engine, p0));
    let blocks = attack_and_collect_blocks(&mut engine, stinger, p1);
    assert!(!legends_kit::may_block(&blocks, ogre, stinger));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 19);

    kill(&mut engine, stinger);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, thopter, CounterKind::P1P1), 1);
}
