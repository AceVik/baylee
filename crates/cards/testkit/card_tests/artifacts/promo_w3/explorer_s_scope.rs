#[allow(clippy::wildcard_imports)]
use super::*;

fn explorer_s_scope() -> CardIndex {
    card_index("a563ede9-b92f-4285-88f8-abcbdd017742")
}

#[test]
fn explorers_scope_puts_revealed_land_tapped_and_leaves_nonland_on_top() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[explorer_s_scope(), llanowar_elves(), forest()])
        .hand(0, &[plains(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let top_plains = hand_to_library_top(&mut engine, p0, plains());

    tap_lands(&mut engine, p0);
    activate(&mut engine, p0, explorer_s_scope(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    // Attack with Plains on top -> put onto battlefield tapped.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elves, baylee_core::ids::Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!((min, max), (0, 1));
    assert_eq!(options, vec![top_plains]);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![top_plains],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);

    assert_eq!(on_battlefield(&engine, p0, plains()), Some(top_plains));
    assert!(is_tapped(&engine, top_plains));

    // Next turn: put Gray Ogre (nonland) on top and attack -> stays on top of library.
    assert!(walk_to_own_main(&mut engine, p0));
    let top_ogre = hand_to_library_top(&mut engine, p0, gray_ogre());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elves, baylee_core::ids::Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0),
    );
    let Pending::ChooseCards {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert!(options.is_empty());
    assert_eq!((min, max), (0, 0));
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);

    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(p0))
            .last()
            .copied(),
        Some(top_ogre)
    );
}
