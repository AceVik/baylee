//! `crates/cards/sets/2017/src/akh/liliana_death_wielder.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("e1b6cc44-41b6-43d0-9fe9-722cebb1c47b")
}

#[test]
fn liliana_death_wielder_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card(), gray_ogre(), llanowar_elves()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let gy_ogre = hand_to_graveyard(&mut engine, p0, gray_ogre());
    let gy_elf = hand_to_graveyard(&mut engine, p0, llanowar_elves());
    float_mana(&mut engine, p0, ManaColor::Black, 7);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let liliana = on_battlefield(&engine, p0, card()).expect("Liliana enters");

    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, angel, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, angel), (3, 3));

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    target_objects(&mut engine, p0, &[angel]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().object(angel).unwrap().zone, Zone::Graveyard);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, liliana, 6);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().object(gy_ogre).unwrap().zone,
        Zone::Battlefield
    );
    assert_eq!(
        engine.state().object(gy_elf).unwrap().zone,
        Zone::Battlefield
    );
}
