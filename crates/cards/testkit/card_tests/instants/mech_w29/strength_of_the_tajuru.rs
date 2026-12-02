#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, STRENGTH_OF_THE_TAJURU};

#[test]
fn strength_of_the_tajuru_puts_x_counters_on_one_plus_kicks_creatures() {
    let (p0, _p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                GRIZZLY_BEARS,
                HILL_GIANT,
            ],
        )
        .hand(0, &[STRENGTH_OF_THE_TAJURU])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p0, HILL_GIANT).unwrap();
    tap_all_mana(&mut engine, p0); // 5 green: {2}{G}{G} + 1 kick ({1})
    cast_from_hand(&mut engine, p0, STRENGTH_OF_THE_TAJURU);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap(); // X = 2
    engine.apply(p0, PlayerAction::ChooseNumber(1)).unwrap(); // kicked once -> 2 targets
    let Pending::ChooseTargets { min, max, .. } = engine.pending() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!((*min, *max), (2, 2));
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear, giant],
                players: vec![],
            },
        )
        .unwrap();
    assert!(matches!(drive_to_rest(&mut engine, p0), Rest::Reached));

    assert_eq!(
        engine
            .state()
            .object(bear)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        2
    );
    assert_eq!(
        engine
            .state()
            .object(giant)
            .unwrap()
            .counters
            .get(CounterKind::P1P1),
        2
    );
}
