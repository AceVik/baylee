//! `cards/creatures/mv_2/scheming_silvertongue.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn two_life_gained_prepare_it_in_the_second_main_phase() {
    for (counters, prepared) in [(1, true), (0, false)] {
        let card = index::SCHEMING_SILVERTONGUE;
        let mut e = kit::game_now(SEED, &[card], &[], &[], &[]);
        let id = kit::obj(&e, P0, card);
        kit::set_counters(&mut e, id, CounterKind::P1P1, counters);
        kit::attack(&mut e, &[id]);
        kit::through_combat(&mut e);
        kit::settle(&mut e);
        assert_eq!(kit::is_prepared(&e, id), prepared);
    }
}
