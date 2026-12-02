//! `crates/cards/sets/2017/src/aer/ajani_valiant_protector.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("542423cb-fbfb-4a2f-9f6d-87b273a95e96")
}

#[test]
fn ajani_valiant_protector_all_three_abilities() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves()])
        .hand(0, &[card(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Green, 3);
    float_mana(&mut engine, p0, ManaColor::White, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let ajani = on_battlefield(&engine, p0, card()).expect("Ajani enters");
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elf, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 6);

    cross_into_the_next_own_main(&mut engine, p0);
    let ogre = hand_to_library_top(&mut engine, p0, gray_ogre());
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(ogre).expect("ogre").zone, Zone::Hand);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, ajani, 5);
    activate(&mut engine, p0, card(), 2);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elf, CounterKind::P1P1), 22);
    assert!(keywords(&engine, elf).contains(KeywordSet::TRAMPLE));
}
