#[allow(clippy::wildcard_imports)]
use super::*;

fn junkyo_bell() -> CardIndex {
    card_index("2935b603-d459-4f50-b244-0746febaaacd")
}

#[test]
fn junkyo_bell_declining_spares_creature_and_accepting_pumps_and_sacrifices() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[junkyo_bell(), llanowar_elves(), ornithopter()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let opp_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();

    // P0 turn 3 upkeep: target menu includes only own creatures; decline -> 1/1 and survives end step.
    let targets = pass_until_targets(&mut engine, p0);
    assert!(!targets.contains(&opp_ogre));
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0)
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (1, 1));
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());

    // P0 turn 5 upkeep: accept -> gets +2/+2 (for 2 creatures controlled), then sacrificed at end step.
    let _ = pass_until_targets(&mut engine, p0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0)
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (3, 3));

    let _ = attack_and_collect_blocks(&mut engine, elves, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 17);

    // At beginning of next end step, that creature is sacrificed while Junkyo Bell stays.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(in_graveyard(&engine, p0, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p0, junkyo_bell()).is_some());
}
