//! `cards/creatures/promo_w6f/scuzzback_scrapper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn scuzzback_scrapper() -> CardIndex {
    card_index("508c673c-2b11-4b7d-8f4b-ff3a364eb4fe")
}

/// Scuzzback Scrapper ({R/G} 1/1 Goblin Warrior):
/// "Wither (This deals damage to creatures in the form of -1/-1 counters.)"
#[test]
fn scuzzback_scrapper_casts_with_hybrid_and_deals_combat_damage_as_minus_one_counters() {
    let mut e = lk::game(
        SEED,
        &[scuzzback_scrapper()],
        &[grizzly_bears()],
        &[scuzzback_scrapper()],
        &[],
    );
    let scrapper = lk::obj(&e, lk::P0, scuzzback_scrapper());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    // Hybrid {R/G} is payable with {R}.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    assert!(lk::castable(&e, lk::P0, scuzzback_scrapper()));
    assert_eq!(pt(&e, scrapper), (1, 1));
    assert!(keywords(&e, scrapper).contains(KeywordSet::WITHER));

    let offer = lk::attack(&mut e, &[scrapper]);
    assert!(lk::may_block(&offer, opp_bear, scrapper));
    lk::block(&mut e, &[(opp_bear, scrapper)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, scrapper), Zone::Graveyard);
    assert_eq!(counters_on(&e, opp_bear, CounterKind::M1M1), 1);
    assert_eq!(lk::damage_on(&e, opp_bear), 0);
    assert_eq!(pt(&e, opp_bear), (1, 1));
}
