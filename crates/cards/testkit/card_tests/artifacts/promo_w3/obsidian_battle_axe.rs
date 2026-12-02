#[allow(clippy::wildcard_imports)]
use super::*;

fn obsidian_battle_axe() -> CardIndex {
    card_index("e015ea73-8260-4dd7-9531-7d5cbff9a1e7")
}

fn elvish_warrior() -> CardIndex {
    card_index("da587161-da7e-48ae-8af6-7f02ee71afd8")
}

#[test]
fn obsidian_battle_axe_auto_attaches_to_entering_warrior_and_grants_haste() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                obsidian_battle_axe(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[elvish_warrior()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let axe = on_battlefield(&engine, p0, obsidian_battle_axe()).unwrap();
    assert!(types(&engine, axe).contains(TypeSet::KINDRED));

    let forests = all_on_battlefield(&engine, p0, forest());
    for land in &forests[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, elvish_warrior());
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::YesNo { player, .. } if *player == p0),
    );
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let warrior = on_battlefield(&engine, p0, elvish_warrior()).unwrap();
    assert_eq!(pt(&engine, warrior), (4, 4));
    assert!(keywords(&engine, warrior).contains(KeywordSet::HASTE));

    // Attacks the same turn thanks to Haste (+2/+1 -> 4 damage).
    let _ = attack_and_collect_blocks(&mut engine, warrior, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 16);
}
