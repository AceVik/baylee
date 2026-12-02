#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::BRAIN_IN_A_JAR;

#[test]
fn brain_in_a_jar_scries_x_by_removing_x_charge_counters() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island(), island(), island(), BRAIN_IN_A_JAR])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let jar = on_battlefield(&engine, p0, BRAIN_IN_A_JAR).unwrap();
    engine
        .dev_state_mut(p0)
        .unwrap()
        .object_mut(jar)
        .unwrap()
        .counters
        .set(CounterKind::Charge, 2);
    engine.dev_state_mut(p0).unwrap().refresh_characteristics();
    tap_all_mana(&mut engine, p0);

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: jar,
                ability_index: 1,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::Arrange { cards, .. } = engine.pending().clone() else {
        panic!("expected Scry 2 Arrange prompt, got {:?}", engine.pending());
    };
    assert_eq!(cards.len(), 2);
    engine
        .apply(
            p0,
            PlayerAction::Arrange {
                piles: vec![cards, vec![]],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));
    assert_eq!(
        engine
            .state()
            .object(jar)
            .unwrap()
            .counters
            .get(CounterKind::Charge),
        0
    );
}
