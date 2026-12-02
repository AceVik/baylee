//! `cards/sets/2026-q4/src/trc/shore_leave_planet.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn shore_leave_planet() -> CardIndex {
    card_index("b5f50ad0-a9b3-4bfc-aaf4-55199e489265")
}

#[test]
fn shore_leave_planet_enters_tapped_makes_blue_and_copies_as_nonlegendary_robot_artifact() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(6_260, forest())
        .battlefield(0, &[katara_the_fearless()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[shore_leave_planet()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let katara = on_battlefield(&engine, p0, katara_the_fearless()).expect("Katara deployed");
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opponent angel deployed");
    assert!(
        engine
            .state()
            .object(katara)
            .unwrap()
            .characteristics()
            .supertypes
            .contains(SupertypeSet::LEGENDARY)
    );

    let land = play_land(&mut engine, p0, shore_leave_planet());
    assert!(entered_tapped(&engine, land));
    assert!(
        engine
            .state()
            .object(land)
            .unwrap()
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::land::PLANET)
    );

    cross_into_the_next_own_main(&mut engine, p0);
    assert!(!is_tapped(&engine, land));
    activate(&mut engine, p0, shore_leave_planet(), 0);
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Blue),
        1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    float_mana(&mut engine, p0, ManaColor::Blue, 1);
    float_mana(&mut engine, p0, ManaColor::Colorless, 4);
    activate(&mut engine, p0, shore_leave_planet(), 1);

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&katara));
    assert!(!options.contains(&angel));

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![katara],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Legend rule must not trigger because the copy loses Legendary.
    assert!(on_battlefield(&engine, p0, katara_the_fearless()).is_some());
    assert!(engine.state().object(land).is_some());
    let copied = engine.state().object(land).unwrap().characteristics();
    assert!(copied.types.contains(TypeSet::ARTIFACT));
    assert!(copied.types.contains(TypeSet::CREATURE));
    assert!(!copied.supertypes.contains(SupertypeSet::LEGENDARY));
    assert!(
        copied
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ROBOT)
    );
    assert_eq!(pt(&engine, land), (3, 3));

    // Reverts at cleanup.
    reach_their_main_phase(&mut engine, p1);
    let reverted = engine.state().object(land).unwrap().characteristics();
    assert!(reverted.types.contains(TypeSet::LAND));
    assert!(!reverted.types.contains(TypeSet::CREATURE));
    assert!(!reverted.types.contains(TypeSet::ARTIFACT));
    assert!(
        reverted
            .subtypes
            .contains(baylee_core::generated::subtypes::land::PLANET)
    );
    assert!(
        !reverted
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::ROBOT)
    );
}
