//! `venser_corpse_puppet.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// The Hollow Sentinel is made once: with it there, the first mode does
/// nothing.
#[test]
fn there_is_one_hollow_sentinel() {
    let venser = card_index("17c934a7-3480-4309-a217-ca2550538ae7");
    let mut e = lk::game_now(SEED, &[venser], &[], &[index::STEADY_PROGRESS; 2], &[]);
    for _ in 0..2 {
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        cast_with_floating(&mut e, P0, index::STEADY_PROGRESS);
        lk::resolve_with(&mut e, &[]);
        assert_eq!(lk::token_names(&e, P0), ["The Hollow Sentinel"]);
    }
}
