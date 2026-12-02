//! `cards/creatures/promo_w6f/boggart_ram_gang.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn boggart_ram_gang() -> CardIndex {
    card_index("30d2437a-87c9-4f88-8fb8-b686d6522677")
}

/// Boggart Ram-Gang ({R/G}{R/G}{R/G} 3/3 Goblin Warrior):
/// "Haste"
/// "Wither (This deals damage to creatures in the form of -1/-1 counters.)"
#[test]
fn boggart_ram_gang_casts_with_hybrid_attacks_with_haste_and_deals_wither_counters() {
    let mut e = lk::game(SEED, &[], &[giant_spider()], &[boggart_ram_gang()], &[]);
    let spider = lk::obj(&e, lk::P1, giant_spider());

    // Hybrid {R/G}{R/G}{R/G} can be paid with mixed red and green mana.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Green, 2)],
    );
    assert!(lk::castable(&e, lk::P0, boggart_ram_gang()));
    cast_with_floating(&mut e, lk::P0, boggart_ram_gang());
    lk::settle(&mut e);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    let gang = lk::obj(&e, lk::P0, boggart_ram_gang());
    assert_eq!(pt(&e, gang), (3, 3));
    assert!(keywords(&e, gang).contains(KeywordSet::HASTE));
    assert!(keywords(&e, gang).contains(KeywordSet::WITHER));

    // Haste lets it attack the turn it entered; Giant Spider (2/4) blocks it.
    let offer = lk::attack(&mut e, &[gang]);
    assert!(lk::may_block(&offer, spider, gang));
    lk::block(&mut e, &[(spider, gang)]);
    lk::through_combat(&mut e);

    // Wither places three -1/-1 counters on the 2/4 Spider instead of marked damage.
    assert_eq!(lk::zone_of(&e, spider), Zone::Battlefield);
    assert_eq!(counters_on(&e, spider, CounterKind::M1M1), 3);
    assert_eq!(lk::damage_on(&e, spider), 0);
    assert_eq!(pt(&e, spider), (-1, 1));
    assert_eq!(lk::zone_of(&e, gang), Zone::Battlefield);
    assert_eq!(lk::damage_on(&e, gang), 2);
}
