//! `crates/cards/sets/2016/src/ogw/nissa_voice_of_zendikar.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("b0f36bf7-bdde-4576-9eca-ec02d41326ab")
}

#[test]
fn nissa_voice_of_zendikar_all_three_abilities() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[llanowar_elves(), forest(), forest()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Green, 3);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let nissa = on_battlefield(&engine, p0, card()).expect("Nissa enters");

    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    let plants = tokens_of(&engine, p0);
    assert_eq!(plants.len(), 1);
    assert_eq!(pt(&engine, plants[0]), (0, 1));

    cross_into_the_next_own_main(&mut engine, p0);
    let elf = on_battlefield(&engine, p0, llanowar_elves()).expect("elf");
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elf, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&engine, plants[0], CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, plants[0]), (1, 2));

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, nissa, 5);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, 22);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 2
    );
}
