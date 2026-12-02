//! `cards/creatures/promo_w6f/deepchannel_mentor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn deepchannel_mentor() -> CardIndex {
    card_index("53b121df-3040-4ad0-a25d-587a299b4f8b")
}

fn merfolk_looter() -> CardIndex {
    card_index("67362406-b1ca-49e2-800d-9050bfe8742a")
}

/// Deepchannel Mentor ({5}{U} 2/2 Merfolk Rogue):
/// "Blue creatures you control can't be blocked."
#[test]
fn deepchannel_mentor_makes_only_your_blue_creatures_unblockable() {
    let mut e = lk::game(
        SEED,
        &[deepchannel_mentor(), merfolk_looter(), grizzly_bears()],
        &[giant_spider(), merfolk_looter()],
        &[],
        &[],
    );
    let mentor = lk::obj(&e, lk::P0, deepchannel_mentor());
    let my_blue = lk::obj(&e, lk::P0, merfolk_looter());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_spider = lk::obj(&e, lk::P1, giant_spider());
    let opp_blue = lk::obj(&e, lk::P1, merfolk_looter());

    assert_eq!(pt(&e, mentor), (2, 2));
    assert!(keywords(&e, mentor).contains(KeywordSet::UNBLOCKABLE));
    assert!(keywords(&e, my_blue).contains(KeywordSet::UNBLOCKABLE));
    assert!(!keywords(&e, my_bear).contains(KeywordSet::UNBLOCKABLE));
    assert!(!keywords(&e, opp_blue).contains(KeywordSet::UNBLOCKABLE));

    // Opponent's Spider can block Grizzly Bears, but neither Mentor nor your Merfolk Looter.
    let offer = lk::attack(&mut e, &[mentor, my_blue, my_bear]);
    assert!(!lk::may_block(&offer, opp_spider, mentor));
    assert!(!lk::may_block(&offer, opp_spider, my_blue));
    assert!(lk::may_block(&offer, opp_spider, my_bear));
}
