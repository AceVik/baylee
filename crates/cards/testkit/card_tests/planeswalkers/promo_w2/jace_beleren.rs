//! `cards/sets/2007/src/lrw/jace_beleren.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn jace_beleren() -> CardIndex {
    card_index("cc2b6e58-2d6f-495e-95f3-9496105c4cba")
}

#[test]
fn jace_beleren_draws_each_draws_target_and_mills_twenty() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_150, forest())
        .battlefield(0, &[jace_beleren()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let jace = on_battlefield(&engine, p0, jace_beleren()).expect("Jace deployed");

    // +2: each player draws a card.
    let lib0 = library_size(&engine, p0);
    let lib1 = library_size(&engine, p1);
    activate(&mut engine, p0, jace_beleren(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, jace, CounterKind::Loyalty), 5);
    assert_eq!(library_size(&engine, p0), lib0 - 1);
    assert_eq!(library_size(&engine, p1), lib1 - 1);

    // -1: target player draws a card.
    cross_into_the_next_own_main(&mut engine, p0);
    let lib0_before = library_size(&engine, p0);
    let lib1_before = library_size(&engine, p1);
    activate(&mut engine, p0, jace_beleren(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p0), lib0_before);
    assert_eq!(library_size(&engine, p1), lib1_before - 1);

    // -10: target player mills twenty cards.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, jace, 6);
    let mill_lib_before = library_size(&engine, p1);
    let gy_before = engine.state().zones.list(ZoneLocation::Graveyard(p1)).len();
    activate(&mut engine, p0, jace_beleren(), 2);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(library_size(&engine, p1), mill_lib_before - 20);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        gy_before + 20
    );
}
