#[allow(clippy::wildcard_imports)]
use super::*;

fn relic_of_progenitus() -> CardIndex {
    card_index("6a9c3401-570c-41cb-a605-75dfa57d6ab7")
}

#[test]
fn relic_of_progenitus_exiles_single_card_then_exiles_all_graveyards_and_draws() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[relic_of_progenitus(), forest()])
        .hand(0, &[plains()])
        .hand(1, &[island(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = hand_to_graveyard(&mut engine, p0, plains());
    let p1_island = hand_to_graveyard(&mut engine, p1, island());
    let p1_mtn = hand_to_graveyard(&mut engine, p1, mountain());

    // Ability 0: {T}, target P1 -> P1 exiles Island from their graveyard.
    activate(&mut engine, p0, relic_of_progenitus(), 0);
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
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_island],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_island)
    );
    assert_eq!(in_graveyard(&engine, p1, mountain()), Some(p1_mtn));

    // Next turn ability 1: {1}, Exile Relic -> exiles all graveyards and draws a card.
    assert!(walk_to_own_main(&mut engine, p0));
    let relic = on_battlefield(&engine, p0, relic_of_progenitus()).unwrap();
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, relic_of_progenitus(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&relic)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&p0_plains)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&p1_mtn)
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .is_empty()
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p1))
            .is_empty()
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
}
