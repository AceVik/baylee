//! `possessed_goat.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Activate only once" is a limit and no exhaust ability: Rangers' Refueler
/// draws for the second only. Below rules revision 10 it drew for both.
#[test]
fn once_is_not_exhausted() {
    let goat = index::POSSESSED_GOAT;
    for (revision, drawn) in [(9, 1), (10, 0)] {
        let mine = [goat, index::RANGERS_REFUELER];
        let hand = [index::GRIZZLY_BEARS, index::CRAW_WURM];
        let mut e = lk::game_at(revision, SEED, &mine, &[], &hand, &[]);
        let wurm = in_hand(&e, P0, index::CRAW_WURM).unwrap();
        let held = lk::cards_in_hand(&e, P0);
        lk::float(&mut e, P0, &[(ManaColor::White, 6)]);
        activate(&mut e, P0, goat, 0);
        lk::resolve_with(&mut e, &[wurm]);
        assert_eq!(lk::zone_of(&e, wurm), Zone::Graveyard);
        assert_eq!(lk::cards_in_hand(&e, P0), held - 1 + drawn);
        assert!(!lk::offered(&e, goat, P0, 0), "only once");
    }
}
