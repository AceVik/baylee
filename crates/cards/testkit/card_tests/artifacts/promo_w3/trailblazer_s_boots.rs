#[allow(clippy::wildcard_imports)]
use super::*;

fn trailblazer_s_boots() -> CardIndex {
    card_index("634d5009-cbf3-44cb-8c15-7057f501a210")
}

fn city_of_brass() -> CardIndex {
    card_index("f25351e3-539b-4bbc-b92d-6480acf4d722")
}

#[test]
fn trailblazers_boots_nonbasic_landwalk_evades_only_with_nonbasic_land() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[trailblazer_s_boots(), llanowar_elves(), forest(), forest()],
        )
        .battlefield(1, &[forest(), gray_ogre()])
        .hand(1, &[city_of_brass()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, trailblazer_s_boots(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    // P1 controls only basic Forest -> Gray Ogre CAN block equipped Elves.
    let blocks = attack_and_collect_blocks(&mut engine, elves, p1);
    assert!(legends_kit::may_block(&blocks, ogre, elves));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 19);

    // P1 plays nonbasic City of Brass -> on P0's next turn Elves is unblockable.
    reach_their_main_phase(&mut engine, p1);
    let _ = play_land(&mut engine, p1, city_of_brass());
    assert!(walk_to_own_main(&mut engine, p0));

    let blocks_with_nonbasic = attack_and_collect_blocks(&mut engine, elves, p1);
    assert!(!legends_kit::may_block(&blocks_with_nonbasic, ogre, elves));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 18);
}
