//! Silumgar, the Drifting Death: each Dragon that attacks takes the wind out
//! of the defenders.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b26c91d9-87de-45f7-a24c-bbe0cef3a35c")
}

/// Attacks with `dragons` of P0's two; P1's Hill Giant and P0's own Bears
/// afterwards.
fn defenders(dragons: &[CardIndex]) -> [(i16, i16); 2] {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let board = [card(), index::SHIVAN_DRAGON, bears];
    let theirs = [giant, index::SAVANNAH_LIONS];
    let mut e = kit::game_now(SEED, &board, &theirs, &[], &[]);
    let attackers: Vec<_> = dragons.iter().map(|c| kit::obj(&e, P0, *c)).collect();
    let (giant, bears) = (kit::obj(&e, P1, giant), kit::obj(&e, P0, bears));
    kit::attack(&mut e, &attackers);
    assert!(
        on_battlefield(&e, P1, index::SAVANNAH_LIONS).is_none(),
        "a 2/1"
    );
    let now = [pt(&e, giant), pt(&e, bears)];
    kit::block(&mut e, &[]);
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, giant), (3, 3), "until end of turn");
    now
}

#[test]
fn every_attacking_dragon_counts() {
    let shivan = index::SHIVAN_DRAGON;
    assert_eq!(defenders(&[card()]), [(2, 2), (2, 2)]);
    assert_eq!(defenders(&[shivan]), [(2, 2), (2, 2)], "a Dragon, not him");
    assert_eq!(defenders(&[card(), shivan]), [(1, 1), (2, 2)]);
}
