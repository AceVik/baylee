//! `dci/tormented_soul.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn tormented_soul() -> CardIndex {
    card_index("ee334bd7-d344-4684-85c8-d0464bbaf2b4")
}

/// Tormented Soul can neither be blocked nor block.
#[test]
fn tormented_soul_cannot_be_blocked_and_cannot_block() {
    let mut e = lk::game(
        SEED,
        &[tormented_soul()],
        &[grizzly_bears(), air_elemental()],
        &[],
        &[],
    );
    let soul = lk::obj(&e, lk::P0, tormented_soul());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    let elemental = lk::obj(&e, lk::P1, air_elemental());

    let offer = lk::attack(&mut e, &[soul]);
    assert!(!lk::may_block(&offer, bear, soul));
    assert!(!lk::may_block(&offer, elemental, soul));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 19);

    // On P1's turn, Tormented Soul cannot block P1's Grizzly Bears.
    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[bear]);
    assert!(!lk::may_block(&offer, soul, bear));
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 18);
}
