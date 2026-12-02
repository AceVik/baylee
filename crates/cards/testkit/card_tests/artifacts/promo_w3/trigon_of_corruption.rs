#[allow(clippy::wildcard_imports)]
use super::*;

fn trigon_of_corruption() -> CardIndex {
    card_index("0da19cd4-7b3f-47bb-bb35-cbcc88ab53cd")
}

#[test]
fn trigon_of_corruption_enters_with_three_recharges_with_bb_and_puts_minus_counter() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[swamp(), swamp(), swamp(), swamp(), swamp(), swamp()],
        )
        .hand(0, &[trigon_of_corruption()])
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let swamps = all_on_battlefield(&engine, p0, swamp());
    for s in &swamps[..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *s })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, trigon_of_corruption());
    pass_until(&mut engine, stack_is_empty);

    let trigon = on_battlefield(&engine, p0, trigon_of_corruption()).unwrap();
    let giant = on_battlefield(&engine, p1, hill_giant()).unwrap();
    assert_eq!(counters_on(&engine, trigon, CounterKind::Charge), 3);

    // Recharge (+1 charge counter for {B}{B}, {T}).
    for s in &swamps[4..6] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *s })
            .unwrap();
    }
    activate(&mut engine, p0, trigon_of_corruption(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, trigon, CounterKind::Charge), 4);

    // Next turn remove 1 charge counter ({2}, {T}) -> -1/-1 counter on Hill Giant.
    assert!(walk_to_own_main(&mut engine, p0));
    let swamps = all_on_battlefield(&engine, p0, swamp());
    for s in &swamps[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *s })
            .unwrap();
    }
    activate(&mut engine, p0, trigon_of_corruption(), 1);
    let _ = aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, trigon, CounterKind::Charge), 3);
    assert_eq!(counters_on(&engine, giant, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, giant), (2, 2));
}
