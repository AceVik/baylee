//! `crates/cards/sets/2019/src/m20/mu_yanling_celestial_wind.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("5f39accf-62fd-407a-a147-781210569d33")
}

#[test]
fn mu_yanling_celestial_wind_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[serra_angel(), gray_ogre()])
        .battlefield(1, &[earth_elemental(), llanowar_elves()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Blue, 6);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let yanling = on_battlefield(&engine, p0, card()).expect("Mu Yanling enters");

    let elem = on_battlefield(&engine, p1, earth_elemental()).expect("opp elem");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[elem]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, elem), (-1, 5));

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(pt(&engine, elem), (4, 5));
    let opp_elf = on_battlefield(&engine, p1, llanowar_elves()).expect("opp elf");
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[elem, opp_elf]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(elem).unwrap().zone, Zone::Hand);
    assert_eq!(engine.state().object(opp_elf).unwrap().zone, Zone::Hand);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, yanling, 4);
    let angel = on_battlefield(&engine, p0, serra_angel()).expect("my angel");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("my ogre");
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, angel), (9, 9));
    assert_eq!(pt(&engine, ogre), (2, 2));
}
