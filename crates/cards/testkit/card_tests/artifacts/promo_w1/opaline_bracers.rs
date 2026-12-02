#[allow(clippy::wildcard_imports)]
use super::*;

fn opaline_bracers() -> CardIndex {
    card_index("a4d6cb66-698d-4b76-b922-f799ad9d8805")
}

#[test]
fn opaline_bracers_sunbursts_and_pumps_equipped_creature_by_charge_counters() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                island(),
                mountain(),
                mountain(),
                forest(),
                forest(),
                llanowar_elves(),
                ornithopter(),
            ],
        )
        .hand(0, &[opaline_bracers()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast with W+U+R+R -> 3 distinct colors -> 3 charge counters (keep 2 Forests untapped).
    for card in [plains(), island()] {
        let land = on_battlefield(&engine, p0, card).unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    for land in all_on_battlefield(&engine, p0, mountain()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, opaline_bracers());
    pass_until(&mut engine, stack_is_empty);

    let bracers = on_battlefield(&engine, p0, opaline_bracers()).unwrap();
    assert_eq!(counters_on(&engine, bracers, CounterKind::Charge), 3);

    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let thopter = on_battlefield(&engine, p0, ornithopter()).unwrap();
    assert_eq!(pt(&engine, elves), (1, 1));

    // Equip to Llanowar Elves -> 4/4.
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, opaline_bracers(), 0);
    let _ = aim_at(&mut engine, p0, elves);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (4, 4));
    assert_eq!(pt(&engine, thopter), (0, 2));

    // Next turn: re-equip to Ornithopter -> Elves reverts to 1/1, Ornithopter becomes 3/5.
    assert!(walk_to_own_main(&mut engine, p0));
    for f in all_on_battlefield(&engine, p0, forest()) {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: f })
            .unwrap();
    }
    activate(&mut engine, p0, opaline_bracers(), 0);
    let _ = aim_at(&mut engine, p0, thopter);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elves), (1, 1));
    assert_eq!(pt(&engine, thopter), (3, 5));
}
