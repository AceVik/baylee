#[allow(clippy::wildcard_imports)]
use super::*;

fn sakura_tribe_scout() -> CardIndex {
    card_index("0c319f45-cb0f-4641-acd8-145768acb3fc")
}

#[test]
fn sakura_tribe_scout_puts_land_card_from_hand_onto_battlefield() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[sakura_tribe_scout()])
        .hand(0, &[forest(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let scout = on_battlefield(&engine, p0, sakura_tribe_scout()).expect("Scout on battlefield");
    let hand_forest = in_hand(&engine, p0, forest()).expect("Forest in hand");
    let hand_bear = in_hand(&engine, p0, grizzly_bears()).expect("Bear in hand");

    activate(&mut engine, p0, sakura_tribe_scout(), 0);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected ChooseCards for Scout, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(min, 0);
    assert_eq!(max, 1);
    assert!(
        options.contains(&hand_forest) && !options.contains(&hand_bear),
        "Scout offers land card and excludes creature card: {options:?}"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![hand_forest],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let bf_forest = on_battlefield(&engine, p0, forest()).expect("Forest entered battlefield");
    assert!(!is_tapped(&engine, bf_forest));
    assert!(is_tapped(&engine, scout));
    assert!(in_hand(&engine, p0, forest()).is_none());
}
