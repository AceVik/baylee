#[allow(clippy::wildcard_imports)]
use super::*;

fn suncrusher() -> CardIndex {
    card_index("4e81ead0-df8b-4d9d-b1cb-d1d9dc503d4c")
}

#[test]
fn suncrusher_sunbursts_destroys_creature_and_bounces_itself_to_hand() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                plains(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .hand(0, &[suncrusher()])
        .battlefield(1, &[earth_elemental()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, suncrusher());
    pass_until(&mut engine, stack_is_empty);

    let crusher = on_battlefield(&engine, p0, suncrusher()).unwrap();
    assert_eq!(counters_on(&engine, crusher, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, crusher), (5, 5));

    // Next turn: {4}, {T}, remove +1/+1 -> destroy target creature; {2}, remove +1/+1 -> bounce self.
    assert!(walk_to_own_main(&mut engine, p0));
    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    let mut mana_lands = all_on_battlefield(&engine, p0, island());
    for _ in 0..4 {
        let l = mana_lands.pop().unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: l })
            .unwrap();
    }
    activate(&mut engine, p0, suncrusher(), 0);
    let _ = aim_at(&mut engine, p0, elemental);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, earth_elemental()).is_some());
    assert_eq!(counters_on(&engine, crusher, CounterKind::P1P1), 1);

    for _ in 0..2 {
        let l = mana_lands.pop().unwrap();
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: l })
            .unwrap();
    }
    activate(&mut engine, p0, suncrusher(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, suncrusher()).is_none());
    assert!(in_hand(&engine, p0, suncrusher()).is_some());
}
