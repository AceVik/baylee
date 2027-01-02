//! `unleash_the_inferno.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Seven damage to a creature with toughness 2 are five too many, and an
/// artifact of up to that mana value goes with it.
#[test]
fn the_excess_measures_what_else_is_destroyed() {
    let inferno = card_index("d305d2dd-578c-4964-a7c2-26490bb2ef2e");
    let board = [
        index::GRIZZLY_BEARS,
        index::MIND_STONE,
        index::WURMCOIL_ENGINE,
    ];
    let mut e = lk::game_now(SEED, &[], &board, &[inferno], &[]);
    let [bears, stone, _] = board.map(|card| lk::obj(&e, P1, card));
    lk::float(
        &mut e,
        P0,
        &[
            (ManaColor::Black, 1),
            (ManaColor::Red, 1),
            (ManaColor::Green, 2),
        ],
    );
    cast_with_floating(&mut e, P0, inferno);
    lk::aim(&mut e, &[bears], &[]);
    lk::go_on(&mut e);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target was expected, got {:?}", e.pending());
    };
    assert_eq!(options, [stone]);
    lk::aim(&mut e, &[stone], &[]);
    lk::settle(&mut e);
    for gone in [bears, stone] {
        assert_eq!(lk::zone_of(&e, gone), Zone::Graveyard);
    }
}
