//! `cards/creatures/promo_w6f/corrosive_mentor.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn corrosive_mentor() -> CardIndex {
    card_index("380a1fbf-68bc-4456-9a67-f01c0174944c")
}

fn scathe_zombies() -> CardIndex {
    card_index("e0fefaf0-da20-4d58-8db7-019dba16c780")
}

/// Corrosive Mentor ({2}{B} 1/3 Elemental Rogue):
/// "Black creatures you control have wither."
#[test]
fn corrosive_mentor_grants_wither_only_to_your_black_creatures() {
    let mut e = lk::game(
        SEED,
        &[corrosive_mentor(), scathe_zombies(), grizzly_bears()],
        &[scathe_zombies(), giant_spider()],
        &[],
        &[],
    );
    let mentor = lk::obj(&e, lk::P0, corrosive_mentor());
    let my_zombie = lk::obj(&e, lk::P0, scathe_zombies());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_zombie = lk::obj(&e, lk::P1, scathe_zombies());
    let opp_spider = lk::obj(&e, lk::P1, giant_spider());

    assert_eq!(pt(&e, mentor), (1, 3));
    assert!(keywords(&e, mentor).contains(KeywordSet::WITHER));
    assert!(keywords(&e, my_zombie).contains(KeywordSet::WITHER));
    assert!(!keywords(&e, my_bear).contains(KeywordSet::WITHER));
    assert!(!keywords(&e, opp_zombie).contains(KeywordSet::WITHER));

    // Combat damage from your black creature lands as -1/-1 counters on the blocker.
    let offer = lk::attack(&mut e, &[my_zombie]);
    assert!(lk::may_block(&offer, opp_spider, my_zombie));
    lk::block(&mut e, &[(opp_spider, my_zombie)]);
    lk::through_combat(&mut e);

    assert_eq!(counters_on(&e, opp_spider, CounterKind::M1M1), 2);
    assert_eq!(lk::damage_on(&e, opp_spider), 0);
    assert_eq!(pt(&e, opp_spider), (0, 2));
}
