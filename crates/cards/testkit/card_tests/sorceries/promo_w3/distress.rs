//! `cards/sorceries/promo_w3/distress.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "7bb1b48b-aa6b-4064-9355-c43b0f509388"
fn distress() -> CardIndex {
    card_index("7bb1b48b-aa6b-4064-9355-c43b0f509388")
}

/// `Distress` (`{B}{B}`): targets any player, reveals their hand, offers only
/// nonland cards, and forces them to discard the chosen card.
#[test]
fn distress_reveals_hand_and_discards_chosen_nonland_card() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[swamp(), swamp()])
        .hand(0, &[distress()])
        .hand(1, &[plains(), sol_ring(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = in_hand(&engine, p1, plains()).unwrap();
    let p1_ring = in_hand(&engine, p1, sol_ring()).unwrap();
    let p1_bears = in_hand(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, distress());
    let Pending::ChooseTargets { players, .. } = engine.pending().clone() else {
        panic!("expected player target choice, got {:?}", engine.pending());
    };
    assert!(
        players.contains(&p0) && players.contains(&p1),
        "Distress may target any player"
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
            "expected discard selection prompt, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert!(options.contains(&p1_ring) && options.contains(&p1_bears));
    assert!(
        !options.contains(&p1_plains),
        "land cards cannot be chosen by Distress"
    );
    assert!(
        engine.journal().entries().iter().any(|entry| matches!(
            &entry.event,
            GameEvent::Revealed { player, cards } if *player == p1 && cards.contains(&p1_plains)
        )),
        "target player's entire hand is revealed"
    );

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_some());
    assert!(in_hand(&engine, p1, plains()).is_some());
    assert!(in_hand(&engine, p1, sol_ring()).is_some());
}
