#[allow(clippy::wildcard_imports)]
use super::*;

fn panic_spellbomb() -> CardIndex {
    card_index("4429a30e-17f1-4bcc-92f0-55ab1315adff")
}

#[test]
fn panic_spellbomb_prevents_blocking_this_turn_and_optionally_draws_for_r() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[panic_spellbomb(), gray_ogre(), mountain()])
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let p1_giant = on_battlefield(&engine, p1, hill_giant()).unwrap();
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, panic_spellbomb(), 0);
    let _ = aim_at(&mut engine, p0, p1_giant);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    assert!(keywords(&engine, p1_giant).contains(KeywordSet::CANT_BLOCK));

    let blocks = attack_and_collect_blocks(&mut engine, p0_ogre, p1);
    assert!(!legends_kit::may_block(&blocks, p1_giant, p0_ogre));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 18);
}
