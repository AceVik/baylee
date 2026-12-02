//! `crates/cards/sets/2018/src/prix/huatli_radiant_champion.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("5ab5b82a-83e1-44d7-b8c3-9cd7accc1ca4")
}

#[test]
fn huatli_radiant_champion_all_three_abilities() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves(), gray_ogre()])
        .hand(0, &[card(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Green, 2);
    float_mana(&mut engine, p0, ManaColor::White, 2);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let huatli = on_battlefield(&engine, p0, card()).expect("Huatli enters");
    assert_eq!(counters_on(&engine, huatli, CounterKind::Loyalty), 3);

    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, huatli, CounterKind::Loyalty), 6);

    cross_into_the_next_own_main(&mut engine, p0);
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, ogre), (4, 4));

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, huatli, 3);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    float_mana(&mut engine, p0, ManaColor::Green, 1);
    cast_with_floating(&mut engine, p0, llanowar_elves());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before
    );
}
