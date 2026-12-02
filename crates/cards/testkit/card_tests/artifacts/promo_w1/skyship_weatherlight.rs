#[allow(clippy::wildcard_imports)]
use super::*;

fn skyship_weatherlight() -> CardIndex {
    card_index("57889a8e-0039-45c2-a608-ab315d51aa3a")
}

#[test]
fn skyship_weatherlight_exiles_creatures_and_artifacts_and_returns_at_random() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[skyship_weatherlight(), gray_ogre(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = hand_to_library_top(&mut engine, p0, gray_ogre());
    let thopter = hand_to_library_top(&mut engine, p0, ornithopter());
    let lib_before = library_size(&engine, p0);

    cast_from_hand(&mut engine, p0, skyship_weatherlight());
    let choice = pass_to_card_choice(&mut engine);
    let Pending::ChooseCards {
        player,
        min,
        max,
        options,
        ..
    } = choice
    else {
        unreachable!();
    };
    assert_eq!(player, p0);
    assert_eq!(min, 0, "any number includes zero");
    assert_eq!(max, 2);
    assert_eq!(options.len(), 2);
    assert!(options.contains(&ogre));
    assert!(options.contains(&thopter));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ogre, thopter],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)).len(), 2);
    assert_eq!(library_size(&engine, p0), lib_before - 2);

    // Activate {4}, {T} (ability 1) on subsequent turns to recover both exiled cards.
    next_own_main(&mut engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, skyship_weatherlight(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)).len(), 1);

    next_own_main(&mut engine, p0);
    let hand_before_2 = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, skyship_weatherlight(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before_2 + 1
    );
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .is_empty()
    );
}
