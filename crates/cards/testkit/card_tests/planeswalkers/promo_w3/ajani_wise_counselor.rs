//! `crates/cards/sets/2018/src/m19/ajani_wise_counselor.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("341f198b-beb6-4a44-af91-a64a5989c865")
}

#[test]
fn ajani_wise_counselor_all_three_abilities() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves(), gray_ogre()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::White, 5);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);

    let ajani = on_battlefield(&engine, p0, card()).expect("Ajani enters");
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 7);

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elf), (3, 3));
    assert_eq!(pt(&engine, ogre), (4, 4));

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, ajani, 5);
    activate(&mut engine, p0, card(), 2);
    target_objects(&mut engine, p0, &[elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elf, CounterKind::P1P1), 22);
    assert_eq!(pt(&engine, elf), (23, 23));
}
