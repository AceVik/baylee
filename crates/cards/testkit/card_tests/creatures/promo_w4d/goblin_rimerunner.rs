#[allow(clippy::wildcard_imports)]
use super::*;

fn goblin_rimerunner() -> CardIndex {
    card_index("8505f9a6-a510-43f9-a96d-b840b353e144")
}

fn snow_covered_mountain() -> CardIndex {
    card_index("ca9f660b-e07d-4f42-a46e-abd0ca72510c")
}

#[test]
fn goblin_rimerunner_gains_haste_via_snow_mana_and_stops_target_blocking() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                savannah_lions(),
                mountain(),
                mountain(),
                mountain(),
                snow_covered_mountain(),
            ],
        )
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[goblin_rimerunner()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana_but(&mut engine, p0, Some(snow_covered_mountain()));
    cast_with_floating(&mut engine, p0, goblin_rimerunner());
    pass_until(&mut engine, stack_is_empty);

    let rimerunner =
        on_battlefield(&engine, p0, goblin_rimerunner()).expect("Goblin Rimerunner entered");
    let lions = on_battlefield(&engine, p0, savannah_lions()).expect("Lions out");
    let bear = on_battlefield(&engine, p1, grizzly_bears()).expect("Bear out");
    assert!(!keywords(&engine, rimerunner).contains(KeywordSet::HASTE));

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, goblin_rimerunner(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, rimerunner).contains(KeywordSet::HASTE));

    activate(&mut engine, p0, goblin_rimerunner(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bear],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(is_tapped(&engine, rimerunner));
    assert!(keywords(&engine, bear).contains(KeywordSet::CANT_BLOCK));

    let blockers = attack_and_collect_blocks(&mut engine, lions, p1);
    assert!(!blockers.iter().any(|b| b.blocker == bear));
}
