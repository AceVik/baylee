#[allow(clippy::wildcard_imports)]
use super::*;

fn flayer_husk() -> CardIndex {
    card_index("5cfdfcac-57fb-4507-a97a-cccbac2d1327")
}

#[test]
fn flayer_husk_living_weapon_creates_one_one_germ_and_re_equips_for_two() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), llanowar_elves()])
        .hand(0, &[flayer_husk()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let forests = all_on_battlefield(&engine, p0, forest());
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();

    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: forests[0] })
        .unwrap();
    cast_with_floating(&mut engine, p0, flayer_husk());
    pass_until(&mut engine, stack_is_empty);

    let germs = tokens_of(&engine, p0);
    assert_eq!(germs.len(), 1);
    assert_eq!(pt(&engine, germs[0]), (1, 1));

    // Equip {2} onto Llanowar Elves -> Elves becomes 2/2 and 0/0 Germ dies immediately.
    for land in &forests[1..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    activate(&mut engine, p0, flayer_husk(), 1);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);

    assert!(tokens_of(&engine, p0).is_empty());
    assert_eq!(pt(&engine, elves), (2, 2));

    let _ = attack_and_collect_blocks(&mut engine, elves, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 18);
}
