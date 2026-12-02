//! `cards/artifacts/.../irontread_crusher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn irontread_crusher() -> CardIndex {
    card_index("c951fca7-f333-4ca3-b5d6-83967d1d093d")
}

/// Crew 3 turns Irontread Crusher into a 6/6 artifact creature until end of turn.
#[test]
fn irontread_crusher_crews_three_and_attacks_as_six_six() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[irontread_crusher(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let crusher = on_battlefield(&engine, p0, irontread_crusher()).expect("Crusher on board");
    let giant = on_battlefield(&engine, p0, hill_giant()).expect("Hill Giant on board");
    assert!(!types(&engine, crusher).contains(TypeSet::CREATURE));

    activate(&mut engine, p0, irontread_crusher(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![giant],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, giant));
    assert!(types(&engine, crusher).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, crusher), (6, 6));

    let _ = attack_and_collect_blocks(&mut engine, crusher, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);

    assert_eq!(engine.state().players[1].life, 14);
    assert!(!types(&engine, crusher).contains(TypeSet::CREATURE));
}
