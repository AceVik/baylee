//! `cards/sets/2006/src/tsp/plague_sliver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn plague_sliver() -> CardIndex {
    card_index("ee10dc06-26e1-4f50-a0a6-6d039e71b75f")
}

#[test]
fn plague_sliver_grants_upkeep_self_damage_to_every_sliver() {
    let mut e = lk::game(
        SEED,
        &[plague_sliver(), muscle_sliver()],
        &[plated_sliver()],
        &[],
        &[],
    );
    // P1's upkeep: P1 has 1 Sliver -> takes 1 damage.
    reach_their_main_phase(&mut e, lk::P1);
    assert_eq!(lk::life(&e, lk::P1), 19);
    assert_eq!(lk::life(&e, lk::P0), 20);

    // P0's upkeep: P0 has 2 Slivers -> takes 2 damage.
    reach_their_main_phase(&mut e, lk::P0);
    assert_eq!(lk::life(&e, lk::P0), 18);
    assert_eq!(lk::life(&e, lk::P1), 19);
}
