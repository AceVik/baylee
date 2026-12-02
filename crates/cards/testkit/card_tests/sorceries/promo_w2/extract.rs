//! `Extract` (`ODY`), played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn extract() -> CardIndex {
    card_index("36e937a9-e15e-4404-bcdd-c2b0943a34ad")
}

/// `Extract` searches target player's library for any card (mandatory while
/// non-empty because there is no stated quality), exiles it, and shuffles that
/// player's library.
#[test]
fn extract_exiles_chosen_card_from_target_library_and_shuffles() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(0, &[island()])
        .hand(0, &[extract()])
        .hand(1, &[sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = hand_to_library_top(&mut engine, p1, sol_ring());
    let lib_before = library_size(&engine, p1);
    let log_start = engine.state().journal.entries().len();

    cast_from_hand(&mut engine, p0, extract());
    let Pending::ChoosePlayer { options, .. } = engine.pending().clone() else {
        panic!("expected ChoosePlayer, got {:?}", engine.pending());
    };
    assert!(options.contains(&p0) && options.contains(&p1));
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (p0, 1, 1));
    assert!(options.contains(&ring));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert_eq!(engine.state().object(ring).unwrap().zone, Zone::Exile);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&ring)
    );
    assert_eq!(library_size(&engine, p1), lib_before - 1);
    let shuffled = engine.state().journal.entries()[log_start..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Shuffled { player, .. } if player == p1));
    assert!(shuffled, "target player shuffles library");
}
