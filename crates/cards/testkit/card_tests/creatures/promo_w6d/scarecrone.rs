//! Behavioral tests for Scarecrone.

#[allow(clippy::wildcard_imports)]
use super::*;

fn scarecrone() -> CardIndex {
    card_index("f45716dc-c613-4b14-865d-419395fb02f6")
}

#[test]
fn scarecrone_sacrifices_scarecrow_to_draw_and_reanimates_artifact_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                scarecrone(),
                scarecrone(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[triskelion(), sol_ring(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let trisk_gy = hand_to_graveyard(&mut engine, p0, triskelion());
    let ring_gy = hand_to_graveyard(&mut engine, p0, sol_ring());
    let ogre_gy = hand_to_graveyard(&mut engine, p0, gray_ogre());

    // Ability 1: {4}, {T}: return only artifact creature card from your graveyard.
    let mut paid = 0;
    let lands = all_on_battlefield(&engine, p0, forest());
    for &land in &lands[..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
        paid += 1;
    }
    assert_eq!(paid, 4);
    activate(&mut engine, p0, scarecrone(), 1);
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected graveyard artifact creature choice");
    };
    assert!(options.contains(&trisk_gy));
    assert!(!options.contains(&ring_gy), "noncreature artifact excluded");
    assert!(!options.contains(&ogre_gy), "nonartifact creature excluded");
    aim_at(&mut engine, p0, trisk_gy);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, triskelion()).is_some());

    // Ability 0: {1}, Sacrifice a Scarecrow: Draw a card.
    let lib_before = library_size(&engine, p0);
    let sac_target = all_on_battlefield(&engine, p0, scarecrone())[0];
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: lands[4] })
        .unwrap();
    activate(&mut engine, p0, scarecrone(), 0);
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        panic!("expected scarecrow sacrifice choice");
    };
    assert!(options.contains(&sac_target));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![sac_target],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(p0)).len(), 1);
}
