//! `cards/instants/mv_1/stabbing_pain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "604ad5b3-7f11-455e-9442-65b7484238e5"
fn stabbing_pain() -> CardIndex {
    card_index("604ad5b3-7f11-455e-9442-65b7484238e5")
}

/// Stabbing Pain (`{B}`): gives target creature -1/-1 until end of turn and
/// taps it, with the stat debuff expiring at cleanup.
#[test]
fn stabbing_pain_shrinks_and_taps_target_creature() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[stabbing_pain()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    assert!(!lk::tapped(&engine, bears));

    lk::float(&mut engine, P0, &[(ManaColor::Black, 1)]);
    lk::cast_at(&mut engine, P0, stabbing_pain(), &[bears], &[]);

    assert_eq!(pt(&engine, bears), (1, 1));
    assert!(lk::tapped(&engine, bears));

    reach_their_main_phase(&mut engine, P1);
    assert_eq!(pt(&engine, bears), (2, 2));
}
