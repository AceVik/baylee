//! `crates/cards/sets/2019/src/eld/garruk_cursed_huntsman.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("e0cef79c-ad47-4cbc-9d73-a913e487ccb7")
}

#[test]
fn garruk_cursed_huntsman_wolves_destroy_and_emblem() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Black, 3);
    float_mana(&mut engine, p0, ManaColor::Green, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let garruk = on_battlefield(&engine, p0, card()).expect("Garruk enters");
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    let wolves = tokens_of(&engine, p0);
    assert_eq!(wolves.len(), 2);
    assert_eq!(pt(&engine, wolves[0]), (2, 2));
    assert_eq!(counters_on(&engine, garruk, CounterKind::Loyalty), 5);

    // Killing a Wolf triggers its death ability, adding a loyalty counter to Garruk.
    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    target_objects(&mut engine, p0, &[wolves[0]]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, garruk, CounterKind::Loyalty), 6);

    cross_into_the_next_own_main(&mut engine, p0);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Graveyard);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, garruk, 3);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    assert_eq!(pt(&engine, elf), (4, 4));
    assert!(keywords(&engine, elf).contains(KeywordSet::TRAMPLE));
}
