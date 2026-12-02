//! `cards/sets/2006/src/tsp/errant_ephemeron.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn errant_ephemeron() -> CardIndex {
    card_index("c77b89ec-4514-4e62-a508-2012f38a3e15")
}

#[test]
fn errant_ephemeron_suspends_four_and_enters_flying_with_haste() {
    let mut e = lk::game(SEED, &[], &[grizzly_bears()], &[errant_ephemeron()], &[]);
    let card = in_hand(&e, lk::P0, errant_ephemeron()).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 2)]);
    e.apply(lk::P0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&e, card, CounterKind::Time), 4);

    for _ in 0..3 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
    }
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let eph = lk::obj(&e, lk::P0, errant_ephemeron());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, eph), (4, 4));
    assert!(keywords(&e, eph).contains(KeywordSet::FLYING));
    assert!(keywords(&e, eph).contains(KeywordSet::HASTE));
    let offer = lk::attack(&mut e, &[eph]);
    assert!(!lk::may_block(&offer, bear, eph));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
}
