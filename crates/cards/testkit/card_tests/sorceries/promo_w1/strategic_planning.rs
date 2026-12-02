//! `crates/cards/sets/1999/src/ptk/strategic_planning.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn strategic_planning() -> CardIndex {
    card_index("02b5acf3-47cb-4d39-9307-e02656f1879b")
}

/// Strategic Planning ({1}{U}) privately looks at the top three cards of your
/// library, puts one into your hand, and puts the other two into your graveyard.
#[test]
fn strategic_planning_puts_one_of_top_three_into_hand_and_two_into_graveyard() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(4042, forest())
        .battlefield(0, &[island(), island()])
        .hand(0, &[strategic_planning(), plains(), mountain(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let lib_plains = hand_to_library_top(&mut engine, p0, plains());
    let lib_mountain = hand_to_library_top(&mut engine, p0, mountain());
    let lib_ring = hand_to_library_top(&mut engine, p0, sol_ring());
    let lib_before = library_size(&engine, p0);
    let journal_before = engine.state().journal.len();

    cast_from_hand(&mut engine, p0, strategic_planning());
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
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p0);
    assert_eq!(prompt, ChoicePrompt::PutIntoHand);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options.len(), 3);
    assert!(options.contains(&lib_plains));
    assert!(options.contains(&lib_mountain));
    assert!(options.contains(&lib_ring));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![lib_ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(library_size(&engine, p0), lib_before - 3);
    assert_eq!(in_hand(&engine, p0, sol_ring()), Some(lib_ring));
    assert_eq!(in_graveyard(&engine, p0, plains()), Some(lib_plains));
    assert_eq!(in_graveyard(&engine, p0, mountain()), Some(lib_mountain));
    assert!(in_graveyard(&engine, p0, strategic_planning()).is_some());
    assert!(
        !engine.state().journal.entries()[journal_before..]
            .iter()
            .any(|e| matches!(e.event, GameEvent::Revealed { .. })),
        "looking at the top three does not reveal any card"
    );
}
