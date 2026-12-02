#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::MARATH_WILL_OF_THE_WILD;

#[test]
fn marath_enters_with_mana_spent_counters_and_activates_xmin1_modal_ability() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mountain(), forest(), plains(), forest(), forest()])
        .hand(0, &[MARATH_WILL_OF_THE_WILD])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Marath for {R}{G}{W} (3 mana spent -> enters with 3 +1/+1 counters), leaving 2 mana floating.
    tap_all_mana(&mut engine, p0);
    cast_from_hand(&mut engine, p0, MARATH_WILL_OF_THE_WILD);
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    let marath = on_battlefield(&engine, p0, MARATH_WILL_OF_THE_WILD).unwrap();
    assert_eq!(
        engine
            .state()
            .object(marath)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        3
    );

    // Mode 1: {X}, Remove X +1/+1 counters -> deal X=2 damage to opponent (XMin1).
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: marath,
                ability_index: 0,
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseMode(1)).unwrap();
    let Pending::ChooseNumber { min, max, .. } = engine.pending() else {
        panic!("expected ChooseNumber(X), got {:?}", engine.pending());
    };
    assert_eq!((*min, *max), (1, 2));
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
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

    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(
        engine
            .state()
            .object(marath)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        1
    );
}
