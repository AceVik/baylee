//! `crates/cards/sets/2018/src/gs1/mu_yanling.rs`, played.
#[allow(clippy::wildcard_imports)]
use super::*;

fn card() -> CardIndex {
    card_index("34e1477a-c0fb-4364-bb93-04a85c0c2517")
}

#[test]
fn mu_yanling_all_three_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[gray_ogre()])
        .battlefield(1, &[serra_angel()])
        .hand(0, &[card()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    float_mana(&mut engine, p0, ManaColor::Blue, 6);
    cast_with_floating(&mut engine, p0, card());
    pass_until(&mut engine, stack_is_empty);
    let yanling = on_battlefield(&engine, p0, card()).expect("Mu Yanling enters");

    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre");
    activate(&mut engine, p0, card(), 0);
    target_objects(&mut engine, p0, &[ogre]);
    pass_until(&mut engine, stack_is_empty);
    assert!(keywords(&engine, ogre).contains(KeywordSet::UNBLOCKABLE));

    cross_into_the_next_own_main(&mut engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    activate(&mut engine, p0, card(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before + 2
    );

    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, yanling, 6);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("opp angel");
    let turn_before = engine.state().turn.number;
    activate(&mut engine, p0, card(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert!(is_tapped(&engine, angel));

    cross_into_the_next_own_main(&mut engine, p0);
    assert_eq!(engine.state().turn.number, turn_before + 1);
}
