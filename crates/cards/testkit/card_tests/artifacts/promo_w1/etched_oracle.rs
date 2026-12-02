#[allow(clippy::wildcard_imports)]
use super::*;

fn etched_oracle() -> CardIndex {
    card_index("7ecfa47e-1165-46a6-884c-290b1c14d020")
}

#[test]
fn etched_oracle_sunbursts_four_counters_and_draws_three_for_target_player() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island(), swamp(), mountain(), forest()])
        .hand(0, &[etched_oracle()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast using 4 distinct colors (leave 1 Forest untapped for activation).
    for card in [plains(), island(), swamp(), mountain()] {
        let land = on_battlefield(&engine, p0, card).unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, etched_oracle());
    pass_until(&mut engine, stack_is_empty);

    let oracle = on_battlefield(&engine, p0, etched_oracle()).unwrap();
    assert_eq!(counters_on(&engine, oracle, CounterKind::P1P1), 4);
    assert_eq!(pt(&engine, oracle), (4, 4));

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let p1_hand_before = engine.state().zones.list(ZoneLocation::Hand(p1)).len();
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, etched_oracle(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();

    // Four +1/+1 counters removed as cost -> 0/0 dies immediately before resolution, trigger still draws 3.
    assert!(in_graveyard(&engine, p0, etched_oracle()).is_some());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 3
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)).len(),
        p1_hand_before
    );
}

#[test]
fn etched_oracle_with_only_three_colors_cannot_activate_draw_ability() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island(), mountain(), mountain(), forest()])
        .hand(0, &[etched_oracle()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // W+U+R+R = 3 distinct colors -> 3 +1/+1 counters (short of 4).
    for card in [plains(), island()] {
        let land = on_battlefield(&engine, p0, card).unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    for land in all_on_battlefield(&engine, p0, mountain()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, etched_oracle());
    pass_until(&mut engine, stack_is_empty);

    let oracle = on_battlefield(&engine, p0, etched_oracle()).unwrap();
    assert_eq!(counters_on(&engine, oracle, CounterKind::P1P1), 3);
    assert!(!ability_offered(&engine, oracle, 0));
}
