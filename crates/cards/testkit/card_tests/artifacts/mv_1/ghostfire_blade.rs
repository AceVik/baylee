//! Ghostfire Blade: three to equip, one if the creature is colorless.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("093b1d8d-c836-4e9b-855b-4020361aa6ac")
}

/// With `creature` as P0's only one and `mana` floating: whether the equip
/// ability is offered, and the creature's size after it.
fn equipped(creature: CardIndex, mana: u32) -> Option<(i16, i16)> {
    let board = [card(), creature];
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    let id = kit::obj(&e, P0, creature);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, mana)]);
    e.refresh_offer();
    if !kit::offered(&e, card(), P0, 0) {
        return None;
    }
    kit::use_ability(&mut e, P0, card(), 0, &[id], &[]);
    assert_eq!(kit::pool_total(&e, P0), 0, "paid with all of it");
    Some(pt(&e, id))
}

#[test]
fn a_colorless_creature_takes_it_for_one() {
    let (thopter, bears) = (index::ORNITHOPTER, index::GRIZZLY_BEARS);
    assert_eq!(equipped(thopter, 1), Some((2, 4)));
    assert_eq!(equipped(thopter, 0), None);
    assert_eq!(equipped(bears, 3), Some((4, 4)));
    assert_eq!(equipped(bears, 2), None, "a green creature");
}
