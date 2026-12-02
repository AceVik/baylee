//! `cards/artifacts/.../mycosynth_wellspring.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mycosynth_wellspring() -> CardIndex {
    card_index("9ec43ec6-b625-4be8-8f79-3679e6657dbc")
}

/// Both entering the battlefield and being put into a graveyard from the
/// battlefield let you search your library for a basic land card and put it
/// into your hand.
#[test]
fn mycosynth_wellspring_searches_basic_land_on_etb_and_dies() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains(), plains()])
        .hand(0, &[mycosynth_wellspring(), disenchant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before = library_size(&engine, p0);

    // Cast Mycosynth Wellspring ({2}) -> ETB optional search.
    let cast_lands: Vec<ObjectId> = lands_of(&engine, p0).into_iter().take(2).collect();
    tap_mana_where(&mut engine, p0, |id| cast_lands.contains(&id));
    cast_with_floating(&mut engine, p0, mycosynth_wellspring());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!(
            "expected library search choices, got {:?}",
            engine.pending()
        );
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let wellspring =
        on_battlefield(&engine, p0, mycosynth_wellspring()).expect("Wellspring on board");
    // -1 cast Wellspring +1 found basic land => hand_before.
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );
    assert_eq!(library_size(&engine, p0), lib_before - 1);

    // Destroy it with Disenchant -> dies trigger searches another basic land.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, disenchant());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![wellspring],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected dies search choices, got {:?}", engine.pending());
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(wellspring).unwrap().zone,
        Zone::Graveyard
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );
    assert_eq!(library_size(&engine, p0), lib_before - 2);
}
