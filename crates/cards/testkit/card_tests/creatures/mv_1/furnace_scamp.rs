//! `cards/creatures/mv_1/furnace_scamp.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn sacrificed_after_its_hit_it_deals_three_to_that_player() {
    let card = index::FURNACE_SCAMP;
    let mut e = kit::game_now(SEED, &[card], &[], &[], &[]);
    let id = kit::obj(&e, P0, card);
    let life = kit::life(&e, P1);
    kit::attack(&mut e, &[id]);
    pass_until(&mut e, |e| !stack_is_empty(e));
    kit::resolve_with(&mut e, &[id]);
    assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), life - 4);
}
