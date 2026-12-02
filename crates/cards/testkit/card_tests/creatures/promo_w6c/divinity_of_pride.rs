//! `cards/sets/2008/src/eve/divinity_of_pride.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn divinity_of_pride() -> CardIndex {
    card_index("2c91c236-34d7-4454-a55a-784db7f68bde")
}

#[test]
fn divinity_of_pride_flies_lifelinks_and_grows_at_twenty_five_life() {
    let mut e = lk::game(SEED, &[divinity_of_pride()], &[], &[], &[]);
    let div = lk::obj(&e, lk::P0, divinity_of_pride());
    assert!(keywords(&e, div).contains(KeywordSet::FLYING));
    assert!(keywords(&e, div).contains(KeywordSet::LIFELINK));
    assert_eq!(pt(&e, div), (4, 4));

    let _ = lk::attack(&mut e, &[div]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 24);
    assert_eq!(pt(&e, div), (4, 4), "still below 25 life");

    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    let _ = lk::attack(&mut e, &[div]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 28);
    assert_eq!(pt(&e, div), (8, 8), "+4/+4 active at 25+ life");
}
