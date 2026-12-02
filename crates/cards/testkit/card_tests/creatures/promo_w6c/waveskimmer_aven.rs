//! `cards/sets/2008/src/ala/waveskimmer_aven.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn waveskimmer_aven() -> CardIndex {
    card_index("113d6c3c-3492-47aa-81d1-359d852d8d0a")
}

#[test]
fn waveskimmer_aven_flies_over_ground_and_exalts_alone() {
    let mut e = lk::game(SEED, &[waveskimmer_aven()], &[grizzly_bears()], &[], &[]);
    let aven = lk::obj(&e, lk::P0, waveskimmer_aven());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, aven).contains(KeywordSet::FLYING));

    let offer = lk::attack(&mut e, &[aven]);
    assert!(!lk::may_block(&offer, bear, aven));
    assert_eq!(pt(&e, aven), (3, 5));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 17);
}
