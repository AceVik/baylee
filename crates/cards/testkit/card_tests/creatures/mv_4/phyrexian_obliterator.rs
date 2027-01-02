//! `phyrexian_obliterator.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "That source's controller sacrifices that many permanents of their
/// choice": three for a Lightning Bolt, chosen by who cast it.
#[test]
fn a_bolt_costs_three_permanents() {
    let horror = card_index("41820f91-27cf-41c0-bb5e-9adf6845a6a4");
    let mine = [
        index::FOREST,
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::CRAW_WURM,
    ];
    let mut e = lk::game_now(SEED, &mine, &[horror], &[index::LIGHTNING_BOLT], &[]);
    let id = lk::obj(&e, P1, horror);
    let [forest, bears, giant, wurm] = mine.map(|card| lk::obj(&e, P0, card));
    lk::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, index::LIGHTNING_BOLT);
    lk::aim(&mut e, &[id], &[]);
    lk::go_on(&mut e);
    let (player, offer) = lk::card_choice(&mut e);
    assert_eq!((player, offer.len()), (P0, 4));
    lk::choose(&mut e, &[bears]);
    lk::settle(&mut e);
    for given in [forest, giant, wurm] {
        assert_eq!(lk::zone_of(&e, given), Zone::Graveyard);
    }
    assert_eq!(lk::zone_of(&e, bears), Zone::Battlefield, "what was kept");
    assert_eq!(lk::zone_of(&e, id), Zone::Battlefield);
}
