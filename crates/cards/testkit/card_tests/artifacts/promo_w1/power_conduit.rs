#[allow(clippy::wildcard_imports)]
use super::*;

fn power_conduit() -> CardIndex {
    card_index("2e358f7e-c282-4b92-8255-1436c99cda49")
}

fn baton_of_courage() -> CardIndex {
    card_index("a20bb8b3-b724-4fec-b179-ca9e6adc4718")
}

#[test]
fn power_conduit_moves_own_counters_as_charge_or_p1p1_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                power_conduit(),
                ornithopter(),
                llanowar_elves(),
                plains(),
                island(),
                mountain(),
            ],
        )
        .hand(0, &[baton_of_courage()])
        .battlefield(1, &[plains(), island(), mountain()])
        .hand(1, &[baton_of_courage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let conduit = on_battlefield(&engine, p0, power_conduit()).unwrap();
    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();

    // P0 casts Baton of Courage with W+U+R -> 3 charge counters.
    cast_from_hand(&mut engine, p0, baton_of_courage());
    pass_until(&mut engine, stack_is_empty);
    let p0_baton = on_battlefield(&engine, p0, baton_of_courage()).unwrap();
    assert_eq!(counters_on(&engine, p0_baton, CounterKind::Charge), 3);

    // P1 also casts Baton of Courage with W+U+R -> 3 charge counters under P1's control.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, baton_of_courage());
    pass_until(&mut engine, stack_is_empty);
    let p1_baton = on_battlefield(&engine, p1, baton_of_courage()).unwrap();
    assert_eq!(counters_on(&engine, p1_baton, CounterKind::Charge), 3);

    // P0 turn 3: Mode 0 puts a charge counter on target artifact; counter removal only offers own permanent.
    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, power_conduit(), 0);
    let mode0 = choose_cast_kind(&engine, CastModeKind::Mode(0));
    engine.apply(p0, PlayerAction::ChooseMode(mode0)).unwrap();
    let artifact_targets = aim_at(&mut engine, p0, thopter);
    assert!(artifact_targets.contains(&conduit));
    assert!(!artifact_targets.contains(&elves));

    let Pending::ChooseCards {
        player,
        prompt,
        options,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected CostRemoveCounter choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ChoicePrompt::CostRemoveCounter);
    assert!(options.contains(&p0_baton));
    assert!(
        !options.contains(&p1_baton),
        "Power Conduit removes a counter only from a permanent you control"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_baton],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, p0_baton, CounterKind::Charge), 2);
    assert_eq!(counters_on(&engine, thopter, CounterKind::Charge), 1);

    // P0 turn 5: Mode 1 removes Charge from Ornithopter and puts +1/+1 on Llanowar Elves.
    next_own_main(&mut engine, p0);
    activate(&mut engine, p0, power_conduit(), 0);
    let mode1 = choose_cast_kind(&engine, CastModeKind::Mode(1));
    engine.apply(p0, PlayerAction::ChooseMode(mode1)).unwrap();
    let creature_targets = aim_at(&mut engine, p0, elves);
    assert!(!creature_targets.contains(&conduit));
    let _ = pass_to_card_choice(&mut engine);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![thopter],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, thopter, CounterKind::Charge), 0);
    assert_eq!(counters_on(&engine, elves, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, elves), (2, 2));
}

#[test]
fn power_conduit_cannot_activate_when_only_opponent_has_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[power_conduit(), ornithopter()])
        .battlefield(1, &[plains(), island(), mountain()])
        .hand(1, &[baton_of_courage()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, baton_of_courage());
    pass_until(&mut engine, stack_is_empty);

    assert!(walk_to_own_main(&mut engine, p0));
    let conduit = on_battlefield(&engine, p0, power_conduit()).unwrap();
    assert!(!ability_offered(&engine, conduit, 0));
}
