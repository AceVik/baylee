//! `crates/cards/sets/2017/src/xln/jace_ingenious_mind_mage.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("fe0fcb4e-92fd-4e64-99d1-043092ea21e3")
}

#[test]
fn jace_ingenious_mind_mage_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves(), gray_ogre()])
        .battlefield(1, &[serra_angel(), llanowar_elves()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Blue, 6);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let jace = on_battlefield(&engine, p0, card()).expect("Jace enters");

    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 1
    );

    cross_into_the_next_own_main(&mut engine, p0);
    let my_elf = on_battlefield(&engine, p0, llanowar_elves()).expect("my elf");
    let my_ogre = on_battlefield(&engine, p0, gray_ogre()).expect("my ogre");
    engine.dev_state_mut(p0).unwrap().set_tapped(my_elf, true);
    engine.dev_state_mut(p0).unwrap().set_tapped(my_ogre, true);
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, my_elf));
    assert!(!is_tapped(&engine, my_ogre));

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, jace, 2);
    let opp_angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    let opp_elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf");
    activate(&mut engine, p0, card(), 2);
    target_objects(&mut engine, p0, &[opp_angel, opp_elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(opp_angel).unwrap().controller, p0);
    assert_eq!(engine.state().object(opp_elf).unwrap().controller, p0);
}
