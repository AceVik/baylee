//! `fire_magic.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Tiered: one additional cost is chosen and paid, and the spell does what
/// stands beside it.
#[test]
fn the_dearest_tier_deals_three() {
    let magic = card_index("c87db803-3490-41bc-af7a-78f99bcd77c8");
    for (mana, tier, dead) in [(1, 0, false), (6, 2, true)] {
        let mut e = lk::game_now(SEED, &[], &[index::HILL_GIANT], &[magic], &[]);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::Red, mana)]);
        lk::announce(&mut e, P0, magic, tier, 0, &[], &[]);
        assert_eq!(lk::pool_total(&e, P0), 0);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, giant) == Zone::Graveyard, dead);
    }
}
