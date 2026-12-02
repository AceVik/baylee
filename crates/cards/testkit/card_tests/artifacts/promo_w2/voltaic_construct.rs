#[allow(clippy::wildcard_imports)]
use super::*;

fn voltaic_construct() -> CardIndex {
    card_index("f5677831-6ca9-4c7b-b02d-f44079c3f663")
}

#[test]
fn voltaic_construct_untaps_artifact_creature_and_excludes_nonartifact() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                voltaic_construct(),
                ornithopter(),
                llanowar_elves(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let construct = on_battlefield(&engine, p0, voltaic_construct()).unwrap();
    assert_eq!(pt(&engine, construct), (2, 2));
    let ty = types(&engine, construct);
    assert!(ty.contains(TypeSet::ARTIFACT));
    assert!(ty.contains(TypeSet::CREATURE));

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let land = on_battlefield(&engine, p0, forest()).unwrap();

    let _ = attack_and_collect_blocks(&mut engine, thopter, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);

    assert!(is_tapped(&engine, thopter));
    activate(&mut engine, p0, llanowar_elves(), 0);
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: land })
        .unwrap();
    assert!(is_tapped(&engine, elves));

    activate(&mut engine, p0, voltaic_construct(), 0);
    let options = aim_at(&mut engine, p0, thopter);
    assert!(options.contains(&thopter));
    assert!(options.contains(&construct));
    assert!(!options.contains(&elves));

    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, thopter));
}
