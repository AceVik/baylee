#[allow(clippy::wildcard_imports)]
use super::*;

fn spincrusher() -> CardIndex {
    card_index("1932a19a-0c2b-4d16-a2ba-34ed136d8e70")
}

#[test]
fn spincrusher_gains_counter_when_blocking_and_spends_it_to_be_unblockable() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[spincrusher()])
        .battlefield(1, &[llanowar_elves(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let crusher = on_battlefield(&engine, p0, spincrusher()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();

    // P1 attacks with 1/1 Llanowar Elves; 0/2 Spincrusher blocks -> gains +1/+1 counter -> 1/3 kills 1/1.
    let _ = attack_and_collect_blocks(&mut engine, elves, p0);
    legends_kit::block(&mut engine, &[(crusher, elves)]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(counters_on(&engine, crusher, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, crusher), (1, 3));
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());

    // P0 turn 3: remove +1/+1 counter -> becomes 0/2 unblockable until end of turn.
    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, spincrusher(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, crusher, CounterKind::P1P1), 0);
    assert_eq!(pt(&engine, crusher), (0, 2));
    assert!(!ability_offered(&engine, crusher, 1));

    let blocks = attack_and_collect_blocks(&mut engine, crusher, p1);
    assert!(
        !legends_kit::may_block(&blocks, ogre, crusher),
        "Spincrusher can't be blocked this turn"
    );
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);

    // Unblockable wears off at end of turn.
    assert!(walk_to_own_main(&mut engine, p0));
    let blocks_next = attack_and_collect_blocks(&mut engine, crusher, p1);
    assert!(legends_kit::may_block(&blocks_next, ogre, crusher));
}
