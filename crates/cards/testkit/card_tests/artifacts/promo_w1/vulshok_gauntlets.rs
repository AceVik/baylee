#[allow(clippy::wildcard_imports)]
use super::*;

fn vulshok_gauntlets() -> CardIndex {
    card_index("e8b1672c-e5b1-41e7-9f34-c822f1587369")
}

#[test]
fn vulshok_gauntlets_pumps_four_two_and_prevents_untapping_while_equipped() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                vulshok_gauntlets(),
                llanowar_elves(),
                ornithopter(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();

    tap_mana_where(&mut engine, p0, |id| id != elves);
    activate(&mut engine, p0, vulshok_gauntlets(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (5, 3));

    let _ = attack_and_collect_blocks(&mut engine, elves, p1);
    legends_kit::block(&mut engine, &[]);
    legends_kit::through_combat(&mut engine);
    assert_eq!(legends_kit::life(&engine, p1), 15);
    assert!(is_tapped(&engine, elves));

    // Next own untap step: equipped creature stays tapped.
    assert!(walk_to_own_main(&mut engine, p0));
    assert!(
        is_tapped(&engine, elves),
        "equipped creature does not untap"
    );

    // Move Gauntlets to Ornithopter -> Elves returns to 1/1, Ornithopter gets +4/+2 -> 4/4.
    tap_mana_where(&mut engine, p0, |id| id != elves);
    activate(&mut engine, p0, vulshok_gauntlets(), 0);
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (1, 1));
    assert_eq!(pt(&engine, thopter), (4, 4));

    // Once unequipped, Llanowar Elves untaps during the next untap step.
    next_own_main(&mut engine, p0);
    assert!(!is_tapped(&engine, elves));
}
