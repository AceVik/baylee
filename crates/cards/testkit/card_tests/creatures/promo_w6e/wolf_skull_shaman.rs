//! `crates/cards/sets/2008/src/mor/wolf_skull_shaman.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn wolf_skull_shaman() -> CardIndex {
    card_index("c29724c7-dc2e-4a66-8371-449fd012d429")
}

#[test]
fn wolf_skull_shaman_kinship_creates_two_two_wolf_token() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, forest())
            .battlefield(0, &[wolf_skull_shaman()])
            .hand(0, &[llanowar_elves()]),
    );
    let top = hand_to_library_top(&mut e, p0, llanowar_elves());

    kinship_upkeep(&mut e, p0, p1, top);
    let tokens = tokens_of(&e, p0);
    assert_eq!(tokens.len(), 1);
    assert_eq!(pt(&e, tokens[0]), (2, 2));
}
