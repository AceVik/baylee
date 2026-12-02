//! `cards/sets/2006/src/tsp/durkwood_baloth.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn durkwood_baloth() -> CardIndex {
    card_index("1732cd31-1393-426f-a2fe-9b6b3f27136b")
}

#[test]
fn durkwood_baloth_suspends_five_and_enters_with_haste() {
    let mut e = lk::game(SEED, &[], &[], &[durkwood_baloth()], &[]);
    let card = in_hand(&e, lk::P0, durkwood_baloth()).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    e.apply(lk::P0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&e, card, CounterKind::Time), 5);

    for _ in 0..4 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
        assert_eq!(lk::zone_of(&e, card), Zone::Exile);
    }
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let baloth = lk::obj(&e, lk::P0, durkwood_baloth());
    assert_eq!(pt(&e, baloth), (5, 5));
    assert!(keywords(&e, baloth).contains(KeywordSet::HASTE));
    let _ = lk::attack(&mut e, &[baloth]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
}
