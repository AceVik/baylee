#[allow(clippy::wildcard_imports)]
use super::*;

fn phyrexian_ironfoot() -> CardIndex {
    card_index("83b4acd0-751d-4882-a32d-6c089bc652ee")
}

fn snow_covered_forest() -> CardIndex {
    card_index("5f0d3be8-e63e-4ade-ae58-6b0c14f2ce6d")
}

#[test]
fn phyrexian_ironfoot_does_not_untap_and_requires_snow_mana_to_untap() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[phyrexian_ironfoot(), forest(), forest()])
        .hand(0, &[snow_covered_forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ironfoot = on_battlefield(&engine, p0, phyrexian_ironfoot()).unwrap();
    let _ = attack_and_collect_blocks(&mut engine, ironfoot, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert!(is_tapped(&engine, ironfoot));
    assert_eq!(legends_kit::life(&engine, p1), 17);

    // Next own main phase: still tapped, and {2} of non-snow mana cannot activate {1}{S}.
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(is_tapped(&engine, ironfoot));
    tap_all_mana(&mut engine, p0);
    assert!(
        !priority_offer(&engine).abilities.contains(&(ironfoot, 1)),
        "non-snow mana cannot pay {{S}}"
    );

    // Play Snow-Covered Forest on next turn -> {1}{S} untaps Phyrexian Ironfoot.
    assert!(walk_to_own_main(&mut engine, p0));
    let _ = play_land(&mut engine, p0, snow_covered_forest());
    let snow = on_battlefield(&engine, p0, snow_covered_forest()).unwrap();
    let normal = on_battlefield(&engine, p0, forest()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: snow })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: normal })
        .unwrap();
    activate(&mut engine, p0, phyrexian_ironfoot(), 1);
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, ironfoot));
}
