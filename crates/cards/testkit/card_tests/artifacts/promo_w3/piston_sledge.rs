#[allow(clippy::wildcard_imports)]
use super::*;

fn piston_sledge() -> CardIndex {
    card_index("ba5d8c0d-3e4e-4652-86d2-80ce2f48dc0f")
}

#[test]
fn piston_sledge_attaches_on_etb_to_own_creature_and_equips_by_sacrificing_artifact() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                forest(),
                forest(),
                forest(),
                llanowar_elves(),
                gray_ogre(),
                ornithopter(),
            ],
        )
        .hand(0, &[piston_sledge()])
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let opp_giant = on_battlefield(&engine, p1, hill_giant()).unwrap();

    cast_from_hand(&mut engine, p0, piston_sledge());
    let etb_targets = pass_until_targets(&mut engine, p0);
    assert!(etb_targets.contains(&elves));
    assert!(!etb_targets.contains(&opp_giant));
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, elves), (4, 2));
    assert_eq!(pt(&engine, ogre), (2, 2));

    // Equip by sacrificing Ornithopter onto Gray Ogre.
    activate(&mut engine, p0, piston_sledge(), 0);
    let mut paid_sac = false;
    let mut aimed = false;
    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::Priority { .. } => break,
            Pending::ChooseCards { options, .. } => {
                assert!(options.contains(&thopter));
                paid_sac = true;
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![thopter],
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseTargets { .. } => {
                aimed = true;
                let _ = aim_at(&mut engine, p0, ogre);
            }
            other => panic!("unexpected pending prompt: {other:?}"),
        }
    }
    assert!(paid_sac && aimed);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, ornithopter()).is_some());
    assert_eq!(pt(&engine, elves), (1, 1));
    assert_eq!(pt(&engine, ogre), (5, 3));
}
