//! `crates/cards/sets/2000/src/inv/pain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pain() -> CardIndex {
    card_index("433fcba3-06b8-4f1a-a709-300838251439")
}

/// Pain ({B}) makes target player discard a card; when both halves are
/// affordable both faces appear on `ChooseCastMode`.
#[test]
fn pain_face_forces_target_player_to_discard_a_card() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4025, forest())
        .battlefield(
            0,
            &[swamp(), mountain(), mountain(), mountain(), mountain()],
        )
        .battlefield(1, &[plains()])
        .hand(0, &[pain()])
        .hand(1, &[island(), sol_ring()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_island = in_hand(&engine, p1, island()).expect("P1 Island");
    let p1_ring = in_hand(&engine, p1, sol_ring()).expect("P1 Sol Ring");

    cast_from_hand(&mut engine, p0, pain());
    let Pending::ChooseCastMode { options, .. } = engine.pending().clone() else {
        panic!(
            "expected split-card mode choice, got {:?}",
            engine.pending()
        );
    };
    let pain_slot = options
        .iter()
        .position(|o| matches!(o.kind, CastModeKind::Normal | CastModeKind::Face(0)))
        .expect("Pain (face 0) offered");
    assert!(
        options
            .iter()
            .any(|o| matches!(o.kind, CastModeKind::Face(1))),
        "Suffering (face 1) also offered when both halves are castable"
    );
    engine
        .apply(p0, PlayerAction::ChooseMode(pain_slot))
        .unwrap();

    let Pending::ChoosePlayer { player, options } = engine.pending().clone() else {
        panic!("expected target player choice, got {:?}", engine.pending());
    };
    assert_eq!(player, p0);
    assert_eq!(options, vec![p0, p1]);
    engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (1, 1));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_ring],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(in_graveyard(&engine, p1, sol_ring()).is_some());
    assert_eq!(in_hand(&engine, p1, island()), Some(p1_island));
    assert!(in_graveyard(&engine, p0, pain()).is_some());
}

/// Suffering ({3}{R}) destroys target land and refuses nonland permanents.
#[test]
fn suffering_face_destroys_target_land() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(4026, forest())
        .battlefield(0, &[mountain(); 4])
        .battlefield(1, &[plains(), sol_ring()])
        .hand(0, &[pain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p1_plains = on_battlefield(&engine, p1, plains()).expect("P1 Plains");
    let p1_ring = on_battlefield(&engine, p1, sol_ring()).expect("P1 Sol Ring");

    cast_from_hand(&mut engine, p0, pain());
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let suffering_slot = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Face(1)))
            .expect("Suffering (face 1) offered");
        engine
            .apply(p0, PlayerAction::ChooseMode(suffering_slot))
            .unwrap();
    }

    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseTargets, got {:?}", engine.pending());
    };
    assert!(options.contains(&p1_plains));
    assert!(!options.contains(&p1_ring), "Suffering only targets lands");
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_plains],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| at_rest(e, p0));

    assert!(on_battlefield(&engine, p1, plains()).is_none());
    assert!(in_graveyard(&engine, p1, plains()).is_some());
    assert_eq!(on_battlefield(&engine, p1, sol_ring()), Some(p1_ring));
    assert!(in_graveyard(&engine, p0, pain()).is_some());
}
