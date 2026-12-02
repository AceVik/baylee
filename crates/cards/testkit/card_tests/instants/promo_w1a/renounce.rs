//! `cards/sets/1999/src/mmq/renounce.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "72f9a6f7-ea26-438d-aafa-758239fd3681"
fn renounce() -> CardIndex {
    card_index("72f9a6f7-ea26-438d-aafa-758239fd3681")
}

/// `Renounce` ({1}{W}): lets you sacrifice any number of permanents you control
/// (including noncreatures) and gains 2 life per permanent sacrificed.
#[test]
fn renounce_sacrifices_any_number_of_permanents_and_gains_life() {
    let mut engine = lk::game(
        SEED,
        &[index::PLAINS, index::SOL_RING, index::GRIZZLY_BEARS],
        &[index::HILL_GIANT],
        &[renounce(), renounce()],
        &[],
    );
    let land = lk::obj(&engine, P0, index::PLAINS);
    let ring = lk::obj(&engine, P0, index::SOL_RING);
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::White, 4)]);
    cast_with_floating(&mut engine, P0, renounce());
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
        panic!("expected sacrifice choice, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert_eq!((min, max), (0, 3));
    assert!(options.contains(&land) && options.contains(&ring) && options.contains(&bears));
    assert!(
        !options.contains(&giant),
        "cannot sacrifice opponent's permanent"
    );

    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![land, ring],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, P0, index::PLAINS).is_some());
    assert!(in_graveyard(&engine, P0, index::SOL_RING).is_some());
    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(
        lk::life(&engine, P0),
        24,
        "2 sacrificed permanents gain 4 life"
    );

    // Zero sacrifices is legal and gains 0 life.
    cast_with_floating(&mut engine, P0, renounce());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert_eq!(lk::life(&engine, P0), 24);
}
