//! `cards/sorceries/promo_w4/cryoclasm.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

// oracle_id = "77c14618-ced1-4a46-a7fd-06cb2f7f38ff"
fn cryoclasm() -> CardIndex {
    card_index("77c14618-ced1-4a46-a7fd-06cb2f7f38ff")
}

/// `Cryoclasm` (`{2}{R}`): destroys target Plains or Island (excluding other
/// lands) and deals 3 damage to that land's controller.
#[test]
fn cryoclasm_destroys_plains_or_island_and_deals_three_to_controller() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), mountain()])
        .battlefield(1, &[plains(), island(), forest()])
        .hand(0, &[cryoclasm()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = on_battlefield(&engine, p1, plains()).unwrap();
    let p1_island = on_battlefield(&engine, p1, island()).unwrap();
    let p1_forest = on_battlefield(&engine, p1, forest()).unwrap();

    cast_from_hand(&mut engine, p0, cryoclasm());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected land target choice, got {:?}", engine.pending());
    };
    assert!(options.contains(&p1_plains) && options.contains(&p1_island));
    assert!(
        !options.contains(&p1_forest),
        "non-Plains, non-Island lands cannot be targeted"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_plains],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, plains()).is_some());
    assert!(on_battlefield(&engine, p1, island()).is_some());
    assert_eq!(
        engine.state().players[1].life,
        17,
        "destroyed land's controller took 3 damage"
    );
    assert_eq!(engine.state().players[0].life, 20);
}
