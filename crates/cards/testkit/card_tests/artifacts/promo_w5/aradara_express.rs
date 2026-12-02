//! `cards/artifacts/.../aradara_express.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn aradara_express() -> CardIndex {
    card_index("be96b9e1-10ef-4955-8d23-c39384def86d")
}

/// Crew 4 turns Aradara Express into an 8/6 artifact creature with menace
/// requiring two or more blockers.
#[test]
fn aradara_express_crews_four_and_has_menace_until_eot() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[aradara_express(), gray_ogre(), gray_ogre()])
        .battlefield(1, &[hill_giant(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let express = on_battlefield(&engine, p0, aradara_express()).expect("Express on board");
    let ogres = all_on_battlefield(&engine, p0, gray_ogre());
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");
    let elf = on_battlefield(&engine, p1, llanowar_elves()).expect("Elves on board");

    assert!(!types(&engine, express).contains(TypeSet::CREATURE));

    activate(&mut engine, p0, aradara_express(), 0);
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: ogres })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(types(&engine, express).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, express), (8, 6));
    assert!(keywords(&engine, express).contains(KeywordSet::MENACE));

    // Menace refuses a single blocker (Hill Giant alone) while accepting two blockers.
    let _ = attack_and_collect_blocks(&mut engine, express, p1);
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareBlockers {
                    blockers: vec![(giant, express)],
                },
            )
            .is_err()
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(giant, express), (elf, express)],
            },
        )
        .unwrap();
    reach_their_main_phase(&mut engine, p1);
    assert!(!types(&engine, express).contains(TypeSet::CREATURE));
}
