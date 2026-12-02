//! `crates/cards/sets/2008/src/mor/ink_dissolver.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ink_dissolver() -> CardIndex {
    card_index("a138ca33-6ea4-468e-9cfb-c908ee62c516")
}

fn stonybrook_banneret() -> CardIndex {
    card_index("0d6202c7-b19c-429a-85c4-332024381dd7")
}

#[test]
fn ink_dissolver_kinship_mills_opponent_for_three() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, island())
            .battlefield(0, &[ink_dissolver()])
            .hand(0, &[stonybrook_banneret()]),
    );
    let top = hand_to_library_top(&mut e, p0, stonybrook_banneret());
    let gy_before = e.state().zones.list(ZoneLocation::Graveyard(p1)).len();

    kinship_upkeep(&mut e, p0, p1, top);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Graveyard(p1)).len(),
        gy_before + 3
    );
}
