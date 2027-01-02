//! `ancient_bronze_dragon.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The roll comes before the targets, and both creatures get as many counters
/// as it showed.
#[test]
fn the_roll_is_the_counters_on_each_target() {
    let dragon = card_index("8ce74097-97b1-493d-9585-bd1336f95927");
    let mut e = lk::game_now(SEED, &[dragon, index::GRIZZLY_BEARS], &[], &[], &[]);
    let attacker = lk::obj(&e, P0, dragon);
    let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
    lk::attackers_offered(&mut e);
    e.apply(
        P0,
        PlayerAction::DeclareAttackers {
            attackers: vec![(attacker, baylee_core::ids::Defender::Player(P1))],
        },
    )
    .unwrap();
    pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    if matches!(e.pending(), Pending::ChooseBlockers { .. }) {
        lk::block(&mut e, &[]);
        pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    }
    let Pending::ChooseTargets { min, max, .. } = e.pending().clone() else {
        panic!("targets were expected, got {:?}", e.pending());
    };
    assert_eq!((min, max), (0, 2));
    lk::aim(&mut e, &[attacker, bears], &[]);
    lk::settle(&mut e);
    let rolled = counters_on(&e, attacker, CounterKind::P1P1);
    assert!((1..=20).contains(&rolled));
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), rolled);
}
