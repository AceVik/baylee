//! Storm Cauldron (7ED #320), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Each player may play an additional land during each of their turns.
/// Whenever a land is tapped for mana, return it to its owner's hand."
#[test]
fn storm_cauldron_plays_a_second_land_and_returns_a_tapped_one() {
    let mut e = lk::game_now(
        SEED,
        &[index::STORM_CAULDRON],
        &[],
        &[island(), swamp(), plains()],
        &[],
    );
    let island_id = play_land(&mut e, lk::P0, island());
    let swamp_id = play_land(&mut e, lk::P0, swamp());
    let third = in_hand(&e, lk::P0, plains()).unwrap();
    assert!(
        !priority_offer(&e).lands.contains(&third),
        "two lands, and not three"
    );
    tap_all_mana_but(&mut e, lk::P0, Some(swamp()));
    lk::settle(&mut e);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(lk::zone_of(&e, island_id), Zone::Hand);
    assert_eq!(lk::zone_of(&e, swamp_id), Zone::Battlefield);
}

/// Below rules revision 6 the card was a stub: one land a turn.
#[test]
fn storm_cauldron_allowed_one_land_below_revision_6() {
    let mut e = lk::game_at(
        5,
        SEED,
        &[index::STORM_CAULDRON],
        &[],
        &[island(), swamp()],
        &[],
    );
    play_land(&mut e, lk::P0, island());
    let second = in_hand(&e, lk::P0, swamp()).unwrap();
    assert!(!priority_offer(&e).lands.contains(&second));
}
