//! Crook of Condemnation behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn crook_of_condemnation() -> CardIndex {
    card_index("afc8df6d-7291-400e-b768-0c0c3e3fdc32")
}

#[test]
fn crook_of_condemnation_exiles_single_graveyard_card_and_all_graveyards() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[crook_of_condemnation(), plains()])
        .hand(0, &[sol_ring()])
        .hand(1, &[ornithopter(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_gy = hand_to_graveyard(&mut engine, p0, sol_ring());
    let opp_thopter = hand_to_graveyard(&mut engine, p1, ornithopter());
    let opp_land = hand_to_graveyard(&mut engine, p1, mountain());

    // Ability 0: {1}, {T}: Exile target card from a graveyard.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, crook_of_condemnation(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_thopter],
                players: Vec::new(),
            },
        )
        .expect("target opponent graveyard card");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(opp_thopter).unwrap().zone,
        Zone::Exile
    );
    assert!(in_graveyard(&engine, p1, mountain()).is_some());
    assert!(in_graveyard(&engine, p0, sol_ring()).is_some());

    // Next own turn: {1}, Exile this artifact: Exile all graveyards.
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, crook_of_condemnation(), 1);
    assert!(on_battlefield(&engine, p0, crook_of_condemnation()).is_none());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(p0_gy).unwrap().zone, Zone::Exile);
    assert_eq!(engine.state().object(opp_land).unwrap().zone, Zone::Exile);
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
}
