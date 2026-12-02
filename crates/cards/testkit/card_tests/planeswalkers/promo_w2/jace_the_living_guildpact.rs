//! `cards/sets/2014/src/ps14/jace_the_living_guildpact.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn jace_the_living_guildpact() -> CardIndex {
    card_index("55259de3-561d-4a9e-bb28-63c6a7ac5c68")
}

#[test]
fn jace_the_living_guildpact_filters_top_two_bounces_nonland_and_resets_hands() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_160, forest())
        .battlefield(0, &[jace_the_living_guildpact()])
        .battlefield(1, &[sol_ring(), forest()])
        .hand(0, &[sol_ring(), plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let jace = on_battlefield(&engine, p0, jace_the_living_guildpact()).expect("Jace deployed");
    let opp_ring = on_battlefield(&engine, p1, sol_ring()).expect("opp Sol Ring deployed");
    let opp_forest = on_battlefield(&engine, p1, forest()).expect("opp Forest deployed");

    // +1 looks at top 2 and puts one into graveyard, keeping the other on top.
    let top_ring = hand_to_library_top(&mut engine, p0, sol_ring());
    let top_plains = hand_to_library_top(&mut engine, p0, plains());
    activate(&mut engine, p0, jace_the_living_guildpact(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseCards, got {:?}", engine.pending());
    };
    assert!(options.contains(&top_ring) && options.contains(&top_plains));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![top_ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, sol_ring()).is_some());
    assert_eq!(counters_on(&engine, jace, CounterKind::Loyalty), 6);

    // Next draw draws the kept Plains; -3 bounces another nonland permanent (not Forest/Jace).
    cross_into_the_next_own_main(&mut engine, p0);
    assert!(in_hand(&engine, p0, plains()).is_some());

    activate(&mut engine, p0, jace_the_living_guildpact(), 1);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&opp_ring));
    assert!(!options.contains(&opp_forest));
    assert!(!options.contains(&jace));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_ring],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p1, sol_ring()).is_some());

    // -8 shuffles all hands and graveyards into libraries, then controller draws 7 cards.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, jace, 5);
    activate(&mut engine, p0, jace_the_living_guildpact(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(p0))
            .is_empty()
    );
    assert!(engine.state().zones.list(ZoneLocation::Hand(p1)).is_empty());
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 7);
}
