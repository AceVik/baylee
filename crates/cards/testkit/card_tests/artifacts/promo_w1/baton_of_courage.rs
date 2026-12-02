#[allow(clippy::wildcard_imports)]
use super::*;

fn baton_of_courage() -> CardIndex {
    card_index("a20bb8b3-b724-4fec-b179-ca9e6adc4718")
}

#[test]
fn baton_of_courage_flash_sunburst_three_colors_and_temporary_pump() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island(), mountain(), llanowar_elves()])
        .hand(0, &[baton_of_courage()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Reach opponent's main phase and verify Flash lets P0 cast Baton when P1 passes.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let baton_hand = in_hand(&engine, p0, baton_of_courage()).unwrap();
    assert!(
        priority_offer(&engine).castable.contains(&baton_hand),
        "Flash lets Baton of Courage be cast on opponent's turn"
    );

    cast_from_hand(&mut engine, p0, baton_of_courage());
    pass_until(&mut engine, stack_is_empty);

    let baton = on_battlefield(&engine, p0, baton_of_courage()).unwrap();
    assert_eq!(
        counters_on(&engine, baton, CounterKind::Charge),
        3,
        "cast with W+U+R -> enters with 3 charge counters"
    );

    // Pump Llanowar Elves to 2/2 until end of turn, then verify it wears off next turn.
    assert!(walk_to_own_main(&mut engine, p0));
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    activate(&mut engine, p0, baton_of_courage(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (2, 2));
    assert_eq!(counters_on(&engine, baton, CounterKind::Charge), 2);

    assert!(walk_to_own_main(&mut engine, p1));
    assert_eq!(pt(&engine, elves), (1, 1), "+1/+1 ends at end of turn");

    // Drain remaining two charge counters, then confirm the ability can no longer activate.
    assert!(walk_to_own_main(&mut engine, p0));
    for _ in 0..2 {
        activate(&mut engine, p0, baton_of_courage(), 0);
        let _ = aim_at(&mut engine, p0, elves);
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(counters_on(&engine, baton, CounterKind::Charge), 0);
    assert!(
        !ability_offered(&engine, baton, 0),
        "cannot activate without a charge counter to remove"
    );
}
