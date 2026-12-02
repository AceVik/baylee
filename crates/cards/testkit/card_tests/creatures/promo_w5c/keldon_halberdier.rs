//! `cards/sets/2006/src/tsp/keldon_halberdier.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn keldon_halberdier() -> CardIndex {
    card_index("a1472a2d-e6f7-4d65-8bb2-4ecfae2d2764")
}

#[test]
fn keldon_halberdier_suspends_four_and_kills_blocker_with_first_strike() {
    let mut e = lk::game(SEED, &[], &[grizzly_bears()], &[keldon_halberdier()], &[]);
    let card = in_hand(&e, lk::P0, keldon_halberdier()).unwrap();
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    e.apply(lk::P0, PlayerAction::Suspend { card }).unwrap();
    assert_eq!(counters_on(&e, card, CounterKind::Time), 4);

    for _ in 0..3 {
        reach_their_main_phase(&mut e, lk::P1);
        reach_their_main_phase(&mut e, lk::P0);
    }
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);

    let halb = lk::obj(&e, lk::P0, keldon_halberdier());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, halb), (4, 1));
    assert!(keywords(&e, halb).contains(KeywordSet::FIRST_STRIKE));
    assert!(keywords(&e, halb).contains(KeywordSet::HASTE));

    let _ = lk::attack(&mut e, &[halb]);
    lk::block(&mut e, &[(bear, halb)]);
    lk::through_combat(&mut e);
    assert!(on_battlefield(&e, lk::P0, keldon_halberdier()).is_some());
    assert!(in_graveyard(&e, lk::P1, grizzly_bears()).is_some());
}
