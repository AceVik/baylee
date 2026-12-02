#[allow(clippy::wildcard_imports)]
use super::*;

fn rust_elemental() -> CardIndex {
    card_index("21af6b08-1dd1-4e7f-be7b-cc8e70c578c7")
}

#[test]
fn rust_elemental_flies_sacrifices_another_artifact_or_taps_and_drains_four() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[rust_elemental(), sol_ring(), ornithopter()])
        .battlefield(1, &[ornithopter(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0 && matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let ring = on_battlefield(&engine, p0, sol_ring()).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![ring],
            },
        )
        .unwrap();
    reach_their_main_phase(&mut engine, p0);

    let elem = on_battlefield(&engine, p0, rust_elemental()).unwrap();
    let p0_thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let p1_thopter = on_battlefield(&engine, p1, ornithopter()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    assert!(keywords(&engine, elem).contains(KeywordSet::FLYING));

    // Flying check against ground creature (Gray Ogre).
    let blocks = attack_and_collect_blocks(&mut engine, elem, p1);
    assert!(!legends_kit::may_block(&blocks, ogre, elem));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 16);

    // P0 turn 3 upkeep: must sacrifice another artifact you control (only P0's Ornithopter).
    pass_until(&mut engine, |e| {
        e.state().turn.active == p0 && matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        min,
        max,
        options,
        ..
    } = engine.pending().clone()
    else {
        unreachable!();
    };
    assert_eq!(player, p0);
    assert_eq!((min, max), (1, 1));
    assert_eq!(options, vec![p0_thopter]);
    assert!(!options.contains(&elem));
    assert!(!options.contains(&p1_thopter));

    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_thopter],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, ornithopter()).is_some());
    assert!(
        !is_tapped(&engine, elem),
        "untapped normally; not tapped by upkeep"
    );
    assert_eq!(legends_kit::life(&engine, p0), 20);

    // P0 turn 5 upkeep: no other artifacts left -> Rust Elemental taps and P0 loses 4 life.
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(is_tapped(&engine, elem));
    assert_eq!(legends_kit::life(&engine, p0), 16);
}
