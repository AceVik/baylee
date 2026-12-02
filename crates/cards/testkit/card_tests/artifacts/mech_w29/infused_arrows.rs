#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, INFUSED_ARROWS};

#[test]
fn infused_arrows_removes_x_charge_counters_to_give_minus_x_minus_x() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[INFUSED_ARROWS])
        .battlefield(1, &[GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let arrows = on_battlefield(&engine, p0, INFUSED_ARROWS).unwrap();
    let bear = on_battlefield(&engine, p1, GRIZZLY_BEARS).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(arrows)
        .unwrap()
        .counters
        .set(CounterKind::Charge, 2);
    engine.dev_state_mut(p0).unwrap().refresh_characteristics();
    engine.refresh_offer();

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: arrows,
                ability_index: 0,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));
    assert!(in_graveyard(&engine, p1, GRIZZLY_BEARS).is_some());
    assert_eq!(
        engine
            .state()
            .object(arrows)
            .unwrap()
            .counters
            .get(CounterKind::Charge),
        0
    );
}
