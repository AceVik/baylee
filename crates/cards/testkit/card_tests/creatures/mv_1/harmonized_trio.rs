//! `cards/creatures/mv_1/harmonized_trio.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Its own {T} is not one of the two creatures it taps.
#[test]
fn it_needs_two_other_creatures_to_prepare() {
    let card = index::HARMONIZED_TRIO;
    for (others, able) in [
        (vec![index::GRIZZLY_BEARS], false),
        (vec![index::GRIZZLY_BEARS, index::HILL_GIANT], true),
    ] {
        let mut board = vec![card];
        board.extend(others.clone());
        let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
        let id = kit::obj(&e, P0, card);
        assert_eq!(kit::offered(&e, card, P0, 1), able);
        if able {
            let tapped: Vec<_> = others.iter().map(|c| kit::obj(&e, P0, *c)).collect();
            activate(&mut e, P0, card, 1);
            kit::resolve_with(&mut e, &tapped);
            assert!(kit::is_prepared(&e, id));
            assert!(tapped.iter().all(|t| is_tapped(&e, *t)));
        }
    }
}
