#[allow(clippy::wildcard_imports)]
use super::*;

fn pennon_blade() -> CardIndex {
    card_index("b97e6acd-a676-429e-b875-b734759ebea7")
}

#[test]
fn pennon_blade_scales_with_creatures_you_control_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                pennon_blade(),
                llanowar_elves(),
                gray_ogre(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[hill_giant(), canopy_spider()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, pennon_blade(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    // P0 controls 2 creatures (ignores P1's 2 creatures) -> +2/+2.
    assert_eq!(pt(&engine, elves), (3, 3));

    kill(&mut engine, ogre);
    assert_eq!(pt(&engine, elves), (2, 2));

    let _ = attack_and_collect_blocks(&mut engine, elves, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 18);
}
