//! `crates/cards/sets/2017/src/akh/gideon_martial_paragon.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("4cbce730-7b70-41bd-b463-bfec46afe3b0")
}

#[test]
fn gideon_martial_paragon_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[gray_ogre()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    engine.dev_state_mut(p0).unwrap().set_tapped(ogre, true);

    float_mana(&mut engine, p0, ManaColor::White, 5);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let gideon = on_battlefield(&engine, p0, card()).expect("Gideon enters");

    activate(&mut engine, p0, card(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert!(!is_tapped(&engine, ogre));
    assert_eq!(pt(&engine, ogre), (3, 3));
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 7);

    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert!(types(&engine, gideon).contains(TypeSet::CREATURE));
    assert!(types(&engine, gideon).contains(TypeSet::PLANESWALKER));
    assert_eq!(pt(&engine, gideon), (5, 5));
    assert!(keywords(&engine, gideon).contains(KeywordSet::INDESTRUCTIBLE));

    float_mana(&mut engine, p0, ManaColor::Red, 1);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    target_objects(&mut engine, p0, &[gideon]);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, gideon, CounterKind::Loyalty), 7);

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, gideon, 3);
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, ogre), (4, 4));
    assert!(is_tapped(&engine, angel));
}
