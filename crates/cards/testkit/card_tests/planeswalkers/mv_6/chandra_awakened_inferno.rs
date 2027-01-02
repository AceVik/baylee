//! `chandra_awakened_inferno.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Each opponent owns their emblem (CR 114.2): "your upkeep" is theirs. Two of
/// them are two damage.
#[test]
fn each_opponent_gets_their_own_emblem() {
    let chandra = card_index("7b2a600b-d6c8-45ff-a7fc-06105d27111f");
    let mut e = lk::game_now(SEED, &[chandra], &[], &[], &[]);
    activate(&mut e, P0, chandra, 0);
    lk::settle(&mut e);
    lk::to_step(&mut e, P1, Step::Upkeep);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 19));
    lk::next_main(&mut e, P0);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 19));
    activate(&mut e, P0, chandra, 0);
    lk::settle(&mut e);
    lk::to_step(&mut e, P1, Step::Upkeep);
    lk::settle(&mut e);
    assert_eq!((lk::life(&e, P0), lk::life(&e, P1)), (20, 17));
}
/// "If a permanent dealt damage this way would die this turn, exile it instead."
#[test]
fn what_the_last_ability_kills_is_exiled() {
    let chandra = card_index("7b2a600b-d6c8-45ff-a7fc-06105d27111f");
    let bears = index::GRIZZLY_BEARS;
    let mut e = lk::game_now(SEED, &[chandra], &[bears], &[], &[]);
    let theirs = lk::obj(&e, P1, bears);
    activate(&mut e, P0, chandra, 2);
    lk::drive(&mut e, &[theirs], true, 2);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, theirs), Zone::Exile);
}
