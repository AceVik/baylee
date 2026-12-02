#[allow(clippy::wildcard_imports)]
use super::*;

fn memnarch() -> CardIndex {
    card_index("52d8e70b-7e94-4e17-811f-70afe39ff9bd")
}

#[test]
fn memnarch_turns_permanent_into_artifact_and_steals_artifacts_indefinitely() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                memnarch(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .battlefield(1, &[llanowar_elves(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let thopter = on_battlefield(&engine, p1, ornithopter()).unwrap();
    let mem = on_battlefield(&engine, p0, memnarch()).unwrap();
    let islands = all_on_battlefield(&engine, p0, island());

    // Activate ability 1 first to verify non-artifact Llanowar Elves is not yet a valid target.
    for isl in &islands[..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *isl })
            .unwrap();
    }
    activate(&mut engine, p0, memnarch(), 1);
    let steal_opts = aim_at(&mut engine, p0, thopter);
    assert!(!steal_opts.contains(&elves));
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, ornithopter()).is_some());

    // Activate ability 0 ({1}{U}{U}): make Llanowar Elves an artifact indefinitely.
    for isl in &islands[4..7] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *isl })
            .unwrap();
    }
    activate(&mut engine, p0, memnarch(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert!(types(&engine, elves).contains(TypeSet::ARTIFACT.union(TypeSet::CREATURE)));

    // Next turn: steal the artifactized Llanowar Elves indefinitely, even after Memnarch dies.
    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, memnarch(), 1);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());

    kill(&mut engine, mem);
    assert!(walk_to_own_main(&mut engine, p1));
    assert!(
        on_battlefield(&engine, p0, llanowar_elves()).is_some(),
        "Memnarch's control-change effect lasts indefinitely"
    );
}
