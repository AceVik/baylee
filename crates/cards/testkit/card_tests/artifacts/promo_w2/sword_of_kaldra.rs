#[allow(clippy::wildcard_imports)]
use super::*;

fn sword_of_kaldra() -> CardIndex {
    card_index("35f63c60-b0a1-459d-bf51-a8549fb06930")
}

#[test]
fn sword_of_kaldra_grants_plus_five_plus_five_and_exiles_damaged_creature() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                sword_of_kaldra(),
                llanowar_elves(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[darksteel_gargoyle()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sword = on_battlefield(&engine, p0, sword_of_kaldra()).unwrap();
    let sword_chars = engine.state().object(sword).unwrap().characteristics();
    assert!(sword_chars.supertypes.contains(SupertypeSet::LEGENDARY));
    assert!(sword_chars.types.contains(TypeSet::ARTIFACT));

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let gargoyle = on_battlefield(&engine, p1, darksteel_gargoyle()).unwrap();

    tap_mana_where(&mut engine, p0, |id| id != elves);
    activate(&mut engine, p0, sword_of_kaldra(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, elves), (6, 6));

    let blocks = attack_and_collect_blocks(&mut engine, elves, p1);
    assert!(legends_kit::may_block(&blocks, gargoyle, elves));
    legends_kit::block(&mut engine, &[(gargoyle, elves)]);
    legends_kit::through_combat(&mut engine);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, darksteel_gargoyle()).is_none());
    assert!(in_graveyard(&engine, p1, darksteel_gargoyle()).is_none());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p1))
            .contains(&gargoyle),
        "Sword of Kaldra exiles the indestructible creature dealt combat damage"
    );
    assert_eq!(pt(&engine, elves), (6, 6));
}

#[test]
fn sword_of_kaldra_moves_bonus_when_re_equipped() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                sword_of_kaldra(),
                llanowar_elves(),
                gray_ogre(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let forests = all_on_battlefield(&engine, p0, forest());

    for land in &forests[..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, sword_of_kaldra(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (6, 6));
    assert_eq!(pt(&engine, ogre), (2, 2));

    for land in &forests[4..] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, sword_of_kaldra(), 0);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (1, 1));
    assert_eq!(pt(&engine, ogre), (7, 7));
}
