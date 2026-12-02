#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index::{GRIZZLY_BEARS, HILL_GIANT, VOYAGER_DRAKE};

#[test]
fn voyager_drake_kicked_twice_grants_flying_to_up_to_two_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                GRIZZLY_BEARS,
                HILL_GIANT,
            ],
        )
        .hand(0, &[VOYAGER_DRAKE])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bear = on_battlefield(&engine, p0, GRIZZLY_BEARS).unwrap();
    let giant = on_battlefield(&engine, p0, HILL_GIANT).unwrap();
    tap_all_mana(&mut engine, p0); // {3}{U} + 2 * {U}
    cast_from_hand(&mut engine, p0, VOYAGER_DRAKE);
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    let Pending::ChooseTargets { min, max, .. } = engine.pending().clone() else {
        panic!(
            "expected Voyager Drake ETB ChooseTargets, got {:?}",
            engine.pending()
        );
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

    assert!(
        engine
            .state()
            .object(bear)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::FLYING)
    );
    assert!(
        engine
            .state()
            .object(giant)
            .unwrap()
            .characteristics()
            .keywords
            .contains(KeywordSet::FLYING)
    );
}
