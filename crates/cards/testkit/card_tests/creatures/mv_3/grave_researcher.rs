//! `cards/creatures/mv_3/grave_researcher.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Prepared with three creature cards buried, and the price is the mana
/// value of the card it took.
#[test]
fn three_buried_creatures_prepare_it_and_reanimate_costs_their_value() {
    let card = index::GRAVE_RESEARCHER;
    let dead = [
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::SHIVAN_DRAGON,
    ];
    let mut e = kit::game_now(SEED, &[], &[], &[card, dead[0], dead[1], dead[2]], &[]);
    let id = in_hand(&e, P0, card).unwrap();
    let buried = dead.map(|c| kit::into_graveyard(&mut e, P0, c));
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    cast_with_floating(&mut e, P0, card);
    kit::settle(&mut e);
    kit::next_main(&mut e, P0);
    assert!(kit::is_prepared(&e, id));
    let life = kit::life(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    kit::cast_prepared(&mut e, P0, id);
    kit::aim(&mut e, &[buried[2]], &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, buried[2]), Zone::Battlefield);
    assert_eq!(kit::life(&e, P0), life - 6);
}
