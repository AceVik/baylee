//! `cards/sets/2014/src/jou/ajani_mentor_of_heroes.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

fn ajani_mentor_of_heroes() -> CardIndex {
    card_index("a612bd38-069f-4bdc-9aa6-c172435e3841")
}

#[test]
fn ajani_mentor_of_heroes_distributes_counters_digs_top_four_and_gains_100() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(7_020, forest())
        .battlefield(
            0,
            &[ajani_mentor_of_heroes(), llanowar_elves(), gray_ogre()],
        )
        .hand(0, &[rancor()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ajani = on_battlefield(&engine, p0, ajani_mentor_of_heroes()).expect("Ajani deployed");
    let elves = on_battlefield(&engine, p0, llanowar_elves()).expect("elves deployed");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("ogre deployed");

    // +1 (first): distribute three +1/+1 counters among 1..=3 creatures you control.
    activate(&mut engine, p0, ajani_mentor_of_heroes(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![elves, ogre],
                players: vec![],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, ajani, CounterKind::Loyalty), 5);
    assert_eq!(counters_on(&engine, elves, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&engine, ogre, CounterKind::P1P1), 1);

    // +1 (second): look at top 4, pick Aura/creature/planeswalker into hand, bottom rest.
    cross_into_the_next_own_main(&mut engine, p0);
    let aura = hand_to_library_top(&mut engine, p0, rancor());
    activate(&mut engine, p0, ajani_mentor_of_heroes(), 1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!("stopped on ChooseCards")
    };
    assert_eq!(options, vec![aura]);
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![aura],
            },
        )
        .unwrap();
    let Pending::Arrange { cards, .. } = engine.pending().clone() else {
        panic!(
            "expected Arrange for bottoming rest, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(cards.len(), 3);
    engine
        .apply(p0, PlayerAction::Arrange { piles: vec![cards] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, rancor()).is_some());

    // -8: gain 100 life.
    cross_into_the_next_own_main(&mut engine, p0);
    add_loyalty(&mut engine, p0, ajani, 2);
    let life_before = engine.state().players[0].life;
    activate(&mut engine, p0, ajani_mentor_of_heroes(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().players[0].life, life_before + 100);
}
