#[allow(clippy::wildcard_imports)]
use super::*;

fn inquisitor_s_flail() -> CardIndex {
    card_index("a89ae357-b5aa-4256-beb3-a2e5e7f43200")
}

#[test]
fn inquisitors_flail_doubles_combat_damage_both_ways_and_ignores_noncombat() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                inquisitor_s_flail(),
                gray_ogre(),
                earth_elemental(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .battlefield(1, &[hill_giant(), mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let elemental = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let giant = on_battlefield(&engine, p1, hill_giant()).unwrap();
    let forests = all_on_battlefield(&engine, p0, forest());

    for land in &forests[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, inquisitor_s_flail(), 0);
    let _ = aim_at(&mut engine, p0, ogre);
    pass_until(&mut engine, stack_is_empty);

    // 2/2 equipped Ogre vs 3/3 Hill Giant: Ogre deals 4 combat damage and Giant deals 6 back -> both die.
    let _ = attack_and_collect_blocks(&mut engine, ogre, p1);
    legends_kit::block(&mut engine, &[(giant, ogre)]);
    legends_kit::through_combat(&mut engine);
    assert!(in_graveyard(&engine, p0, gray_ogre()).is_some());
    assert!(in_graveyard(&engine, p1, hill_giant()).is_some());

    // Next turn equip Earth Elemental (4/5) -> deals 8 combat damage to player; Bolt deals only 3 noncombat damage.
    next_own_main(&mut engine, p0);
    for land in &forests[2..4] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, inquisitor_s_flail(), 0);
    let _ = aim_at(&mut engine, p0, elemental);
    pass_until(&mut engine, stack_is_empty);

    let _ = attack_and_collect_blocks(&mut engine, elemental, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 12);

    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, lightning_bolt());
    let _ = aim_at(&mut engine, p1, elemental);
    pass_until(&mut engine, stack_is_empty);
    assert!(
        on_battlefield(&engine, p0, earth_elemental()).is_some(),
        "noncombat Lightning Bolt is not doubled to 6"
    );
    assert_eq!(engine.state().object(elemental).unwrap().damage, 3);
}
