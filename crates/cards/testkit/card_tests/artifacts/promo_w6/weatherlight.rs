//! Weatherlight behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn weatherlight() -> CardIndex {
    card_index("73b3682f-396a-4ebe-aaac-6ce3ee36283a")
}

#[test]
fn weatherlight_flies_crews_3_and_digs_top_5_for_historic_on_combat_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[weatherlight(), hill_giant()])
        .battlefield(1, &[hill_giant()])
        .hand(
            0,
            &[mountain(), mountain(), mountain(), sol_ring(), mountain()],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Put Sol Ring among top 5 alongside 4 Mountains.
    let m1 = hand_to_library_top(&mut engine, p0, mountain());
    let _ = hand_to_library_top(&mut engine, p0, mountain());
    let top_ring = hand_to_library_top(&mut engine, p0, sol_ring());
    let _ = hand_to_library_top(&mut engine, p0, mountain());
    let _ = hand_to_library_top(&mut engine, p0, mountain());

    let boat = on_battlefield(&engine, p0, weatherlight()).expect("Weatherlight on board");
    let crew_giant = on_battlefield(&engine, p0, hill_giant()).expect("P0 Hill Giant on board");
    let opp_giant = on_battlefield(&engine, p1, hill_giant()).expect("P1 Hill Giant on board");

    assert!(keywords(&engine, boat).contains(KeywordSet::FLYING));
    assert!(!types(&engine, boat).contains(TypeSet::CREATURE));

    activate(&mut engine, p0, weatherlight(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![crew_giant],
            },
        )
        .expect("crew Weatherlight with Hill Giant");
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, boat).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, boat), (4, 5));
    assert!(
        !baylee_engine::combat::can_block(engine.state(), p1, opp_giant, boat),
        "non-flying Hill Giant cannot block flying Weatherlight"
    );

    let _ = attack_and_collect_blocks(&mut engine, boat, p1);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .expect("unblocked");
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected ChooseCards for historic dig, got {:?}",
            engine.pending()
        );
    };
    assert_eq!((min, max), (0, 1));
    assert!(options.contains(&top_ring));
    assert!(!options.contains(&m1));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![top_ring],
            },
        )
        .expect("put Sol Ring into hand");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().players[1].life, 16);
    assert!(in_hand(&engine, p0, sol_ring()).is_some());
}
