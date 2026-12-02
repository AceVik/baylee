//! `cards/creatures/promo_w6f/sickle_ripper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn sickle_ripper() -> CardIndex {
    card_index("d097b223-c558-4592-abb9-44dc8eb52a61")
}

/// Sickle Ripper ({1}{B} 2/1 Elemental Warrior):
/// "Wither (This deals damage to creatures in the form of -1/-1 counters.)"
#[test]
fn sickle_ripper_deals_two_combat_damage_as_minus_one_counters() {
    let mut e = lk::game(SEED, &[sickle_ripper()], &[giant_spider()], &[], &[]);
    let ripper = lk::obj(&e, lk::P0, sickle_ripper());
    let spider = lk::obj(&e, lk::P1, giant_spider());

    assert_eq!(pt(&e, ripper), (2, 1));
    assert!(keywords(&e, ripper).contains(KeywordSet::WITHER));

    let offer = lk::attack(&mut e, &[ripper]);
    assert!(lk::may_block(&offer, spider, ripper));
    lk::block(&mut e, &[(spider, ripper)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, ripper), Zone::Graveyard);
    assert_eq!(counters_on(&e, spider, CounterKind::M1M1), 2);
    assert_eq!(lk::damage_on(&e, spider), 0);
    assert_eq!(pt(&e, spider), (0, 2));
}
