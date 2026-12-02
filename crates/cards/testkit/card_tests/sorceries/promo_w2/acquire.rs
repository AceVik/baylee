//! `Acquire` (`5DN`), played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::index;

fn acquire() -> CardIndex {
    card_index("f1c3d749-5cdb-4af2-967f-6413d6cb04fe")
}

/// `Acquire` searches target opponent's library for an artifact card, puts it
/// onto the battlefield under your control, ignores non-artifacts, and shuffles
/// that opponent's library (even when failing to find).
#[test]
fn acquire_steals_artifact_from_opponents_library_and_shuffles() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[island(); 5])
        .hand(0, &[acquire()])
        .hand(1, &[sol_ring(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = hand_to_library_top(&mut engine, p1, sol_ring());
    let bear = hand_to_library_top(&mut engine, p1, index::GRIZZLY_BEARS);
    let lib_before = library_size(&engine, p1);
    let log_start = engine.state().journal.entries().len();

    cast_from_hand(&mut engine, p0, acquire());
    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!("expected ChoosePlayer, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p1]);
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
    assert_eq!((player, min, max), (p0, 0, 1));
    assert!(options.contains(&ring), "artifact card must be offered");
    assert!(
        !options.contains(&bear),
        "non-artifact creature must not be offered"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    let stolen = engine.state().object(ring).expect("ring exists");
    assert_eq!(stolen.zone, Zone::Battlefield);
    assert_eq!(stolen.controller, p0, "enters under caster's control");
    assert_eq!(stolen.owner, p1, "remains owned by opponent");
    assert_eq!(library_size(&engine, p1), lib_before - 1);
    let shuffled = engine.state().journal.entries()[log_start..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Shuffled { player, .. } if player == p1));
    assert!(shuffled, "opponent must shuffle after search");

    // Failing to find still shuffles target opponent's library.
    let mut fail = Duel::new(SEED, forest())
        .battlefield(0, &[island(); 5])
        .hand(0, &[acquire()])
        .hand(1, &[sol_ring()])
        .start();
    keep_mulligans(&mut fail);
    reach_main_phase(&mut fail, p0);
    let _ring = hand_to_library_top(&mut fail, p1, sol_ring());
    let fail_lib = library_size(&fail, p1);
    let fail_log = fail.state().journal.entries().len();

    cast_from_hand(&mut fail, p0, acquire());
    fail.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
    pass_until(&mut fail, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::SearchLibrary,
                ..
            }
        )
    });
    fail.apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut fail, |e| at_rest(e, p0));

    assert!(on_battlefield(&fail, p0, sol_ring()).is_none());
    assert_eq!(library_size(&fail, p1), fail_lib);
    let fail_shuffled = fail.state().journal.entries()[fail_log..]
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::Shuffled { player, .. } if player == p1));
    assert!(fail_shuffled, "failing to find must still shuffle");
}
