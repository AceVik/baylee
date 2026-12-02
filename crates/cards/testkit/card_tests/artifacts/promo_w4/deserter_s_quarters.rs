//! `cards/artifacts/.../deserter_s_quarters.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn deserter_s_quarters() -> CardIndex {
    card_index("aa8e0e77-4bbe-42d3-a3db-034fd114f9d7")
}

/// `{6}, {T}` taps target creature and locks it while Deserter's Quarters stays
/// tapped; leaving Quarters tapped on your untap keeps the target locked, and
/// untapping Quarters releases it on the opponent's next untap.
#[test]
fn deserter_s_quarters_taps_and_locks_creature_until_quarters_untaps() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                deserter_s_quarters(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let quarters = on_battlefield(&engine, p0, deserter_s_quarters()).expect("Quarters on board");
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, deserter_s_quarters(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, quarters));
    assert!(is_tapped(&engine, giant));

    // p1's untap: Hill Giant stays tapped because Quarters is still tapped.
    reach_their_main_phase(&mut engine, p1);
    assert!(is_tapped(&engine, giant));

    // p0's untap: choose to leave Quarters tapped -> Giant stays tapped through p1's next turn.
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LeaveTapped,
                ..
            }
        )
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![quarters],
            },
        )
        .unwrap();
    reach_main_phase(&mut engine, p0);
    assert!(is_tapped(&engine, quarters));
    reach_their_main_phase(&mut engine, p1);
    assert!(is_tapped(&engine, giant));

    // p0's next untap: allow Quarters to untap -> Giant now untaps on p1's next turn.
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::ChooseCards {
                prompt: ChoicePrompt::LeaveTapped,
                ..
            }
        )
    });
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    reach_main_phase(&mut engine, p0);
    assert!(!is_tapped(&engine, quarters));
    reach_their_main_phase(&mut engine, p1);
    assert!(!is_tapped(&engine, giant));
}
