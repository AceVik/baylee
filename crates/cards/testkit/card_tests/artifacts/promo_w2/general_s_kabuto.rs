#[allow(clippy::wildcard_imports)]
use super::*;

fn general_s_kabuto() -> CardIndex {
    card_index("cf17889e-9201-4af7-bc2a-9539b04fea15")
}

fn volcanic_spray() -> CardIndex {
    card_index("dcf3cd72-3c3d-4847-83be-105966b0cd6a")
}

#[test]
fn general_s_kabuto_grants_shroud_and_prevents_only_combat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                general_s_kabuto(),
                llanowar_elves(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[lightning_bolt()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    // Equip General's Kabuto ({2}) onto Llanowar Elves -> gains Shroud.
    for m in &mountains[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *m })
            .unwrap();
    }
    activate(&mut engine, p0, general_s_kabuto(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, elves).contains(KeywordSet::SHROUD));

    // Shroud prevents targeting equipped creature with Lightning Bolt.
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: mountains[2],
            },
        )
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    let bolt_targets = aim_at(&mut engine, p0, ogre);
    assert!(!bolt_targets.contains(&elves));
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
}

#[test]
fn general_s_kabuto_prevents_combat_damage_but_not_noncombat_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                general_s_kabuto(),
                llanowar_elves(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .hand(0, &[volcanic_spray()])
        .battlefield(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    let mountains = all_on_battlefield(&engine, p0, mountain());

    for m in &mountains[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *m })
            .unwrap();
    }
    activate(&mut engine, p0, general_s_kabuto(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    // Combat: 1/1 Elves blocked by 2/2 Gray Ogre takes 0 combat damage and survives.
    let _ = attack_and_collect_blocks(&mut engine, elves, p1);
    legends_kit::block(&mut engine, &[(ogre, elves)]);
    legends_kit::through_combat(&mut engine);
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
    assert_eq!(engine.state().object(elves).unwrap().damage, 0);

    // Second main: untargeted Volcanic Spray deals 1 noncombat damage, killing 1/1 Elves.
    for m in &mountains[2..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *m })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, volcanic_spray());
    pass_until(&mut engine, stack_is_empty);
    assert!(
        in_graveyard(&engine, p0, llanowar_elves()).is_some(),
        "Kabuto prevents only combat damage, not Volcanic Spray's noncombat damage"
    );
}
