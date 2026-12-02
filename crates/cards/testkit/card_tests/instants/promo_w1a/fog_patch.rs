//! `cards/sets/2000/src/nem/fog_patch.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "eb8ff6c1-f9b4-4dae-8f46-0f1ad4c05355"
fn fog_patch() -> CardIndex {
    card_index("eb8ff6c1-f9b4-4dae-8f46-0f1ad4c05355")
}

/// `Fog Patch` ({1}{G}): cast only during the declare blockers step; all
/// attacking creatures become blocked (including unblockable ones).
#[test]
fn fog_patch_only_during_declare_blockers_and_blocks_all_attackers() {
    let mut engine = lk::game(
        SEED,
        &[index::PHANTOM_WARRIOR, index::HILL_GIANT],
        &[],
        &[],
        &[fog_patch(), fog_patch()],
    );
    let warrior = lk::obj(&engine, P0, index::PHANTOM_WARRIOR);
    let giant = lk::obj(&engine, P0, index::HILL_GIANT);

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Green, 2)]);
    assert!(
        !lk::castable(&engine, P1, fog_patch()),
        "cannot be cast during the first main phase"
    );

    lk::attack(&mut engine, &[warrior, giant]);
    lk::block(&mut engine, &[]);

    lk::to_step(&mut engine, P1, Step::DeclareBlockers);
    lk::float(&mut engine, P1, &[(ManaColor::Green, 2)]);
    assert!(lk::castable(&engine, P1, fog_patch()));
    lk::cast_at(&mut engine, P1, fog_patch(), &[], &[]);

    lk::through_combat(&mut engine);
    assert_eq!(
        lk::life(&engine, P1),
        20,
        "all attacking creatures became blocked and dealt 0 combat damage"
    );

    lk::pass_once(&mut engine);
    lk::float(&mut engine, P1, &[(ManaColor::Green, 2)]);
    assert!(
        !lk::castable(&engine, P1, fog_patch()),
        "cannot be cast during the second main phase"
    );
}
