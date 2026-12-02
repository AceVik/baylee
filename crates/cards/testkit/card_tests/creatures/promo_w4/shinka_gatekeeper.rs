//! `cards/creatures/promo_w4/shinka_gatekeeper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn shinka_gatekeeper() -> CardIndex {
    card_index("7792d3af-5c64-4d0a-a2b3-b903d787b0ab")
}

/// Shinka Gatekeeper ({2}{R} 3/2 Ogre Warrior):
/// "Whenever this creature is dealt damage, it deals that much damage to you."
#[test]
fn shinka_gatekeeper_deals_equal_damage_to_you_when_dealt_damage() {
    let mut e = lk::game(SEED, &[shinka_gatekeeper()], &[], &[lightning_bolt()], &[]);
    let gatekeeper = lk::obj(&e, lk::P0, shinka_gatekeeper());
    assert_eq!(pt(&e, gatekeeper), (3, 2));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[gatekeeper], &[]);

    assert_eq!(lk::zone_of(&e, gatekeeper), Zone::Graveyard);
    assert_eq!(
        lk::life(&e, lk::P0),
        17,
        "3 damage dealt to Shinka Gatekeeper dealt 3 damage to its controller"
    );
}
