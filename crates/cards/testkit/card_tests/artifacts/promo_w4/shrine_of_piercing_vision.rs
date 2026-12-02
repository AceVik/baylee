//! `cards/artifacts/.../shrine_of_piercing_vision.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn shrine_of_piercing_vision() -> CardIndex {
    card_index("9017da9a-2cd5-42fe-a82d-63c34e952344")
}

fn storm_crow() -> CardIndex {
    card_index("000d5588-5a4c-434e-988d-396632ade42c")
}

/// Gains a charge counter on upkeep and whenever you cast a blue spell, then
/// sacrifices for `{T}` to look at top X, put one in hand, and order the rest
/// on the bottom of your library.
#[test]
fn shrine_of_piercing_vision_charges_and_picks_one_then_orders_bottom() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[shrine_of_piercing_vision(), island(), island()])
        .battlefield(1, &[island(), island()])
        .hand(0, &[storm_crow(), plains(), mountain(), forest()])
        .hand(1, &[storm_crow()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shrine = on_battlefield(&engine, p0, shrine_of_piercing_vision()).expect("Shrine on board");

    // 1. Cast your blue spell (+1 charge) and put three distinct lands onto library top.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, storm_crow());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 1);

    // 2. Opponent's blue spell does not add a charge counter.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, storm_crow());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 1);

    // 3. Cycle through p0's next two upkeeps to reach 3 charge counters.
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 2);
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    assert_eq!(counters_on(&engine, shrine, CounterKind::Charge), 3);

    let top_plains = hand_to_library_top(&mut engine, p0, plains());
    let top_mountain = hand_to_library_top(&mut engine, p0, mountain());
    let top_forest = hand_to_library_top(&mut engine, p0, forest());

    // Activate ability 2 ({T}, Sacrifice) -> pick 1 of top 3 into hand, order remaining 2 on bottom.
    activate(&mut engine, p0, shrine_of_piercing_vision(), 2);
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected look-at-top choice, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 3);
    assert!(options.contains(&top_plains));
    assert!(options.contains(&top_mountain));
    assert!(options.contains(&top_forest));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![top_plains],
            },
        )
        .unwrap();
    let Pending::Arrange {
        cards: remaining,
        piles,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected bottom order arrangement, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(remaining.len(), 2);
    assert_eq!(piles[0].place, ArrangePlace::LibraryBottom);
    // List goes bottom-from-top-end: first entry sits above the second at the bottom.
    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![vec![top_forest, top_mountain]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(shrine).unwrap().zone, Zone::Graveyard);
    assert_eq!(engine.state().object(top_plains).unwrap().zone, Zone::Hand);
    let lib = engine.state().zones.list(ZoneLocation::Library(p0));
    assert_eq!(lib[0], top_mountain);
    assert_eq!(lib[1], top_forest);
}
