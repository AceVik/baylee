#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::GEISTFLAME_RESERVOIR;

#[test]
fn geistflame_reservoir_gains_charge_on_instant_and_deals_removed_x_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[mountain(), mountain(), mountain(), GEISTFLAME_RESERVOIR],
        )
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let res = on_battlefield(&engine, p0, GEISTFLAME_RESERVOIR).unwrap();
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
            .object(res)
            .unwrap()
            .counters
            .get(CounterKind::Charge),
        1
    );
    assert_eq!(engine.state().players[1].life, 17);

    // Activate {1}{R}, {T}, Remove X charge counters: deal X damage to opponent.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: res,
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
    assert_eq!(
        engine
            .state()
            .object(res)
            .unwrap()
            .counters
            .get(CounterKind::Charge),
        0
    );
    assert_eq!(engine.state().players[1].life, 16);
}
