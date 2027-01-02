//! `psychogenic_probe.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The player who shuffles is the one it hurts.
#[test]
fn whoever_shuffles_takes_two() {
    let probe = card_index("1beb81a8-b4aa-4964-93d2-2b5414fc6ce3");
    let wilds = index::EVOLVING_WILDS;
    for (seat, lives) in [(P0, (18, 20)), (P1, (20, 18))] {
        let mut e = lk::game_now(SEED, &[probe, wilds], &[wilds], &[], &[]);
        if seat == P1 {
            lk::next_main(&mut e, P1);
        }
        activate(&mut e, seat, wilds, 0);
        lk::resolve_with(&mut e, &[]);
        assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), lives);
    }
}
