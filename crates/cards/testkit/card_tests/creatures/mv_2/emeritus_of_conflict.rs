//! `cards/creatures/mv_2/emeritus_of_conflict.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn the_third_spell_of_the_turn_prepares_it() {
    let card = index::EMERITUS_OF_CONFLICT;
    let spells = [index::ORNITHOPTER, index::SOL_RING, index::LLANOWAR_ELVES];
    let mut e = kit::game_now(SEED, &[card], &[], &spells, &[]);
    let id = kit::obj(&e, P0, card);
    for (n, spell) in spells.into_iter().enumerate() {
        assert!(!kit::is_prepared(&e, id), "after {n}");
        kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
        cast_with_floating(&mut e, P0, spell);
        kit::settle(&mut e);
    }
    assert!(kit::is_prepared(&e, id));
}
