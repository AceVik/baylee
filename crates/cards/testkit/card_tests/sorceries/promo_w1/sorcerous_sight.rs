//! `crates/cards/sets/1997/src/por/sorcerous_sight.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sorcerous_sight() -> CardIndex {
    card_index("20370c3b-231f-4d9d-8b6e-f1eb25fa4b5d")
}

/// Sorcerous Sight ({U}) privately shows target opponent's hand to the caster
/// without revealing or discarding any card, then draws a card.
#[test]
fn sorcerous_sight_looks_at_opponents_hand_privately_and_draws_a_card() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4039, forest())
        .battlefield(0, &[island()])
        .hand(0, &[sorcerous_sight()])
        .hand(1, &[plains(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = in_hand(&engine, p1, plains()).expect("P1 Plains");
    let p1_ring = in_hand(&engine, p1, sol_ring()).expect("P1 Sol Ring");
    let lib_before = library_size(&engine, p0);
    let journal_before = engine.state().journal.len();

    cast_from_hand(&mut engine, p0, sorcerous_sight());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!(
            "expected target opponent choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p1], "Sorcerous Sight targets an opponent");
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on LookAtHand")
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ChoicePrompt::LookAtHand);
    assert_eq!((min, max), (0, 0));
    assert_eq!(options.len(), 2);
    assert!(options.contains(&p1_plains) && options.contains(&p1_ring));

    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(in_hand(&engine, p1, plains()), Some(p1_plains));
    assert_eq!(in_hand(&engine, p1, sol_ring()), Some(p1_ring));
    assert!(
        !engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|e| matches!(e.event, GameEvent::Revealed { player, .. } if player == p1)),
        "looking at an opponent's hand must not publicly reveal it"
    );
    assert!(in_graveyard(&engine, p0, sorcerous_sight()).is_some());
}
