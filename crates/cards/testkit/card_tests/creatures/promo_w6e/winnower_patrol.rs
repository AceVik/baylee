//! `crates/cards/sets/2008/src/mor/winnower_patrol.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn winnower_patrol() -> CardIndex {
    card_index("41618227-a1c9-41e2-b567-7dfb493974c4")
}

#[test]
fn winnower_patrol_kinship_adds_plus_one_counter() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[winnower_patrol()])
            .hand(0, &[llanowar_elves()]),
    );
    let patrol = on_battlefield(&e, p0, winnower_patrol()).expect("Patrol");
    let top = hand_to_library_top(&mut e, p0, llanowar_elves());

    kinship_upkeep(&mut e, p0, p1, top);
    assert_eq!(counters_on(&e, patrol, CounterKind::P1P1), 1);
    assert_eq!(pt(&e, patrol), (4, 3));
}
