//! `crates/cards/sets/2019/src/eld/oko_the_trickster.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("f4bf8bd1-71b0-4eb1-976c-54677238b2a6")
}

#[test]
fn oko_the_trickster_counters_copy_prevention_and_ultimate() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[serra_angel(), gray_ogre()])
        .hand(0, &[card(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Green, 3);
    float_mana(&mut engine, p0, ManaColor::Blue, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let oko = on_battlefield(&engine, p0, card()).expect("Oko enters");

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ogre, CounterKind::P1P1), 2);
    assert_eq!(pt(&engine, ogre), (4, 4));

    // 0 becomes a copy of Serra Angel until end of turn and prevents all damage dealt to Oko.
    cross_into_the_next_own_main(&mut engine, p0);
    let angel = on_battlefield(&engine, p0, serra_angel()).expect("angel");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert!(types(&engine, oko).contains(TypeSet::CREATURE));
    assert_eq!(pt(&engine, oko), (4, 4));
    assert!(keywords(&engine, oko).contains(KeywordSet::FLYING));

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    target_objects(&mut engine, p0, &[oko]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(oko).unwrap().damage, 0);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, oko, 2);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, angel), (10, 10));
    assert_eq!(pt(&engine, ogre), (12, 12));
    assert!(keywords(&engine, angel).contains(KeywordSet::TRAMPLE));
}
