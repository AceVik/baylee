#[allow(clippy::wildcard_imports)]
use super::*;

fn hammer_of_ruin() -> CardIndex {
    card_index("78ba3363-0fc8-42a9-b586-69d0795ca65e")
}

#[test]
fn hammer_of_ruin_pumps_and_destroys_only_damaged_players_equipment() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[hammer_of_ruin(), llanowar_elves(), forest(), forest()])
        .battlefield(1, &[leonin_scimitar(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hammer = on_battlefield(&engine, p0, hammer_of_ruin()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let opp_eq = on_battlefield(&engine, p1, leonin_scimitar()).unwrap();
    let opp_thopter = on_battlefield(&engine, p1, ornithopter()).unwrap();

    tap_lands(&mut engine, p0);
    activate(&mut engine, p0, hammer_of_ruin(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, elves), (3, 1));

    let _ = attack_and_collect_blocks(&mut engine, elves, p1);
    legends_kit::block(&mut engine, &[]);
    let options = pass_until_targets(&mut engine, p0);
    assert!(options.contains(&opp_eq));
    assert!(!options.contains(&hammer));
    assert!(!options.contains(&opp_thopter));
    let _ = aim_at(&mut engine, p0, opp_eq);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(legends_kit::life(&engine, p1), 17);
    assert!(in_graveyard(&engine, p1, leonin_scimitar()).is_some());
}
