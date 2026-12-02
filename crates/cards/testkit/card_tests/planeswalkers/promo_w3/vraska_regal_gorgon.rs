//! `crates/cards/sets/2018/src/grn/vraska_regal_gorgon.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("7616e834-4852-40c8-9de6-d89f96119f12")
}

#[test]
fn vraska_regal_gorgon_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card(), gray_ogre(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let _ = hand_to_graveyard(&mut engine, p0, gray_ogre());
    let _ = hand_to_graveyard(&mut engine, p0, llanowar_elves());

    float_mana(&mut engine, p0, ManaColor::Black, 4);
    float_mana(&mut engine, p0, ManaColor::Green, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let vraska = on_battlefield(&engine, p0, card()).expect("Vraska enters");

    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elf, CounterKind::P1P1), 1);
    assert!(keywords(&engine, elf).contains(KeywordSet::MENACE));

    cross_into_the_next_own_main(&mut engine, p0);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Graveyard);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, vraska, 6);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elf, CounterKind::P1P1), 3);
    assert_eq!(pt(&engine, elf), (4, 4));
}
