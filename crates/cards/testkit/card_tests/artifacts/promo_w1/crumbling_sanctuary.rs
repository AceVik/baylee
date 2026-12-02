#[allow(clippy::wildcard_imports)]
use super::*;

fn crumbling_sanctuary() -> CardIndex {
    card_index("f9269fda-e1e6-4e10-9a64-26e8c0f38b0c")
}

#[test]
fn crumbling_sanctuary_exiles_top_of_library_instead_of_player_damage_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[crumbling_sanctuary(), gray_ogre(), mountain(), mountain()],
        )
        .hand(0, &[lightning_bolt(), lightning_bolt()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let lib_before = library_size(&engine, p1);

    // Noncombat damage to a player is replaced by exiling that many cards from their library.
    let m1 = all_on_battlefield(&engine, p0, mountain())[0];
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: m1 })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(legends_kit::life(&engine, p1), 20);
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p1)).len(), 3);
    assert_eq!(library_size(&engine, p1), lib_before - 3);

    // Damage to a creature is NOT replaced.
    let m2 = all_on_battlefield(&engine, p0, mountain())[1];
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: m2 })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p1)).len(), 3);

    // Combat damage to a player is also replaced by exiling top cards.
    let _ = attack_and_collect_blocks(&mut engine, ogre, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 20);
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p1)).len(), 5);
    assert_eq!(library_size(&engine, p1), lib_before - 5);
}
