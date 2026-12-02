#[allow(clippy::wildcard_imports)]
use super::*;

fn nihil_spellbomb() -> CardIndex {
    card_index("b713e49f-1b13-42d1-91f2-cc7a579e7614")
}

#[test]
fn nihil_spellbomb_exiles_target_graveyard_and_optionally_draws_for_b() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[nihil_spellbomb(), swamp()])
        .hand(0, &[forest()])
        .hand(1, &[plains(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_forest = hand_to_graveyard(&mut engine, p0, forest());
    let p1_plains = hand_to_graveyard(&mut engine, p1, plains());
    let p1_ogre = hand_to_graveyard(&mut engine, p1, gray_ogre());
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, nihil_spellbomb(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p1))
            .is_empty()
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_plains)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_ogre)
    );
    assert_eq!(in_graveyard(&engine, p0, forest()), Some(p0_forest));
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
}
