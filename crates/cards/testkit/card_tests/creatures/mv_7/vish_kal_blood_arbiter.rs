//! Vish Kal, Blood Arbiter: a sacrificed creature's power becomes counters,
//! and all counters become one creature's loss.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ba3bfe0c-2bd6-469c-802c-440b7caf7fb5")
}

/// "Sacrifice a creature: Put X +1/+1 counters on Vish Kal, where X is the
/// sacrificed creature's power. Remove all +1/+1 counters from Vish Kal:
/// Target creature gets -1/-1 until end of turn for each +1/+1 counter removed
/// this way."
#[test]
fn a_sacrificed_giant_becomes_three_counters_and_they_all_come_off_at_once() {
    let (giant, angel) = (index::HILL_GIANT, index::SERRA_ANGEL);
    let mut e = kit::game_now(SEED, &[card(), giant], &[angel], &[], &[]);
    let vish_kal = kit::obj(&e, P0, card());
    let (fed, target) = (kit::obj(&e, P0, giant), kit::obj(&e, P1, angel));
    activate(&mut e, P0, card(), 0);
    kit::choose(&mut e, &[fed]);
    kit::settle(&mut e);
    assert_eq!(counters_on(&e, vish_kal, CounterKind::P1P1), 3);
    assert_eq!(pt(&e, vish_kal), (8, 8));

    activate(&mut e, P0, card(), 1);
    kit::aim(&mut e, &[target], &[]);
    assert_eq!(
        counters_on(&e, vish_kal, CounterKind::P1P1),
        0,
        "the cost is paid"
    );
    kit::settle(&mut e);
    assert_eq!(pt(&e, target), (1, 1));
}
