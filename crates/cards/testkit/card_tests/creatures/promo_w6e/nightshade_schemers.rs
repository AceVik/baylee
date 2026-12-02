//! `crates/cards/sets/2008/src/mor/nightshade_schemers.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nightshade_schemers() -> CardIndex {
    card_index("fd7b0b56-2f55-4933-bedc-e7711dbdd556")
}

fn inspired_sprite() -> CardIndex {
    card_index("c3700173-d23a-4b73-b710-72aae82f0dfd")
}

#[test]
fn nightshade_schemers_flies_and_kinship_drains_opponents() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, swamp())
            .battlefield(0, &[nightshade_schemers()])
            .hand(0, &[inspired_sprite()]),
    );
    let schemers = on_battlefield(&e, p0, nightshade_schemers()).expect("Schemers");
    assert!(keywords(&e, schemers).contains(KeywordSet::FLYING));
    let top = hand_to_library_top(&mut e, p0, inspired_sprite());

    kinship_upkeep(&mut e, p0, p1, top);
    assert_eq!(e.state().players[1].life, 18);
}
