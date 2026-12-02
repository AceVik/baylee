//! `cards/sets/2013/src/ths/elspeth_sun_s_champion.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn elspeth_sun_s_champion() -> CardIndex {
    card_index("05e6b243-48a6-4a42-bc5f-413441de9c33")
}

#[test]
fn elspeth_sun_s_champion_makes_three_soldiers_wraths_big_creatures_and_pumps_via_emblem() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_070, forest())
        .battlefield(0, &[elspeth_sun_s_champion()])
        .battlefield(1, &[serra_angel(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let elspeth = on_battlefield(&engine, p0, elspeth_sun_s_champion()).expect("Elspeth deployed");

    // +1 creates three 1/1 white Soldier tokens.
    activate(&mut engine, p0, elspeth_sun_s_champion(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elspeth, CounterKind::Loyalty), 5);
    let soldiers = tokens_of(&engine, p0);
    assert_eq!(soldiers.len(), 3);
    assert_eq!(pt(&engine, soldiers[0]), (1, 1));

    // -3 destroys all creatures with power 4 or greater (4/4 Serra Angel dies; 2/2 Ogre lives).
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, elspeth_sun_s_champion(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, elspeth, CounterKind::Loyalty), 2);
    assert!(in_graveyard(&engine, p1, serra_angel()).is_some());
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());
    assert_eq!(tokens_of(&engine, p0).len(), 3);

    // -7 emblem gives creatures you control +2/+2 and flying.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, elspeth, 5);
    activate(&mut engine, p0, elspeth_sun_s_champion(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, soldiers[0]), (3, 3));
    assert!(keywords(&engine, soldiers[0]).contains(KeywordSet::FLYING));
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre still there");
    assert_eq!(pt(&engine, ogre), (2, 2));
    assert!(!keywords(&engine, ogre).contains(KeywordSet::FLYING));
}
