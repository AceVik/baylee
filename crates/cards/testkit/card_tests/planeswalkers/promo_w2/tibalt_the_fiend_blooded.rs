//! `cards/sets/2012/src/avr/tibalt_the_fiend_blooded.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn tibalt_the_fiend_blooded() -> CardIndex {
    card_index("ee9c57c6-41ef-4328-8417-e5a433eadf17")
}

#[test]
fn tibalt_loots_randomly_burns_by_hand_size_and_insurrects_all_creatures() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_330, forest())
        .battlefield(0, &[tibalt_the_fiend_blooded()])
        .battlefield(1, &[serra_angel(), gray_ogre()])
        .hand(1, &[plains(), island()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tibalt = on_battlefield(&engine, p0, tibalt_the_fiend_blooded()).expect("Tibalt deployed");

    // +1 draws 1 and discards 1 at random.
    let lib_before = library_size(&engine, p0);
    let gy_before = engine.state().zones.list(ZoneLocation::Graveyard(p0)).len();
    activate(&mut engine, p0, tibalt_the_fiend_blooded(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, tibalt, CounterKind::Loyalty), 3);
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(p0)).len(),
        gy_before + 1
    );

    // -4 deals damage equal to target player's hand size (2 + 1 draw on turn 2 = 3).
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, tibalt, 2);
    activate(&mut engine, p0, tibalt_the_fiend_blooded(), 1);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[1].life, 17);

    // -6 gains control of all creatures until end of turn, untaps them, and grants haste.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, tibalt, 6);
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("angel on p1 side");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre on p1 side");
    engine.dev_state_mut(p0).unwrap().set_tapped(angel, true);
    engine.refresh_offer();

    activate(&mut engine, p0, tibalt_the_fiend_blooded(), 2);
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, serra_angel()).is_some());
    assert!(on_battlefield(&engine, p0, gray_ogre()).is_some());
    assert!(!is_tapped(&engine, angel));
    assert!(keywords(&engine, ogre).contains(KeywordSet::HASTE));

    reach_their_main_phase(&mut engine, p1);
    assert!(on_battlefield(&engine, p1, serra_angel()).is_some());
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());
    assert!(!keywords(&engine, ogre).contains(KeywordSet::HASTE));
}
