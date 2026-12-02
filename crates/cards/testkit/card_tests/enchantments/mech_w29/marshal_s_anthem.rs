#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, MARSHAL_S_ANTHEM};

#[test]
fn marshals_anthem_kicked_twice_reanimates_up_to_two_creatures_and_pumps_them() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(0, &[MARSHAL_S_ANTHEM, GRIZZLY_BEARS, HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = in_hand(&engine, p0, GRIZZLY_BEARS).unwrap();
    let giant = in_hand(&engine, p0, HILL_GIANT).unwrap();
    for id in [bear, giant] {
        engine
            .dev_state_mut(p0)
            .unwrap()
            .move_object(
                id,
                ZoneLocation::Graveyard(p0),
                ZonePosition::Top,
                Cause::Effect,
            )
            .unwrap();
    }
    tap_all_mana(&mut engine, p0); // 8 white: {2}{W}{W} + 2 * {1}{W}
    cast_from_hand(&mut engine, p0, MARSHAL_S_ANTHEM);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap(); // kicked twice
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!("expected ETB ChooseTargets, got {:?}", engine.pending());
    };
    assert_eq!((min, max), (0, 2));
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

    assert!(on_battlefield(&engine, p0, GRIZZLY_BEARS).is_some());
    assert!(on_battlefield(&engine, p0, HILL_GIANT).is_some());
    assert_eq!(pt(&engine, bear), (3, 3));
}
