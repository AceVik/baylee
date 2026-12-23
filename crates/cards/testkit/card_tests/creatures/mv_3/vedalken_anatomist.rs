//! Vedalken Anatomist: a -1/-1 counter for one creature, which may also be
//! tapped or untapped.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("7719fd5d-c9dc-49b8-87b4-24f7d42af62f")
}

/// "{2}{U}, {T}: Put a -1/-1 counter on target creature. You may tap or untap
/// that creature."
#[test]
fn the_counter_is_certain_and_the_tapping_is_a_choice() {
    for tap in [true, false] {
        let giant = index::HILL_GIANT;
        let mut e = kit::game_now(SEED, &[card()], &[giant], &[], &[]);
        let target = kit::obj(&e, P1, giant);
        kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        activate(&mut e, P0, card(), 0);
        kit::aim(&mut e, &[target], &[]);
        assert_eq!(kit::until_asked(&mut e), P0);
        kit::yes_no(&mut e, tap);
        kit::settle(&mut e);
        assert_eq!(counters_on(&e, target, CounterKind::M1M1), 1);
        assert_eq!((pt(&e, target), kit::tapped(&e, target)), ((2, 2), tap));
    }
}
