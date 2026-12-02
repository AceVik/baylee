#[allow(clippy::wildcard_imports)]
use super::*;

fn drill_skimmer() -> CardIndex {
    card_index("45657f7f-9760-41f9-bcf7-9fbd2bbdb918")
}

#[test]
fn drill_skimmer_gains_shroud_only_with_another_own_artifact_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[drill_skimmer(), mountain(), mountain()])
        .hand(0, &[ornithopter(), lightning_bolt(), lightning_bolt()])
        .battlefield(1, &[ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let skimmer = on_battlefield(&engine, p0, drill_skimmer()).unwrap();
    assert!(keywords(&engine, skimmer).contains(KeywordSet::FLYING));
    assert!(
        !keywords(&engine, skimmer).contains(KeywordSet::SHROUD),
        "opponent's artifact creature does not grant Shroud"
    );

    // Cast own Ornithopter -> now another artifact creature you control grants Shroud.
    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, skimmer).contains(KeywordSet::SHROUD));

    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    // Lightning Bolt cannot target Drill-Skimmer while it has Shroud; kill Ornithopter instead.
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: mountains[0],
            },
        )
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    let bolt_targets = aim_at(&mut engine, p0, thopter);
    assert!(
        !bolt_targets.contains(&skimmer),
        "Shroud excludes Drill-Skimmer from targeting"
    );
    pass_until(&mut engine, stack_is_empty);

    // Once Ornithopter dies, Shroud disappears and Drill-Skimmer can be targeted again.
    assert!(!keywords(&engine, skimmer).contains(KeywordSet::SHROUD));
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: mountains[1],
            },
        )
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    let _ = aim_at(&mut engine, p0, skimmer);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, drill_skimmer()).is_some());
}
