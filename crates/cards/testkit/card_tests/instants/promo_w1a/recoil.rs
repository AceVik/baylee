//! `cards/sets/2000/src/inv/recoil.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "1579bf86-4400-4467-88e8-1c5ba1209804"
fn recoil() -> CardIndex {
    card_index("1579bf86-4400-4467-88e8-1c5ba1209804")
}

/// `Recoil` ({1}{U}{B}): returns target permanent to its owner's hand, then
/// that player discards a card (which may be the returned permanent or another card).
#[test]
fn recoil_bounces_permanent_and_forces_owner_to_discard() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[recoil()],
        &[index::HILL_GIANT],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let giant = in_hand(&engine, P1, index::HILL_GIANT).unwrap();

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Black, 1)],
    );
    cast_with_floating(&mut engine, P0, recoil());
    lk::aim(&mut engine, &[bears], &[]);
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
        panic!("expected discard prompt for P1, got {:?}", engine.pending());
    };
    assert_eq!(player, P1);
    assert_eq!((min, max), (1, 1));
    assert!(
        options.contains(&bears) && options.contains(&giant),
        "returned permanent is in hand before the discard choice: {options:?}"
    );
    engine
        .apply(
            P1,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    lk::settle(&mut engine);

    assert!(in_hand(&engine, P1, index::GRIZZLY_BEARS).is_some());
    assert!(in_graveyard(&engine, P1, index::HILL_GIANT).is_some());
}

/// When the target permanent's owner had an empty hand, `Recoil` forces them to
/// discard the bounced permanent itself.
#[test]
fn recoil_discards_bounced_permanent_when_owners_hand_was_empty() {
    let mut engine = lk::game(SEED, &[], &[index::SOL_RING], &[recoil()], &[]);
    let ring = lk::obj(&engine, P1, index::SOL_RING);

    lk::float(
        &mut engine,
        P0,
        &[(ManaColor::Blue, 2), (ManaColor::Black, 1)],
    );
    cast_with_floating(&mut engine, P0, recoil());
    lk::aim(&mut engine, &[ring], &[]);
    pass_until(&mut engine, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::ChooseCards { .. })
    });
    if let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    {
        assert_eq!(player, P1);
        assert_eq!(options, vec![ring]);
        engine
            .apply(
                P1,
                PlayerAction::ChooseObjects {
                    objects: vec![ring],
                },
            )
            .unwrap();
    }
    lk::settle(&mut engine);

    assert!(on_battlefield(&engine, P1, index::SOL_RING).is_none());
    assert!(in_hand(&engine, P1, index::SOL_RING).is_none());
    assert!(in_graveyard(&engine, P1, index::SOL_RING).is_some());
}
