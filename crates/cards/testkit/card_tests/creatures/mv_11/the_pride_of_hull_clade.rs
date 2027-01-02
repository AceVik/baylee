//! `the_pride_of_hull_clade.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Cheaper by the toughness of what you control; and a Wall that is told to
/// attack draws its toughness in cards, once.
#[test]
fn a_wall_attacks_and_draws() {
    let pride = card_index("bbd7b756-bbee-451e-9446-06019791cb36");
    let wall = index::WALL_OF_STONE;
    let mut e = lk::game_now(SEED, &[wall], &[index::CRAW_WURM], &[pride], &[]);
    lk::float(&mut e, P0, &[(ManaColor::Green, 2)]);
    assert!(!lk::castable(&e, P0, pride), "eight less is {{2}}{{G}}");
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P0, pride);
    lk::settle(&mut e);
    let id = lk::obj(&e, P0, wall);
    lk::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    activate(&mut e, P0, pride, 1);
    lk::aim(&mut e, &[id], &[]);
    lk::settle(&mut e);
    assert_eq!(pt(&e, id), (1, 8));
    lk::attack(&mut e, &[id]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!((lk::life(&e, P1), lk::cards_in_hand(&e, P0)), (19, 8));
}
