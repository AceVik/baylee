#[allow(clippy::wildcard_imports)]
use super::*;

fn skyreach_manta() -> CardIndex {
    card_index("58eab745-9afa-4db7-9d8a-f5eb0b9dca6c")
}

#[test]
fn skyreach_manta_sunbursts_five_counters_and_flies() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island(), swamp(), mountain(), forest()])
        .hand(0, &[skyreach_manta()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, skyreach_manta());
    pass_until(&mut engine, stack_is_empty);

    let manta = on_battlefield(&engine, p0, skyreach_manta()).unwrap();
    assert_eq!(counters_on(&engine, manta, CounterKind::P1P1), 5);
    assert_eq!(pt(&engine, manta), (5, 5));
    assert!(keywords(&engine, manta).contains(KeywordSet::FLYING));

    assert!(walk_to_own_main(&mut engine, p0));
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let blocks = attack_and_collect_blocks(&mut engine, manta, p1);
    assert!(!legends_kit::may_block(&blocks, ogre, manta));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 15);
}

#[test]
fn skyreach_manta_cast_with_zero_colors_dies_immediately_as_0_0() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[basalt_monolith(), mana_vault()])
        .hand(0, &[skyreach_manta()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let monolith = on_battlefield(&engine, p0, basalt_monolith()).unwrap();
    let vault = on_battlefield(&engine, p0, mana_vault()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: monolith })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: vault })
        .unwrap();
    cast_with_floating(&mut engine, p0, skyreach_manta());
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, skyreach_manta()).is_some());
}
