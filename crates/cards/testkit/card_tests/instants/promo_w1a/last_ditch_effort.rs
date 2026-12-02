//! `cards/sets/1999/src/ulg/last_ditch_effort.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "cdd8d7cf-28f2-4a4d-a373-40d48bff615b"
fn last_ditch_effort() -> CardIndex {
    card_index("cdd8d7cf-28f2-4a4d-a373-40d48bff615b")
}

/// `Last-Ditch Effort` ({R}): lets you sacrifice any number of creatures you
/// control and deals that much damage to any target.
#[test]
fn last_ditch_effort_sacrifices_creatures_and_deals_that_much_damage() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::LLANOWAR_ELVES, index::SOL_RING],
        &[index::HILL_GIANT],
        &[last_ditch_effort()],
        &[],
    );
    let bears = lk::obj(&engine, P0, index::GRIZZLY_BEARS);
    let elves = lk::obj(&engine, P0, index::LLANOWAR_ELVES);
    let ring = lk::obj(&engine, P0, index::SOL_RING);
    let giant = lk::obj(&engine, P1, index::HILL_GIANT);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P0, last_ditch_effort());
    lk::aim(&mut engine, &[], &[P1]);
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
    assert_eq!((min, max), (0, 2));
    assert!(options.contains(&bears) && options.contains(&elves));
    assert!(
        !options.contains(&ring) && !options.contains(&giant),
        "only creatures you control may be sacrificed: {options:?}"
    );
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![bears, elves],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_graveyard(&engine, P0, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, P0, index::LLANOWAR_ELVES).is_some());
    assert!(on_battlefield(&engine, P0, index::SOL_RING).is_some());
    assert_eq!(
        lk::life(&engine, P1),
        18,
        "2 sacrificed creatures deal 2 damage"
    );
}

/// Sacrificing zero creatures deals 0 damage; sacrificing one creature deals 1
/// damage to a targeted creature.
#[test]
fn last_ditch_effort_allows_zero_sacrifices_and_can_damage_creatures() {
    let mut engine = lk::game(
        SEED,
        &[index::GRIZZLY_BEARS, index::LLANOWAR_ELVES],
        &[index::SAVANNAH_LIONS],
        &[last_ditch_effort(), last_ditch_effort()],
        &[],
    );
    let elves = lk::obj(&engine, P0, index::LLANOWAR_ELVES);
    let lions = lk::obj(&engine, P1, index::SAVANNAH_LIONS);

    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, P0, last_ditch_effort());
    lk::aim(&mut engine, &[lions], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut engine);

    assert_eq!(
        lk::damage_on(&engine, lions),
        0,
        "zero sacrifices deal 0 damage"
    );
    assert!(on_battlefield(&engine, P0, index::LLANOWAR_ELVES).is_some());

    cast_with_floating(&mut engine, P0, last_ditch_effort());
    lk::aim(&mut engine, &[lions], &[]);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            P0,
            PlayerAction::ChooseObjects {
                objects: vec![elves],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(
        in_graveyard(&engine, P1, index::SAVANNAH_LIONS).is_some(),
        "1 damage kills a 2/1"
    );
}
