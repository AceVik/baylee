//! `cards/instants/mv_4/instill_infection.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "0040db73-ac11-4c15-a1ac-5a2c4c085f09"
fn instill_infection() -> CardIndex {
    card_index("0040db73-ac11-4c15-a1ac-5a2c4c085f09")
}

/// Instill Infection (`{3}{B}`): puts a persistent -1/-1 counter on target
/// creature and draws a card.
#[test]
fn instill_infection_places_persistent_m1m1_counter_and_draws() {
    let mut engine = lk::game(
        SEED,
        &[],
        &[index::GRIZZLY_BEARS],
        &[instill_infection()],
        &[],
    );
    let bears = lk::obj(&engine, P1, index::GRIZZLY_BEARS);
    let lib_before = library_size(&engine, P0);

    lk::float(&mut engine, P0, &[(ManaColor::Black, 4)]);
    lk::cast_at(&mut engine, P0, instill_infection(), &[bears], &[]);

    assert_eq!(counters_on(&engine, bears, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, bears), (1, 1));
    assert_eq!(library_size(&engine, P0), lib_before - 1, "drew 1 card");

    reach_their_main_phase(&mut engine, P1);
    reach_their_main_phase(&mut engine, P0);
    assert_eq!(counters_on(&engine, bears, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, bears), (1, 1));
}
