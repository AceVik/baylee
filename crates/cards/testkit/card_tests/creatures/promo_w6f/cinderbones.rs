//! `cards/creatures/promo_w6f/cinderbones.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn cinderbones() -> CardIndex {
    card_index("8e3c2f44-c4ca-4555-80c6-316e62c338dd")
}

/// Cinderbones ({2}{B} 1/1 Elemental Skeleton):
/// "Wither (This deals damage to creatures in the form of -1/-1 counters.)"
/// "{1}{B}: Regenerate this creature."
#[test]
fn cinderbones_deals_wither_damage_and_regenerates_through_lethal_damage() {
    let mut e = lk::game(SEED, &[cinderbones()], &[grizzly_bears()], &[], &[]);
    let bones = lk::obj(&e, lk::P0, cinderbones());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());
    assert_eq!(pt(&e, bones), (1, 1));
    assert!(keywords(&e, bones).contains(KeywordSet::WITHER));

    // Activate regeneration shield before combat damage.
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 1), (ManaColor::Black, 1)],
    );
    lk::use_ability(&mut e, lk::P0, cinderbones(), 0, &[], &[]);
    assert_eq!(lk::pool_total(&e, lk::P0), 0);

    // Attack into Grizzly Bears (2/2): Bear gets a -1/-1 counter, Cinderbones regenerates.
    let offer = lk::attack(&mut e, &[bones]);
    assert!(lk::may_block(&offer, bear, bones));
    lk::block(&mut e, &[(bear, bones)]);
    lk::through_combat(&mut e);

    assert_eq!(lk::zone_of(&e, bones), Zone::Battlefield);
    assert!(lk::tapped(&e, bones));
    assert_eq!(lk::damage_on(&e, bones), 0);
    assert_eq!(counters_on(&e, bear, CounterKind::M1M1), 1);
    assert_eq!(lk::damage_on(&e, bear), 0);
    assert_eq!(pt(&e, bear), (1, 1));

    // Without a second regeneration shield, lethal damage destroys it.
    let mut e2 = lk::game(SEED, &[cinderbones()], &[], &[lightning_bolt()], &[]);
    let bones2 = lk::obj(&e2, lk::P0, cinderbones());
    lk::float(&mut e2, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e2, lk::P0, lightning_bolt(), &[bones2], &[]);
    assert_eq!(lk::zone_of(&e2, bones2), Zone::Graveyard);
}
