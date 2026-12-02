//! `cards/instants/mv_3/stoic_rebuttal.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "6dd5782d-2d1a-4d6b-8381-e15d0d5be24f"
fn stoic_rebuttal() -> CardIndex {
    card_index("6dd5782d-2d1a-4d6b-8381-e15d0d5be24f")
}

/// Stoic Rebuttal (`{1}{U}{U}`, Metalcraft): with only two artifacts it cannot
/// be cast for `{U}{U}`; with three artifacts it costs `{U}{U}` and counters
/// target spell.
#[test]
fn stoic_rebuttal_costs_uu_only_with_three_artifacts_and_counters_spell() {
    let mut engine = lk::game(
        SEED,
        &[index::SOL_RING, index::BONE_SAW],
        &[],
        &[stoic_rebuttal(), index::ORNITHOPTER],
        &[index::SHOCK, index::SHOCK],
    );
    reach_their_main_phase(&mut engine, P1);

    // With only 2 artifacts, {U}{U} is NOT enough for Stoic Rebuttal.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    assert!(
        !lk::castable(&engine, P0, stoic_rebuttal()),
        "2 artifacts does not turn on Metalcraft"
    );
    lk::settle(&mut engine);
    assert_eq!(lk::life(&engine, P0), 18);

    // On P0's turn, cast Ornithopter ({0}) to reach 3 artifacts (Metalcraft).
    reach_their_main_phase(&mut engine, P0);
    cast_with_floating(&mut engine, P0, index::ORNITHOPTER);
    lk::settle(&mut engine);

    // On P1's next turn, {U}{U} alone casts Stoic Rebuttal and counters Shock!
    reach_their_main_phase(&mut engine, P1);
    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
    assert!(lk::castable(&engine, P0, stoic_rebuttal()));
    lk::cast_at(&mut engine, P0, stoic_rebuttal(), &[shock_id], &[]);

    assert_eq!(lk::zone_of(&engine, shock_id), Zone::Graveyard);
    assert_eq!(lk::life(&engine, P0), 18, "countered Shock dealt no damage");
}
