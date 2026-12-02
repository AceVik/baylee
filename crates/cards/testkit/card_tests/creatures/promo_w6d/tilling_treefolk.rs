//! Behavioral tests for Tilling Treefolk.

#[allow(clippy::wildcard_imports)]
use super::*;

fn tilling_treefolk() -> CardIndex {
    card_index("8a011d0d-da29-4287-b50c-12746abfa38c")
}

#[test]
fn tilling_treefolk_returns_up_to_two_land_cards_from_your_graveyard() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest()])
        .hand(0, &[tilling_treefolk(), forest(), plains(), gray_ogre()])
        .hand(1, &[mountain()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let fst_gy = hand_to_graveyard(&mut engine, p0, forest());
    let pln_gy = hand_to_graveyard(&mut engine, p0, plains());
    let ogre_gy = hand_to_graveyard(&mut engine, p0, gray_ogre());
    let opp_mtn_gy = hand_to_graveyard(&mut engine, p1, mountain());

    cast_from_hand(&mut engine, p0, tilling_treefolk());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options, min, max, ..
    } = engine.pending().clone()
    else {
        panic!("expected graveyard land target choice");
    };
    assert_eq!((min, max), (0, 2));
    assert!(options.contains(&fst_gy));
    assert!(options.contains(&pln_gy));
    assert!(!options.contains(&ogre_gy), "nonland excluded");
    assert!(!options.contains(&opp_mtn_gy), "opponents yard excluded");

    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![fst_gy, pln_gy],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_hand(&engine, p0, forest()).is_some());
    assert!(in_hand(&engine, p0, plains()).is_some());
    assert!(in_graveyard(&engine, p0, gray_ogre()).is_some());
}
