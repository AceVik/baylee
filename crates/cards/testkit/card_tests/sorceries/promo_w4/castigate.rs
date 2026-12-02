//! `cards/sorceries/promo_w4/castigate.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "28a972a6-cf67-4ee3-aa91-f7b2549f6c48"
fn castigate() -> CardIndex {
    card_index("28a972a6-cf67-4ee3-aa91-f7b2549f6c48")
}

/// `Castigate` (`{W}{B}`): targets only an opponent, reveals their hand, offers
/// only nonland cards, and exiles the chosen card (rather than discarding it).
#[test]
fn castigate_reveals_opponents_hand_and_exiles_chosen_nonland_card() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[plains(), swamp()])
        .hand(0, &[castigate()])
        .hand(1, &[plains(), sol_ring(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = in_hand(&engine, p1, plains()).unwrap();
    let p1_ring = in_hand(&engine, p1, sol_ring()).unwrap();
    let p1_bears = in_hand(&engine, p1, index::GRIZZLY_BEARS).unwrap();

    cast_from_hand(&mut engine, p0, castigate());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!(
            "expected opponent target choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(
        options,
        vec![p1],
        "Castigate targets only an opponent, not yourself"
    );
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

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
        panic!("expected nonland choice prompt, got {:?}", engine.pending());
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert!(options.contains(&p1_ring) && options.contains(&p1_bears));
    assert!(
        !options.contains(&p1_plains),
        "land cards cannot be chosen by Castigate"
    );
    assert!(engine.journal().entries().iter().any(|entry| matches!(
        &entry.event,
        GameEvent::Revealed { player, cards } if *player == p1 && cards.len() == 3
    )));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p1_bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(p1_bears).unwrap().zone,
        Zone::Exile,
        "chosen nonland card is exiled, not discarded"
    );
    assert!(in_graveyard(&engine, p1, index::GRIZZLY_BEARS).is_none());
    assert!(in_hand(&engine, p1, sol_ring()).is_some());
    assert!(in_hand(&engine, p1, plains()).is_some());
}
