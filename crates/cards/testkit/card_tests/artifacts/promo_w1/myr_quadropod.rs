#[allow(clippy::wildcard_imports)]
use super::*;

fn myr_quadropod() -> CardIndex {
    card_index("f53732d3-d317-4042-a0ad-1a99c7ffc94f")
}

#[test]
fn myr_quadropod_switches_power_and_toughness_until_end_of_turn() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                myr_quadropod(),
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

    let myr = on_battlefield(&engine, p0, myr_quadropod()).unwrap();
    assert_eq!(pt(&engine, myr), (1, 4));

    let forests = all_on_battlefield(&engine, p0, forest());
    for m in &forests[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *m })
            .unwrap();
    }
    activate(&mut engine, p0, myr_quadropod(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, myr), (4, 1));

    // Double switch in same turn restores 1/4, then switch back to 4/1 on next turn.
    for m in &forests[3..6] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *m })
            .unwrap();
    }
    activate(&mut engine, p0, myr_quadropod(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, myr), (1, 4));

    assert!(walk_to_own_main(&mut engine, p0));
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, myr_quadropod(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, myr), (4, 1));

    let _ = attack_and_collect_blocks(&mut engine, myr, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 16);

    assert!(walk_to_own_main(&mut engine, p1));
    assert_eq!(pt(&engine, myr), (1, 4), "P/T switch ends at end of turn");
}
