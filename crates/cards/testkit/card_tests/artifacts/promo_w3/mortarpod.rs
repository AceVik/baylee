#[allow(clippy::wildcard_imports)]
use super::*;

fn mortarpod() -> CardIndex {
    card_index("77248a76-373c-48fc-939f-aa378ab57f7c")
}

#[test]
fn mortarpod_living_weapon_fires_and_re_equips_granting_sacrifice_ping() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[forest(), forest(), forest(), forest(), gray_ogre()],
        )
        .hand(0, &[mortarpod()])
        .battlefield(1, &[llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let forests = all_on_battlefield(&engine, p0, forest());
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let ping_idx = baylee_engine::choice::granted_ability(0);

    for land in &forests[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, mortarpod());
    pass_until(&mut engine, stack_is_empty);

    let germs = tokens_of(&engine, p0);
    assert_eq!(germs.len(), 1);
    let germ = germs[0];
    assert_eq!(pt(&engine, germ), (0, 1));

    // Sacrifice Germ to deal 1 damage to P1's Llanowar Elves.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: germ,
                ability_index: ping_idx,
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(tokens_of(&engine, p0).is_empty());
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert!(on_battlefield(&engine, p0, mortarpod()).is_some());

    // Equip {2} onto Gray Ogre -> 2/3, then sacrifice Ogre to ping P1 to 19.
    for land in &forests[2..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, mortarpod(), 1);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, ogre), (2, 3));

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: ogre,
                ability_index: ping_idx,
            },
        )
        .unwrap();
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

    assert!(in_graveyard(&engine, p0, gray_ogre()).is_some());
    assert_eq!(legends_kit::life(&engine, p1), 19);
    assert!(on_battlefield(&engine, p0, mortarpod()).is_some());
}
