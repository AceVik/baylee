//! Samite Elder: protection from each color of a permanent of yours for the
//! creatures you control as it resolves.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8feb27aa-1f62-46e5-ba20-72c712de0862")
}

/// Murderous Redcap is black and red.
#[test]
fn each_color_of_the_permanent_is_protected_from() {
    let own = [card(), index::GRIZZLY_BEARS, index::MURDEROUS_REDCAP];
    let theirs = [index::HILL_GIANT, index::BOG_WRAITH, index::GIANT_SPIDER];
    let mut e = kit::game_now(SEED, &own, &theirs, &[], &[]);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let redcap = kit::obj(&e, P0, index::MURDEROUS_REDCAP);
    kit::use_ability(&mut e, P0, card(), 0, &[redcap], &[]);
    let offer = kit::attack(&mut e, &[bears]);
    let may = |card| kit::may_block(&offer, kit::obj(&e, P1, card), bears);
    assert!(!may(index::HILL_GIANT), "red");
    assert!(!may(index::BOG_WRAITH), "black");
    assert!(may(index::GIANT_SPIDER), "green");
}

/// A colorless permanent names no color, and the effect ends with the turn.
#[test]
fn a_colorless_permanent_gives_nothing() {
    let own = [card(), index::GRIZZLY_BEARS, index::MIND_STONE];
    let mut e = kit::game_now(SEED, &own, &[index::HILL_GIANT], &[], &[]);
    let stone = kit::obj(&e, P0, index::MIND_STONE);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::use_ability(&mut e, P0, card(), 0, &[stone], &[]);
    let offer = kit::attack(&mut e, &[bears]);
    assert!(kit::may_block(&offer, giant, bears));
}
