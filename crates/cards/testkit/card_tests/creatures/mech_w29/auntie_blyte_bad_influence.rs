#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::AUNTIE_BLYTE_BAD_INFLUENCE;

#[test]
fn auntie_blyte_gains_counters_from_self_damage_and_flings_them_with_x() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                mountain(),
                mountain(),
                mountain(),
                AUNTIE_BLYTE_BAD_INFLUENCE,
            ],
        )
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let blyte = on_battlefield(&engine, p0, AUNTIE_BLYTE_BAD_INFLUENCE).unwrap();
    tap_all_mana(&mut engine, p0);
    // Bolt yourself -> Auntie Blyte triggers and gets 3 +1/+1 counters.
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));
    assert_eq!(
        engine
            .state()
            .object(blyte)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        3
    );

    // Remaining {1}{R} pays Auntie Blyte's {1}{R}, {T}, Remove X counters ability.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: blyte,
                ability_index: 1,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(3)).unwrap();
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
    assert_eq!(engine.state().players[1].life, 17);
    assert_eq!(
        engine
            .state()
            .object(blyte)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        0
    );
}
