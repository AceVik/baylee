//! `cards/creatures/mv_3/geier_reach_bandit.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// A quiet turn turns the Bandit over, and the Alpha turns a Werewolf that
/// enters.
#[test]
fn the_alpha_transforms_a_werewolf_that_enters() {
    let card = index::GEIER_REACH_BANDIT;
    let other = index::VILLAGE_IRONSMITH;
    let mut e = kit::game_now(SEED, &[card], &[], &[other], &[]);
    let id = kit::obj(&e, P0, card);
    assert_eq!(pt(&e, id), (3, 2));
    kit::next_main(&mut e, P0);
    assert_eq!(pt(&e, id), (4, 3), "nobody cast a spell last turn");
    let wolf = in_hand(&e, P0, other).unwrap();
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, other);
    kit::resolve_with(&mut e, &[]);
    assert_eq!(pt(&e, wolf), (3, 1), "Ironfang");
}
