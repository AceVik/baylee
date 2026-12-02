//! `cards/creatures/promo_w6f/scuzzback_marauders.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn scuzzback_marauders() -> CardIndex {
    card_index("423a1fc2-f623-4b5f-9a3e-7f63b2f3cf5d")
}

/// Scuzzback Marauders ({4}{R/G} 5/2 Goblin Warrior):
/// "Trample"
/// "Persist"
#[test]
fn scuzzback_marauders_tramples_over_blocker_and_persists_once_as_4_1() {
    let mut e = lk::game(SEED, &[scuzzback_marauders()], &[grizzly_bears()], &[], &[]);
    let marauders = lk::obj(&e, lk::P0, scuzzback_marauders());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, marauders), (5, 2));
    assert!(keywords(&e, marauders).contains(KeywordSet::TRAMPLE));
    assert!(keywords(&e, marauders).contains(KeywordSet::PERSIST));

    // Blocked by 2/2 Bear: tramples 3 excess damage to P1, dies to 2 damage, persists as 4/1.
    let offer = lk::attack(&mut e, &[marauders]);
    assert!(lk::may_block(&offer, opp_bear, marauders));
    lk::block(&mut e, &[(opp_bear, marauders)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::life(&e, lk::P1), 17);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Graveyard);
    let back = lk::obj(&e, lk::P0, scuzzback_marauders());
    assert_eq!(counters_on(&e, back, CounterKind::M1M1), 1);
    assert_eq!(pt(&e, back), (4, 1));

    // Dying again with a -1/-1 counter keeps it in the graveyard.
    kill(&mut e, back);
    assert!(on_battlefield(&e, lk::P0, scuzzback_marauders()).is_none());
    assert!(in_graveyard(&e, lk::P0, scuzzback_marauders()).is_some());
}
