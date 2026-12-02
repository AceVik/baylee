#[allow(clippy::wildcard_imports)]
use super::*;

fn vedalken_shackles() -> CardIndex {
    card_index("fddac567-c42c-453b-9c82-c3140b374a06")
}

#[test]
fn vedalken_shackles_controls_creature_while_tapped_and_ignores_later_pump() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[vedalken_shackles(), island(), island(), forest()])
        .hand(0, &[giant_growth()])
        .battlefield(1, &[gray_ogre(), hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let shackles = on_battlefield(&engine, p0, vedalken_shackles()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let giant = on_battlefield(&engine, p1, hill_giant()).unwrap();
    for isl in all_on_battlefield(&engine, p0, island()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: isl })
            .unwrap();
    }

    activate(&mut engine, p0, vedalken_shackles(), 1);
    let targets = aim_at(&mut engine, p0, ogre);
    assert!(targets.contains(&ogre));
    assert!(
        !targets.contains(&giant),
        "power 3 exceeds the 2 Islands P0 controls"
    );
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, shackles));
    assert_eq!(on_battlefield(&engine, p0, gray_ogre()), Some(ogre));
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_none());

    cast_from_hand(&mut engine, p0, giant_growth());
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, ogre), (5, 5));
    assert_eq!(
        on_battlefield(&engine, p0, gray_ogre()),
        Some(ogre),
        "pumping power above Island count later does not end control"
    );

    reach_their_main_phase(&mut engine, p1);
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
                objects: vec![shackles],
            },
        )
        .unwrap();
    reach_main_phase(&mut engine, p0);
    assert!(is_tapped(&engine, shackles));
    assert_eq!(on_battlefield(&engine, p0, gray_ogre()), Some(ogre));

    reach_their_main_phase(&mut engine, p1);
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
    assert!(!is_tapped(&engine, shackles));
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_none());
    assert_eq!(on_battlefield(&engine, p1, gray_ogre()), Some(ogre));
}
