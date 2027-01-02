//! `cosi_s_trickster.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "Whenever an opponent shuffles their library": yours does nothing.
#[test]
fn only_an_opponents_shuffling_counts() {
    let trickster = card_index("372633d9-ac74-4630-a1ae-a1906bb2aed0");
    let wilds = index::EVOLVING_WILDS;
    for (seat, grown) in [(P0, (1, 1)), (P1, (2, 2))] {
        let mut e = lk::game_now(SEED, &[trickster, wilds], &[wilds], &[], &[]);
        let id = lk::obj(&e, P0, trickster);
        if seat == P1 {
            lk::next_main(&mut e, P1);
        }
        activate(&mut e, seat, wilds, 0);
        lk::resolve_with(&mut e, &[]);
        assert_eq!(pt(&e, id), grown);
    }
}
