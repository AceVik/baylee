#[allow(clippy::wildcard_imports)]
use super::*;

fn copper_carapace() -> CardIndex {
    card_index("8ffbff60-a59d-4f71-864e-3c16cb61e43b")
}

#[test]
fn copper_carapace_pumps_two_two_and_prevents_blocking() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                copper_carapace(),
                gray_ogre(),
                llanowar_elves(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let giant = on_battlefield(&engine, p1, hill_giant()).unwrap();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, copper_carapace(), 0);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, ogre), (4, 4));
    assert!(keywords(&engine, ogre).contains(KeywordSet::CANT_BLOCK));

    // Opponent attacks with Hill Giant: equipped Ogre cannot block, Elves can block.
    reach_their_main_phase(&mut engine, p1);
    let blocks = attack_and_collect_blocks(&mut engine, giant, p0);
    assert!(!legends_kit::may_block(&blocks, ogre, giant));
    assert!(legends_kit::may_block(&blocks, elves, giant));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p0), 17);
}
