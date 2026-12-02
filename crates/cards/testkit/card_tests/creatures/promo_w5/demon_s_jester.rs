//! `dis/demon_s_jester.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn demon_s_jester() -> CardIndex {
    card_index("da67c329-ca12-45fc-a9cd-8fb6f27501a9")
}

/// 2/2 Flying; Hellbent gives it +2/+1 (4/3) only while you have no cards in hand.
#[test]
fn demon_s_jester_flies_and_gets_hellbent_bonus_at_zero_hand() {
    let mut e = lk::game(
        SEED,
        &[demon_s_jester()],
        &[grizzly_bears()],
        &[forest()],
        &[],
    );
    let jester = lk::obj(&e, lk::P0, demon_s_jester());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert!(keywords(&e, jester).contains(KeywordSet::FLYING));
    assert_eq!(pt(&e, jester), (2, 2));

    play_land(&mut e, lk::P0, forest());
    assert_eq!(hand_size(&e, lk::P0), 0);
    assert_eq!(pt(&e, jester), (4, 3));

    let offer = lk::attack(&mut e, &[jester]);
    assert!(
        !lk::may_block(&offer, bear, jester),
        "ground creature cannot block Demon's Jester"
    );
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 16);
}
