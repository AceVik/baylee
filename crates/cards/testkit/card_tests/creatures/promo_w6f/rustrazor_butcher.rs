//! `cards/creatures/promo_w6f/rustrazor_butcher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn rustrazor_butcher() -> CardIndex {
    card_index("58fd5a3c-83ca-4f6a-99db-21d5e03f2345")
}

/// Rustrazor Butcher ({1}{R} 1/2 Goblin Warrior):
/// "First strike"
/// "Wither (This deals damage to creatures in the form of -1/-1 counters.)"
#[test]
fn rustrazor_butcher_shrinks_blocker_in_first_strike_step_before_taking_damage() {
    let mut e = lk::game(SEED, &[rustrazor_butcher()], &[grizzly_bears()], &[], &[]);
    let butcher = lk::obj(&e, lk::P0, rustrazor_butcher());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, butcher), (1, 2));
    assert!(keywords(&e, butcher).contains(KeywordSet::FIRST_STRIKE));
    assert!(keywords(&e, butcher).contains(KeywordSet::WITHER));

    // Grizzly Bears (2/2) blocks Butcher (1/2): first strike + wither puts a
    // -1/-1 counter on Bear first (making it 1/1), so Bear only deals 1 damage
    // back in regular combat damage and Butcher survives!
    let offer = lk::attack(&mut e, &[butcher]);
    assert!(lk::may_block(&offer, opp_bear, butcher));
    lk::block(&mut e, &[(opp_bear, butcher)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, butcher), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, butcher), 1);
    assert_eq!(lk::zone_of(&e, opp_bear), Zone::Battlefield);
    assert_eq!(counters_on(&e, opp_bear, CounterKind::M1M1), 1);
    assert_eq!(lk::damage_on(&e, opp_bear), 0);
    assert_eq!(pt(&e, opp_bear), (1, 1));
}
