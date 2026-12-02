#[allow(clippy::wildcard_imports)]
use super::*;

fn sword_of_body_and_mind() -> CardIndex {
    card_index("fac42229-4f5f-4d04-85dd-5031d4e435aa")
}

#[test]
fn sword_of_body_and_mind_prevents_green_and_blue_targeting() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                sword_of_body_and_mind(),
                gray_ogre(),
                forest(),
                forest(),
                forest(),
                island(),
            ],
        )
        .hand(0, &[giant_growth(), unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let growth = in_hand(&engine, p0, giant_growth()).unwrap();
    let bounce = in_hand(&engine, p0, unsummon()).unwrap();
    let forests = all_on_battlefield(&engine, p0, forest());
    let isl = on_battlefield(&engine, p0, island()).unwrap();

    // Before equipping, both Giant Growth (green) and Unsummon (blue) can legally target Gray Ogre.
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: forests[0] })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: isl })
        .unwrap();
    assert!(priority_offer(&engine).castable.contains(&growth));
    assert!(priority_offer(&engine).castable.contains(&bounce));

    // Spend {G} + 1 more Forest to Equip {2}, keeping 1 Forest ({G}) and {U} open via next turn.
    assert!(walk_to_own_main(&mut engine, p0));
    let forests = all_on_battlefield(&engine, p0, forest());
    let isl = on_battlefield(&engine, p0, island()).unwrap();
    for land in &forests[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, sword_of_body_and_mind(), 0);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, ogre), (4, 4));
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: forests[2] })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: isl })
        .unwrap();
    assert!(
        !priority_offer(&engine).castable.contains(&growth),
        "protection from green prevents Giant Growth from targeting equipped creature"
    );
    assert!(
        !priority_offer(&engine).castable.contains(&bounce),
        "protection from blue prevents Unsummon from targeting equipped creature"
    );
}

#[test]
fn sword_of_body_and_mind_evades_green_blue_blockers_makes_wolf_and_mills_ten() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[sword_of_body_and_mind(), gray_ogre(), forest(), forest()],
        )
        .battlefield(1, &[canopy_spider(), air_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let spider = on_battlefield(&engine, p1, canopy_spider()).unwrap();
    let air = on_battlefield(&engine, p1, air_elemental()).unwrap();

    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, sword_of_body_and_mind(), 0);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);

    let lib_before = library_size(&engine, p1);
    let blocks = attack_and_collect_blocks(&mut engine, ogre, p1);
    assert!(!legends_kit::may_block(&blocks, spider, ogre));
    assert!(!legends_kit::may_block(&blocks, air, ogre));
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(legends_kit::life(&engine, p1), 16);
    assert_eq!(library_size(&engine, p1), lib_before - 10);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        10
    );
    let wolves = tokens_of(&engine, p0);
    assert_eq!(wolves.len(), 1);
    assert_eq!(pt(&engine, wolves[0]), (2, 2));
    assert!(
        engine
            .state()
            .object(wolves[0])
            .unwrap()
            .characteristics()
            .colors
            .contains(baylee_core::color::Color::Green)
    );
}
