//! `Rites of Spring` (`ODY`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn rites_of_spring() -> CardIndex {
    card_index("a7f682ce-3d1f-425c-b65a-11a15791aa9e")
}

/// `Rites of Spring` lets the caster discard any number of cards, then search
/// their library for up to that many basic land cards (excluding nonbasic
/// lands), reveal them, put them into hand, and shuffle (still shuffling when
/// discarding 0 cards).
#[test]
fn rites_of_spring_fetches_up_to_discarded_basic_lands_and_shuffles() {
    let p0 = PlayerId::new(0);

    // Discard 2 cards -> search up to 2 basic lands (Badlands excluded).
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(); 2])
        .hand(
            0,
            &[
                rites_of_spring(),
                index::GRIZZLY_BEARS,
                sol_ring(),
                plains(),
                badlands(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_plains = hand_to_library_top(&mut engine, p0, plains());
    let lib_badlands = hand_to_library_top(&mut engine, p0, badlands());
    let d1 = in_hand(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let d2 = in_hand(&engine, p0, sol_ring()).unwrap();
    let log_start = engine.state().journal.entries().len();

    cast_from_hand(&mut engine, p0, rites_of_spring());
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
        unreachable!()
    };
    assert_eq!(
        (player, min, max, prompt),
        (p0, 0, 2, ChoicePrompt::Discard)
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![d1, d2],
            },
        )
        .unwrap();

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected SearchLibrary prompt, got {:?}", engine.pending());
    };
    assert_eq!(
        (player, min, max, prompt),
        (p0, 0, 2, ChoicePrompt::SearchLibrary)
    );
    assert!(options.contains(&lib_plains));
    assert!(
        !options.contains(&lib_badlands),
        "nonbasic Badlands must not match basic land search"
    );
    let second_basic = options
        .iter()
        .copied()
        .find(|&id| id != lib_plains)
        .expect("at least one Forest in library");
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![lib_plains, second_basic],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    let hand = engine.state().zones.list(ZoneLocation::Hand(p0));
    assert_eq!(hand.len(), 2);
    assert!(hand.contains(&lib_plains) && hand.contains(&second_basic));
    let revealed = engine.state().journal.entries()[log_start..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Revealed { player, .. } if player == p0));
    let shuffled = engine.state().journal.entries()[log_start..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Shuffled { player, .. } if player == p0));
    assert!(revealed, "found basic lands are revealed");
    assert!(shuffled, "library is shuffled");

    // Discard 0 cards -> fetches 0, still shuffles.
    let mut zero = Duel::new(SEED, forest())
        .battlefield(0, &[forest(); 2])
        .hand(0, &[rites_of_spring(), sol_ring()])
        .start();
    keep_mulligans(&mut zero);
    reach_main_phase(&mut zero, p0);
    let log_zero = zero.state().journal.entries().len();

    cast_from_hand(&mut zero, p0, rites_of_spring());
    pass_until(&mut zero, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    zero.apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    if let Pending::ChooseCards { min, max, .. } = zero.pending().clone() {
        assert_eq!((min, max), (0, 0));
        zero.apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
    }
    pass_until(&mut zero, |e| at_rest(e, p0));

    assert_eq!(zero.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);
    let zero_shuffled = zero.state().journal.entries()[log_zero..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Shuffled { player, .. } if player == p0));
    assert!(zero_shuffled, "still shuffles when 0 cards discarded");
}
