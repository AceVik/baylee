#[allow(clippy::wildcard_imports)]
use super::*;

fn angelheart_vial() -> CardIndex {
    card_index("efbc9b9c-2b8c-4121-b232-350c80f12a2a")
}

#[test]
fn angelheart_vial_gains_charge_counters_from_damage_and_draws_at_four() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[angelheart_vial(), forest(), forest()])
        .battlefield(1, &[mountain(), mountain(), llanowar_elves()])
        .hand(1, &[lightning_bolt(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vial = on_battlefield(&engine, p0, angelheart_vial()).unwrap();
    assert_eq!(counters_on(&engine, vial, CounterKind::Charge), 0);

    // P1 deals 3 damage with Lightning Bolt -> P0 accepts putting 3 charge counters.
    reach_their_main_phase(&mut engine, p1);
    let mountains = all_on_battlefield(&engine, p1, mountain());
    engine
        .apply(
            p1,
            PlayerAction::ActivateManaAbility {
                source: mountains[0],
            },
        )
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(legends_kit::life(&engine, p0), 17);
    assert_eq!(counters_on(&engine, vial, CounterKind::Charge), 3);

    // Second Bolt can be declined -> counters remain 3 while life drops to 14.
    engine
        .apply(
            p1,
            PlayerAction::ActivateManaAbility {
                source: mountains[1],
            },
        )
        .unwrap();
    cast_with_floating(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(legends_kit::life(&engine, p0), 14);
    assert_eq!(counters_on(&engine, vial, CounterKind::Charge), 3);

    // Unblocked 1/1 Llanowar Elves adds 1 charge counter -> 4 counters.
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let _ = attack_and_collect_blocks(&mut engine, elves, p0);
    legends_kit::block(&mut engine, &[]);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(legends_kit::life(&engine, p0), 13);
    assert_eq!(counters_on(&engine, vial, CounterKind::Charge), 4);

    // Activate Vial: {2}, {T}, Remove 4 charge counters -> gain 2 life and draw a card.
    reach_main_phase(&mut engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, angelheart_vial(), 0);
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, vial));
    assert_eq!(counters_on(&engine, vial, CounterKind::Charge), 0);
    assert_eq!(legends_kit::life(&engine, p0), 15);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );
}
