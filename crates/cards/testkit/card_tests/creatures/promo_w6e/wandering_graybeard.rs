//! `crates/cards/sets/2008/src/mor/wandering_graybeard.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wandering_graybeard() -> CardIndex {
    card_index("ea7d5ada-78ac-405b-887e-b262e4935bd3")
}

fn inspired_sprite() -> CardIndex {
    card_index("c3700173-d23a-4b73-b710-72aae82f0dfd")
}

#[test]
fn wandering_graybeard_kinship_gains_four_life() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, plains())
            .battlefield(0, &[wandering_graybeard()])
            .hand(0, &[inspired_sprite()]),
    );
    let top = hand_to_library_top(&mut e, p0, inspired_sprite());

    kinship_upkeep(&mut e, p0, p1, top);
    assert_eq!(e.state().players[0].life, 24);
}
