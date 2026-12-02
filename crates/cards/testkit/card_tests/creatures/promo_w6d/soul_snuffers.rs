//! Behavioral tests for Soul Snuffers.

#[allow(clippy::wildcard_imports)]
use super::*;

fn soul_snuffers() -> CardIndex {
    card_index("cdd227fc-0809-45d6-bed0-e85c0c0b6c94")
}

#[test]
fn soul_snuffers_puts_minus_counter_on_every_creature_including_self() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[gray_ogre(), swamp(), swamp(), swamp(), swamp()])
        .battlefield(1, &[llanowar_elves(), earth_elemental()])
        .hand(0, &[soul_snuffers()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre on board");
    let elem = on_battlefield(&engine, p1, earth_elemental()).expect("elemental on board");

    cast_from_hand(&mut engine, p0, soul_snuffers());
    pass_until(&mut engine, stack_is_empty);

    let snuffers = on_battlefield(&engine, p0, soul_snuffers()).expect("snuffers on board");
    assert_eq!(counters_on(&engine, snuffers, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, snuffers), (2, 2));
    assert_eq!(counters_on(&engine, ogre, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, ogre), (1, 1));
    assert_eq!(counters_on(&engine, elem, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, elem), (3, 4));
    assert!(on_battlefield(&engine, p1, llanowar_elves()).is_none());
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
}
