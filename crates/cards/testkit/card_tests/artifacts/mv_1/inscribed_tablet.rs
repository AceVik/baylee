//! `inscribed_tablet.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// The land comes to hand and nothing is drawn; without a land a card is
/// drawn. The cards put on the bottom are no cards "put into your hand".
#[test]
fn a_card_is_drawn_only_when_no_land_was_there() {
    let tablet = card_index("399d19cd-e6fa-4959-8d2a-9f1cfd52dce7");
    for land in [true, false] {
        let mut top = vec![index::GRIZZLY_BEARS; 5];
        if land {
            top[2] = basic_forest();
        }
        let mut e = lk::game_now(SEED, &[tablet], &[], &top, &[]);
        let top: Vec<_> = top
            .iter()
            .map(|card| lk::put_on_top(&mut e, P0, *card))
            .collect();
        let next = lk::top_of(&e, P0, 6)[5];
        let held = lk::cards_in_hand(&e, P0);
        lk::float(&mut e, P0, &[(ManaColor::Colorless, 1)]);
        activate(&mut e, P0, tablet, 0);
        lk::resolve_with(&mut e, &top);
        assert_eq!(lk::cards_in_hand(&e, P0), held + 1, "land: {land}");
        let hand = |id| matches!(lk::zone_of(&e, id), Zone::Hand);
        assert_eq!((hand(top[2]), hand(next)), (land, !land));
    }
}
