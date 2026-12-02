//! `cards/sorceries/promo_w3/death_cloud.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "680f5eca-b98e-4f73-a852-ab629d94297e"
fn death_cloud() -> CardIndex {
    card_index("680f5eca-b98e-4f73-a852-ab629d94297e")
}

/// `Death Cloud` (`{X}{B}{B}{B}`): each player loses X life, discards X cards,
/// sacrifices X creatures, and sacrifices X lands (clamping when a player
/// controls fewer than X permanents of a type).
#[test]
fn death_cloud_drains_discards_and_sacrifices_creatures_and_lands() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                index::GRIZZLY_BEARS,
                index::LLANOWAR_ELVES,
                index::HILL_GIANT,
            ],
        )
        .battlefield(1, &[plains(), plains(), plains(), index::GRIZZLY_BEARS])
        .hand(0, &[death_cloud(), forest(), island(), mountain()])
        .hand(1, &[plains(), island(), mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_forest = in_hand(&engine, p0, forest()).unwrap();
    let p1_plains_hand = in_hand(&engine, p1, plains()).unwrap();
    let p0_giant = on_battlefield(&engine, p0, index::HILL_GIANT).unwrap();
    let p0_swamps = all_on_battlefield(&engine, p0, swamp());
    let p1_plains_bf = all_on_battlefield(&engine, p1, plains());

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, death_cloud());
    assert!(matches!(engine.pending(), Pending::ChooseNumber { .. }));
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();

    // Discard 2 cards: each player keeps 1 of 3.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected P0 discard keep prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max, prompt), (p0, 1, 1, ChoicePrompt::Keep));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_forest],
            },
        )
        .unwrap();

    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected P1 discard keep prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max, prompt), (p1, 1, 1, ChoicePrompt::Keep));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_plains_hand],
            },
        )
        .unwrap();

    // Sacrifice 2 creatures: P0 keeps 1 of 3; P1 has only 1 creature so it is auto-sacrificed.
    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected P0 creature keep prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(
        (player, min, max, prompt),
        (p0, 1, 1, ChoicePrompt::KeepCreatures)
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_giant],
            },
        )
        .unwrap();

    // Sacrifice 2 lands: P0 keeps 3 of 5 swamps; P1 keeps 1 of 3 plains.
    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P0 land keep prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        (player, min, max, prompt),
        (p0, 3, 3, ChoicePrompt::KeepLands)
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: p0_swamps[..3].to_vec(),
            },
        )
        .unwrap();

    let Pending::ChooseCards {
        player,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected P1 land keep prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        (player, min, max, prompt),
        (p1, 1, 1, ChoicePrompt::KeepLands)
    );
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_plains_bf[0]],
            },
        )
        .unwrap();

    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[0].life, 18);
    assert_eq!(engine.state().players[1].life, 18);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)),
        &[p0_forest]
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p1)),
        &[p1_plains_hand]
    );
    assert!(on_battlefield(&engine, p0, index::HILL_GIANT).is_some());
    assert!(on_battlefield(&engine, p0, index::GRIZZLY_BEARS).is_none());
    assert!(on_battlefield(&engine, p0, index::LLANOWAR_ELVES).is_none());
    assert!(
        on_battlefield(&engine, p1, index::GRIZZLY_BEARS).is_none(),
        "P1's lone creature was automatically sacrificed"
    );
    assert_eq!(lands_of(&engine, p0).len(), 3);
    assert_eq!(lands_of(&engine, p1).len(), 1);
}
