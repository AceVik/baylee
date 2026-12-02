//! `cards/artifacts/mv_5/the_eternity_elevator.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn the_eternity_elevator() -> CardIndex {
    card_index("11323af4-b8b8-4ca9-932f-377c7fd77dea")
}

/// The Eternity Elevator (11323af4-b8b8-4ca9-932f-377c7fd77dea) — {5} Legendary Artifact — Spacecraft:
/// "{T}: Add {C}{C}{C}."
/// "Station"
/// "20+ | {T}: Add X mana of any one color, where X is the number of charge counters on The Eternity Elevator."
///
/// Taps for {C}{C}{C} below 20 charge counters while keeping its 20+ mana ability locked,
/// never animates into a creature even when stationed past 20+, and taps for X mana of any
/// chosen color equal to its total charge counters at 20+.
#[test]
fn the_eternity_elevator_adds_three_colorless_below_twenty_and_x_colored_at_twenty_plus() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[the_eternity_elevator(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elevator = on_battlefield(&engine, p0, the_eternity_elevator()).unwrap();
    let giant = on_battlefield(&engine, p0, hill_giant()).unwrap();

    // At 19 charge counters (< 20+), ability 2 is not legal; ability 1 taps for {C}{C}{C}.
    set_counters(&mut engine, elevator, CounterKind::Charge, 19);
    if let Pending::Priority { legal, .. } = engine.pending() {
        assert!(
            !legal.abilities.contains(&(elevator, 2)),
            "20+ mana ability must not be offered at 19 charge counters"
        );
    }
    activate(&mut engine, p0, the_eternity_elevator(), 1);
    assert!(is_tapped(&engine, elevator));
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Colorless),
        3
    );

    // Next turn of p0: untaps; Station with 3-power Hill Giant (19 + 3 = 22 charge counters >= 20).
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    activate(&mut engine, p0, the_eternity_elevator(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, elevator, CounterKind::Charge), 22);
    assert!(
        !engine
            .state()
            .object(elevator)
            .unwrap()
            .characteristics()
            .types
            .contains(TypeSet::CREATURE),
        "bodiless Spacecraft never animates into a creature at 20+"
    );

    // Activate 20+ mana ability (index 2): adds 22 mana of chosen color.
    activate(&mut engine, p0, the_eternity_elevator(), 2);
    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseColor prompt, got {:?}", engine.pending());
    };
    assert_eq!(options.len(), 5);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Blue),
        22
    );
}
