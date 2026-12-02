//! `cards/artifacts/.../consulate_dreadnought.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn consulate_dreadnought() -> CardIndex {
    card_index("bc822c9a-633f-4830-9cb3-9af6a80622e4")
}

/// Crew 6 requires total power 6 or more to animate Consulate Dreadnought as a
/// 7/11 artifact creature until end of turn.
#[test]
fn consulate_dreadnought_crews_six_and_attacks_as_seven_eleven() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[consulate_dreadnought(), hill_giant(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let dread = on_battlefield(&engine, p0, consulate_dreadnought()).expect("Dreadnought on board");
    let giants = all_on_battlefield(&engine, p0, hill_giant());
    assert_eq!(giants.len(), 2);
    assert!(!types(&engine, dread).contains(TypeSet::CREATURE));

    activate(&mut engine, p0, consulate_dreadnought(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: giants.clone(),
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(giants.iter().all(|&g| is_tapped(&engine, g)));
    assert!(types(&engine, dread).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, dread), (7, 11));

    let _ = attack_and_collect_blocks(&mut engine, dread, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);

    assert_eq!(engine.state().players[1].life, 13);
    assert!(!types(&engine, dread).contains(TypeSet::CREATURE));
}
