//! `cards/creatures/mv_3/encouraging_aviator.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn attacking_prepares_it() {
    let card = index::ENCOURAGING_AVIATOR;
    let mut e = kit::game_now(SEED, &[card, index::GRIZZLY_BEARS], &[], &[], &[]);
    let id = kit::obj(&e, P0, card);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    kit::attack(&mut e, &[id]);
    kit::block(&mut e, &[]);
    assert!(kit::is_prepared(&e, id));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    kit::cast_prepared(&mut e, P0, id);
    kit::aim(&mut e, &[bears], &[]);
    kit::settle(&mut e);
    assert!(keywords(&e, bears).contains(KeywordSet::FLYING));
}
