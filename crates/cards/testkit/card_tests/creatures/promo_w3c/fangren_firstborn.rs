//! Fangren Firstborn — {1}{G}{G}{G} — Creature — Beast (4/2)
//! "Whenever this creature attacks, put a +1/+1 counter on each attacking creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn fangren_firstborn() -> CardIndex {
    card_index("2affbe3f-5292-43d9-a08c-23bf44629cc9")
}

#[test]
fn fangren_firstborn_puts_a_counter_on_each_attacking_creature_only() {
    let mut e = lk::game(
        10,
        &[fangren_firstborn(), grizzly_bears(), savannah_lions()],
        &[scathe_zombies()],
        &[],
        &[],
    );
    let fangren = lk::obj(&e, lk::P0, fangren_firstborn());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    let lions = lk::obj(&e, lk::P0, savannah_lions());
    let zombies = lk::obj(&e, lk::P1, scathe_zombies());

    let _blocks = lk::attack(&mut e, &[fangren, bears]);
    assert_eq!(counters_on(&e, fangren, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&e, lions, CounterKind::P1P1), 0);
    assert_eq!(counters_on(&e, zombies, CounterKind::P1P1), 0);

    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 12);
    assert_eq!(pt(&e, fangren), (5, 3));
    assert_eq!(pt(&e, bears), (3, 3));
}
