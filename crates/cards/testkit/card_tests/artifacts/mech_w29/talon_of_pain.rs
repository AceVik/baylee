#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::TALON_OF_PAIN;

#[test]
fn talon_of_pain_gains_charge_counter_and_deals_x_damage_with_x_mana_and_counters() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[mountain(), mountain(), TALON_OF_PAIN])
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let talon = on_battlefield(&engine, p0, TALON_OF_PAIN).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));
    assert_eq!(
        engine
            .state()
            .object(talon)
            .unwrap()
            .counters
            .get(CounterKind::Charge),
        1
    );
    assert_eq!(engine.state().players[1].life, 17);

    // Remaining {R} pays X=1 alongside removing 1 charge counter.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: talon,
                ability_index: 1,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));
    assert_eq!(engine.state().players[1].life, 16);
    assert_eq!(
        engine
            .state()
            .object(talon)
            .unwrap()
            .counters
            .get(CounterKind::Charge),
        0
    );
}
