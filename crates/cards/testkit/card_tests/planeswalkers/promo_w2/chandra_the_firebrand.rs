//! `cards/sets/2011/src/m12/chandra_the_firebrand.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn chandra_the_firebrand() -> CardIndex {
    card_index("536c1112-694f-42f8-a7b1-604389e54a95")
}

#[test]
fn chandra_the_firebrand_pings_copies_next_spell_and_hits_six_targets() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(7_030, forest())
        .battlefield(0, &[chandra_the_firebrand()])
        .battlefield(1, &[gray_ogre(), serra_angel()])
        .hand(0, &[lightning_bolt(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let chandra = on_battlefield(&engine, p0, chandra_the_firebrand()).expect("Chandra deployed");
    let ogre = on_battlefield(&engine, p1, gray_ogre()).expect("ogre deployed");
    let angel = on_battlefield(&engine, p1, serra_angel()).expect("angel deployed");

    // +1 deals 1 damage to any target.
    activate(&mut engine, p0, chandra_the_firebrand(), 0);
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
    assert_eq!(counters_on(&engine, chandra, CounterKind::Loyalty), 4);
    assert_eq!(engine.state().players[1].life, 19);

    // -2 copies the next instant/sorcery spell cast this turn and lets you retarget the copy.
    cross_into_the_next_own_main(&mut engine, p0);
    activate(&mut engine, p0, chandra_the_firebrand(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, chandra, CounterKind::Loyalty), 2);

    float_mana(&mut engine, p0, ManaColor::Red, 2);
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
    assert_eq!(engine.state().players[1].life, 16);

    // Second instant/sorcery in the same turn is not copied.
    cast_from_hand(&mut engine, p0, lightning_bolt());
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
    assert_eq!(engine.state().players[1].life, 13);

    // -6 deals 6 damage to each of up to six targets.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, chandra, 4);
    activate(&mut engine, p0, chandra_the_firebrand(), 2);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![angel],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, serra_angel()).is_some());
    assert_eq!(engine.state().players[1].life, 7);
}
