#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, SIMIC_MANIPULATOR};

#[test]
fn simic_manipulator_steals_creature_with_power_at_most_removed_x() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[SIMIC_MANIPULATOR])
        .battlefield(1, &[GRIZZLY_BEARS, HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let manip = on_battlefield(&engine, p0, SIMIC_MANIPULATOR).unwrap();
    let bear = on_battlefield(&engine, p1, GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p1, HILL_GIANT).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(manip)
        .unwrap()
        .counters
        .set(CounterKind::P1P1, 2);
    engine.dev_state_mut(p0).unwrap().refresh_characteristics();
    engine.refresh_offer();

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: manip,
                ability_index: 0,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    let Pending::ChooseTargets { options, .. } = engine.pending() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&bear), "2/2 bear must be legal for X=2");
    assert!(
        !options.contains(&giant),
        "3/3 giant must not be legal for X=2"
    );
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

    assert_eq!(engine.state().object(bear).unwrap().controller, p0);
    assert_eq!(
        engine
            .state()
            .object(manip)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        0
    );
}
