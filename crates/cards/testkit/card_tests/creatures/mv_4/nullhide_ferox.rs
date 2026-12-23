//! `cards/creatures/mv_4/nullhide_ferox.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The other player may pay {2} to take its abilities, hexproof included,
/// and its controller may then cast a noncreature spell.
#[test]
fn any_player_may_turn_its_abilities_off() {
    let card = index::NULLHIDE_FEROX;
    let mut e = kit::game_now(SEED, &[card], &[], &[index::SOL_RING], &[]);
    let id = kit::obj(&e, P0, card);
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(!kit::castable(&e, P0, index::SOL_RING));
    assert!(keywords(&e, id).contains(KeywordSet::HEXPROOF));
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Green, 2)]);
    activate(&mut e, P1, card, 1);
    kit::settle(&mut e);
    assert!(!keywords(&e, id).contains(KeywordSet::HEXPROOF));
    kit::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    assert!(kit::castable(&e, P0, index::SOL_RING));
}
