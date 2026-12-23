//! `cards/sorceries/mv_2/talara_s_bane.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn a_green_creature_is_discarded_for_its_toughness() {
    let spell = index::TALARA_S_BANE;
    let mut e = kit::game_now(
        SEED,
        &[],
        &[],
        &[spell],
        &[index::GIANT_SPIDER, index::HILL_GIANT],
    );
    let spider = in_hand(&e, P1, index::GIANT_SPIDER).unwrap();
    let giant = in_hand(&e, P1, index::HILL_GIANT).unwrap();
    let life = kit::life(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, P0, spell);
    kit::resolve_with(&mut e, &[giant, spider]);
    assert_eq!(kit::zone_of(&e, spider), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, giant), Zone::Hand, "red is not offered");
    assert_eq!(kit::life(&e, P0), life + 4);
}
