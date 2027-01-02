//! `felisa_fang_of_silverquill.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0};
use baylee_core::generated::index;

/// "Create X tapped 2/1 … Inkling creature tokens with flying, where X is the
/// number of counters it had on it": of every kind.
#[test]
fn every_counter_becomes_an_inkling() {
    let felisa = card_index("39144f72-789e-457a-a7e7-862f90c34e15");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[felisa, bears, bears], &[], &[index::MURDER; 2], &[]);
    for inklings in [3, 3] {
        let id = lk::obj(&e, P0, bears);
        if lk::token_names(&e, P0).is_empty() {
            lk::set_counters(&mut e, id, CounterKind::P1P1, 2);
            lk::set_counters(&mut e, id, CounterKind::Stun, 1);
        }
        lk::float(&mut e, P0, &[(ManaColor::Black, 3)]);
        lk::cast_at(&mut e, P0, index::MURDER, &[id], &[]);
        assert_eq!(lk::token_names(&e, P0), vec!["Inkling"; inklings]);
    }
}
