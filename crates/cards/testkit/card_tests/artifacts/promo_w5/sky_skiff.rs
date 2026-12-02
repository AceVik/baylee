//! `cards/artifacts/.../sky_skiff.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sky_skiff() -> CardIndex {
    card_index("f2c43b85-8c42-4b23-84c2-bec8d6230039")
}

/// Crew 1 turns Sky Skiff into a 2/3 flying artifact creature until end of turn.
#[test]
fn sky_skiff_crews_one_with_flying_and_evades_grounded_blockers() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[sky_skiff(), llanowar_elves()])
        .battlefield(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let skiff = on_battlefield(&engine, p0, sky_skiff()).expect("Sky Skiff on board");
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("Elves on board");
    let giant = on_battlefield(&engine, p1, hill_giant()).expect("Hill Giant on board");

    activate(&mut engine, p0, sky_skiff(), 0);
    engine
        .apply(p0, PlayerAction::ChooseObjects { objects: vec![elf] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, skiff), (2, 3));
    assert!(keywords(&engine, skiff).contains(KeywordSet::FLYING));

    let blocks = attack_and_collect_blocks(&mut engine, skiff, p1);
    assert!(!blocks.iter().any(|opt| opt.blocker == giant));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    reach_their_main_phase(&mut engine, p1);

    assert_eq!(engine.state().players[1].life, 18);
    assert!(!types(&engine, skiff).contains(TypeSet::CREATURE));
}
