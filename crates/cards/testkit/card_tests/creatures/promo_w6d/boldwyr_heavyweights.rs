//! Behavioral tests for Boldwyr Heavyweights.

#[allow(clippy::wildcard_imports)]
use super::*;

fn boldwyr_heavyweights() -> CardIndex {
    card_index("6fb45c80-0b6a-4283-a8e6-185b8e4bc756")
}

#[test]
fn boldwyr_heavyweights_lets_opponent_search_creature_to_battlefield() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[boldwyr_heavyweights()])
        .hand(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre_in_lib = hand_to_library_top(&mut engine, p1, gray_ogre());
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, boldwyr_heavyweights());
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
        panic!(
            "expected opponent library search, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p1);
    assert_eq!(min, 0);
    assert_eq!(max, 1);
    assert!(options.contains(&ogre_in_lib));

    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![ogre_in_lib],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let heavies = on_battlefield(&engine, p0, boldwyr_heavyweights()).expect("8/8 on board");
    assert_eq!(pt(&engine, heavies), (8, 8));
    assert!(keywords(&engine, heavies).contains(KeywordSet::TRAMPLE));
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());
    assert_eq!(library_size(&engine, p1), lib_before - 1);
}

#[test]
fn boldwyr_heavyweights_opponent_may_fail_to_find() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[boldwyr_heavyweights()])
        .hand(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    hand_to_library_top(&mut engine, p1, gray_ogre());
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, boldwyr_heavyweights());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(p1, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, gray_ogre()).is_none());
    assert_eq!(library_size(&engine, p1), lib_before);
}
