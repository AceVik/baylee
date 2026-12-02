#[allow(clippy::wildcard_imports)]
use super::*;

fn flight_spellbomb() -> CardIndex {
    card_index("9f679093-86a0-4211-8491-de1f6d81c483")
}

#[test]
fn flight_spellbomb_grants_flying_and_optionally_draws_for_u_on_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                flight_spellbomb(),
                flight_spellbomb(),
                gray_ogre(),
                island(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bombs = all_on_battlefield(&engine, p0, flight_spellbomb());
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let giant = on_battlefield(&engine, p1, hill_giant()).unwrap();
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    // Activate first Spellbomb: sacrifice puts trigger on stack; pay {U} on death trigger to draw 1.
    tap_all_mana(&mut engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: bombs[0],
                ability_index: 0,
            },
        )
        .unwrap();
    let _ = aim_at(&mut engine, p0, ogre);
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
    assert!(keywords(&engine, ogre).contains(KeywordSet::FLYING));

    // Activate second Spellbomb and decline the {U} draw trigger.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: bombs[1],
                ability_index: 0,
            },
        )
        .unwrap();
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );

    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    assert!(!legends_kit::may_block(&blocks, giant, ogre));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 18);
}
