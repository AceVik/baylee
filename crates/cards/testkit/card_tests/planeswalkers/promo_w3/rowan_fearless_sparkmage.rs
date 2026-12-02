//! `crates/cards/sets/2019/src/eld/rowan_fearless_sparkmage.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("cd83f886-c651-4ad7-82ca-2446c60c8f94")
}

#[test]
fn rowan_fearless_sparkmage_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[gray_ogre()])
        .battlefield(1, &[serra_angel(), llanowar_elves()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Red, 5);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let rowan = on_battlefield(&engine, p0, card()).expect("Rowan enters");

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, ogre), (5, 2));
    assert!(keywords(&engine, ogre).contains(KeywordSet::FIRST_STRIKE));

    cross_into_the_next_own_main(&mut engine, p0);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().damage, 1);
    assert!(keywords(&engine, angel).contains(KeywordSet::CANT_BLOCK));

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, rowan, 5);
    let elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf");
    engine.dev_state_mut(p0).unwrap().set_tapped(angel, true);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().controller, p0);
    assert_eq!(engine.state().object(elf).unwrap().controller, p0);
    assert!(!is_tapped(&engine, angel));
    assert!(keywords(&engine, angel).contains(KeywordSet::HASTE));
}
