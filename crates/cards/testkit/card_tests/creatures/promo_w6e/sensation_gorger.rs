//! `crates/cards/sets/2008/src/mor/sensation_gorger.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn sensation_gorger() -> CardIndex {
    card_index("42a7daf1-59a9-4e85-a664-47061758e748")
}

#[test]
fn sensation_gorger_kinship_wheels_both_players_for_four() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[sensation_gorger()])
            .hand(0, &[festering_goblin(), mountain(), mountain()])
            .hand(1, &[mountain(), mountain()]),
    );
    let top = hand_to_library_top(&mut e, p0, festering_goblin());

    kinship_upkeep(&mut e, p0, p1, top);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(p0)).len(), 4);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(p1)).len(), 4);
}
