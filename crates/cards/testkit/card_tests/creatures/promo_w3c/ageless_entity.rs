//! Ageless Entity — {3}{G}{G} — Creature — Elemental (4/4)
//! "Whenever you gain life, put that many +1/+1 counters on this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn ageless_entity() -> CardIndex {
    card_index("2a93236d-f182-4826-8112-4048bb3cbaf9")
}

fn stream_of_life() -> CardIndex {
    card_index("9eb2912d-2130-49f2-9529-b58fa5a97a15")
}

#[test]
fn ageless_entity_gains_counters_equal_to_life_you_gain_but_not_opponent_life() {
    let mut e = lk::game(
        1,
        &[ageless_entity()],
        &[],
        &[stream_of_life(), stream_of_life()],
        &[],
    );
    let entity = lk::obj(&e, lk::P0, ageless_entity());
    assert_eq!(pt(&e, entity), (4, 4));
    assert_eq!(counters_on(&e, entity, CounterKind::P1P1), 0);

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    lk::announce(&mut e, lk::P0, stream_of_life(), 0, 3, &[], &[lk::P0]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 23);
    assert_eq!(counters_on(&e, entity, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, entity), (7, 7));

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 3)]);
    lk::announce(&mut e, lk::P0, stream_of_life(), 0, 2, &[], &[lk::P1]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 22);
    assert_eq!(counters_on(&e, entity, CounterKind::P1P1), 3);
}
