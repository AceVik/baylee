//! `cards/sorceries/promo_w3/shattered_dreams.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "91c2f488-2b49-4499-8d5d-c1aff73a4b57"
fn shattered_dreams() -> CardIndex {
    card_index("91c2f488-2b49-4499-8d5d-c1aff73a4b57")
}

/// `Shattered Dreams` (`{B}`): targets only an opponent, reveals their hand,
/// offers only artifact cards, and forces them to discard the chosen artifact.
#[test]
fn shattered_dreams_targets_opponent_and_discards_chosen_artifact() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp()])
        .hand(0, &[shattered_dreams()])
        .hand(
            1,
            &[
                plains(),
                index::GRIZZLY_BEARS,
                sol_ring(),
                index::ORNITHOPTER,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = in_hand(&engine, p1, plains()).unwrap();
    let p1_bears = in_hand(&engine, p1, index::GRIZZLY_BEARS).unwrap();
    let p1_ring = in_hand(&engine, p1, sol_ring()).unwrap();
    let p1_thopter = in_hand(&engine, p1, index::ORNITHOPTER).unwrap();

    cast_from_hand(&mut engine, p0, shattered_dreams());
    let Pending::ChooseTargets { players, .. } = engine.pending().clone() else {
        panic!(
            "expected opponent target choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(
        players,
        vec![p1],
        "Shattered Dreams targets only an opponent, not yourself"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();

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
            "expected artifact choice prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert!(options.contains(&p1_ring) && options.contains(&p1_thopter));
    assert!(!options.contains(&p1_plains) && !options.contains(&p1_bears));
    assert!(engine.journal().entries().iter().any(|entry| matches!(
        &entry.event,
        GameEvent::Revealed { player, cards } if *player == p1 && cards.len() == 4
    )));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert!(in_hand(&engine, p1, index::ORNITHOPTER).is_some());
    assert!(in_hand(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(in_hand(&engine, p1, plains()).is_some());
}
