#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::generated::subtypes;

fn basalt_golem() -> CardIndex {
    card_index("9155f78e-0ccc-4e08-ae79-ef5b2db1183f")
}

#[test]
fn basalt_golem_cant_be_blocked_by_artifact_creatures_and_sacrifices_surviving_blocker() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[basalt_golem()])
        .battlefield(1, &[darksteel_gargoyle(), earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let golem = on_battlefield(&engine, p0, basalt_golem()).unwrap();
    let gargoyle = on_battlefield(&engine, p1, darksteel_gargoyle()).unwrap();
    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();

    let blocks = attack_and_collect_blocks(&mut engine, golem, p1);
    assert!(
        !legends_kit::may_block(&blocks, gargoyle, golem),
        "artifact creatures cannot block Basalt Golem"
    );
    assert!(
        legends_kit::may_block(&blocks, elemental, golem),
        "non-artifact creatures may block Basalt Golem"
    );

    // Block with Earth Elemental (4/5): Golem dies in combat damage, Elemental survives
    // and triggers Basalt Golem's end-of-combat sacrifice + 0/2 Wall token for P1.
    legends_kit::block(&mut engine, &[(elemental, golem)]);
    legends_kit::through_combat(&mut engine);

    assert!(
        in_graveyard(&engine, p0, basalt_golem()).is_some(),
        "4 combat damage kills Basalt Golem"
    );
    assert!(
        in_graveyard(&engine, p1, earth_elemental()).is_some(),
        "blocking creature is sacrificed at end of combat"
    );
    let tokens = tokens_of(&engine, p1);
    assert_eq!(
        tokens.len(),
        1,
        "blocker's controller receives one Wall token"
    );
    let wall = tokens[0];
    assert_eq!(pt(&engine, wall), (0, 2));
    assert!(keywords(&engine, wall).contains(KeywordSet::DEFENDER));
    let wall_chars = engine.state().object(wall).unwrap().characteristics();
    assert!(
        wall_chars
            .types
            .contains(TypeSet::ARTIFACT.union(TypeSet::CREATURE))
    );
    assert!(wall_chars.subtypes.contains(subtypes::creature::WALL));
    assert!(wall_chars.colors.is_empty(), "Wall token is colorless");
}

#[test]
fn basalt_golem_blocker_killed_in_combat_is_not_sacrificed_for_a_wall() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[basalt_golem()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let golem = on_battlefield(&engine, p0, basalt_golem()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();

    let _ = attack_and_collect_blocks(&mut engine, golem, p1);
    legends_kit::block(&mut engine, &[(ogre, golem)]);
    legends_kit::through_combat(&mut engine);

    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
    assert!(
        tokens_of(&engine, p1).is_empty(),
        "a blocker that already died in combat cannot be sacrificed at end of combat"
    );
}
