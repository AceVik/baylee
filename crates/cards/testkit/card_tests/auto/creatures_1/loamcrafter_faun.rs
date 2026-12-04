//! Loamcrafter Faun: the reflexive choice counts the lands actually discarded.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn faun() -> CardIndex {
    card_index("2fbfdbcc-5f89-47b2-bd8d-49c797e0624f")
}

#[test]
fn loamcrafter_faun_limits_targets_to_the_discarded_lands() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[],
        &[
            faun(),
            forest(),
            plains(),
            index::GRIZZLY_BEARS,
            index::GRAY_OGRE,
            index::LLANOWAR_ELVES,
            index::LIGHTNING_BOLT,
        ],
        &[index::GRAY_OGRE],
    );
    let bears = hand_to_graveyard(&mut engine, lk::P0, index::GRIZZLY_BEARS);
    let ogre = hand_to_graveyard(&mut engine, lk::P0, index::GRAY_OGRE);
    let elves = hand_to_graveyard(&mut engine, lk::P0, index::LLANOWAR_ELVES);
    let opposing = hand_to_graveyard(&mut engine, lk::P1, index::GRAY_OGRE);
    let land_a = in_hand(&engine, lk::P0, forest()).unwrap();
    let land_b = in_hand(&engine, lk::P0, plains()).unwrap();
    let nonland = in_hand(&engine, lk::P0, index::LIGHTNING_BOLT).unwrap();

    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut engine, lk::P0, faun());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, lk::P0);
    assert!(options.contains(&land_a) && options.contains(&land_b));
    assert!(!options.contains(&nonland));
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseObjects {
                objects: vec![land_a, land_b],
            },
        )
        .unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((player, min, max), (lk::P0, 0, 2));
    assert!(options.contains(&bears) && options.contains(&ogre) && options.contains(&elves));
    assert!(!options.contains(&land_a) && !options.contains(&opposing));
    assert!(
        engine
            .apply(
                lk::P0,
                PlayerAction::ChooseTargets {
                    objects: vec![bears, ogre, elves],
                    players: vec![],
                },
            )
            .is_err()
    );
    engine
        .apply(
            lk::P0,
            PlayerAction::ChooseTargets {
                objects: vec![bears, ogre],
                players: vec![],
            },
        )
        .unwrap();
    lk::settle(&mut engine);
    assert_eq!(in_hand(&engine, lk::P0, index::GRIZZLY_BEARS), Some(bears));
    assert_eq!(in_hand(&engine, lk::P0, index::GRAY_OGRE), Some(ogre));
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Graveyard(lk::P1))
            .contains(&opposing)
    );
}

#[test]
fn loamcrafter_faun_declining_discard_creates_no_reflexive_ability() {
    let mut engine = lk::game(SEED, &[], &[], &[faun(), forest()], &[]);
    let land = in_hand(&engine, lk::P0, forest()).unwrap();
    lk::float(&mut engine, lk::P0, &[(ManaColor::Green, 3)]);
    cast_with_floating(&mut engine, lk::P0, faun());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        assert!(
            !matches!(e.pending(), Pending::ChooseTargets { .. }),
            "declining the discard must not create a reflexive target choice"
        );
        at_rest(e, lk::P0)
    });
    assert_eq!(in_hand(&engine, lk::P0, forest()), Some(land));
}
