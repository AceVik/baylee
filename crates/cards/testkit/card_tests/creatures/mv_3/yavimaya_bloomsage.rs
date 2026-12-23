//! `cards/creatures/mv_3/yavimaya_bloomsage.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The counter comes first, so a creature of power six is enough.
#[test]
fn the_counter_counts_towards_power_seven() {
    for (counters, prepared) in [(4, true), (3, false)] {
        let card = index::YAVIMAYA_BLOOMSAGE;
        let mut e = kit::game_now(SEED, &[card, index::GRIZZLY_BEARS], &[], &[], &[]);
        let id = kit::obj(&e, P0, card);
        let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
        kit::set_counters(&mut e, bears, CounterKind::P1P1, counters);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        kit::aim(&mut e, &[bears], &[]);
        kit::settle(&mut e);
        assert_eq!(counters_on(&e, bears, CounterKind::P1P1), counters + 1);
        assert_eq!(kit::is_prepared(&e, id), prepared);
    }
}
