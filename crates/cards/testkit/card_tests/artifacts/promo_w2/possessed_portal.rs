#[allow(clippy::wildcard_imports)]
use super::*;

fn possessed_portal() -> CardIndex {
    card_index("33345c43-3e77-4d9c-a9b5-5d723e1e5c69")
}

#[test]
fn possessed_portal_skips_draws_and_forces_discard_or_sacrifice_each_end_step() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[possessed_portal(), llanowar_elves()])
        .hand(0, &[plains(), island()])
        .battlefield(1, &[gray_ogre(), forest()])
        .hand(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = in_hand(&engine, p0, plains()).unwrap();
    let p1_ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let p1_lib_before = library_size(&engine, p1);
    let p0_lib_before = library_size(&engine, p0);

    // P0 turn 1 end step: P0 chooses to discard Plains; P1 declines discard then sacrifices Gray Ogre.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_plains],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p1),
    );
    engine
        .apply(p1, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    let Pending::ChooseCards {
        player, min, max, ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected permanent sacrifice choice, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (1, 1));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![p1_ogre],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, plains()).is_some());
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());

    // P1's draw step draw is skipped.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(library_size(&engine, p1), p1_lib_before);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p1)).len(), 1);
    assert_eq!(library_size(&engine, p0), p0_lib_before);
}
