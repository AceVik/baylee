#[allow(clippy::wildcard_imports)]
use super::*;

fn arcbound_fiend() -> CardIndex {
    card_index("72e6cc74-0574-4421-a6b8-97d180484950")
}

fn arcbound_bruiser() -> CardIndex {
    card_index("51577a8b-28d6-4f9e-8d3f-6a1380270fab")
}

#[test]
fn arcbound_fiend_has_fear_moves_upkeep_counters_and_transfers_on_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), forest(), forest()],
        )
        .hand(0, &[arcbound_fiend(), arcbound_bruiser()])
        .battlefield(1, &[gray_ogre(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Arcbound Bruiser (3 +1/+1 counters) on turn 1, then Arcbound Fiend (3 +1/+1) on turn 3.
    cast_from_hand(&mut engine, p0, arcbound_bruiser());
    pass_until(&mut engine, stack_is_empty);
    let bruiser = on_battlefield(&engine, p0, arcbound_bruiser()).unwrap();

    advance_to_next_own_main(&mut engine, p0);
    cast_from_hand(&mut engine, p0, arcbound_fiend());
    pass_until(&mut engine, stack_is_empty);
    let fiend = on_battlefield(&engine, p0, arcbound_fiend()).unwrap();
    assert_eq!(counters_on(&engine, fiend, CounterKind::P1P1), 3);
    assert!(keywords(&engine, fiend).contains(KeywordSet::FEAR));

    // P0 turn 5 upkeep: target Bruiser, decline first (skip), or accept moving 1 +1/+1 counter.
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, bruiser);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, bruiser, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&engine, fiend, CounterKind::P1P1), 4);

    // Fear: Gray Ogre cannot block; Ornithopter (artifact creature) can block.
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let thopter = on_battlefield(&engine, p1, ornithopter()).unwrap();
    let blocks = attack_and_collect_blocks(&mut engine, fiend, p1);
    assert!(!legends_kit::may_block(&blocks, ogre, fiend));
    assert!(legends_kit::may_block(&blocks, thopter, fiend));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 16);

    // Killing Fiend transfers all 4 counters to Bruiser via Modular.
    kill(&mut engine, fiend);
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, bruiser);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, bruiser, CounterKind::P1P1), 6);
}
