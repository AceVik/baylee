#[allow(clippy::wildcard_imports)]
use super::*;

fn minion_reflector() -> CardIndex {
    card_index("0124977f-06e6-430a-a874-f7d05883a97c")
}

#[test]
fn minion_reflector_copies_own_nontoken_creature_with_haste_until_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                minion_reflector(),
                mountain(),
                mountain(),
                mountain(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Tap all 4 mana ({R}{R}{G}{G}), spend {1}{R} on Gray Ogre, leaving {2} for Minion Reflector.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, gray_ogre());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let tokens = tokens_of(&engine, p0);
    assert_eq!(tokens.len(), 1);
    let copy_token = tokens[0];
    assert_eq!(pt(&engine, copy_token), (2, 2));
    assert!(keywords(&engine, copy_token).contains(KeywordSet::HASTE));

    // Haste token attacks immediately for 2 damage.
    let _ = attack_and_collect_blocks(&mut engine, copy_token, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 18);

    // At beginning of the end step, the token copy is sacrificed; original Gray Ogre remains.
    reach_their_main_phase(&mut engine, p1);
    assert!(tokens_of(&engine, p0).is_empty());
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());
}
