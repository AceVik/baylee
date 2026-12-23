//! `cards/artifacts/mv_2/abzan_monument.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn the_spirit_is_as_big_as_the_greatest_toughness() {
    let card = index::ABZAN_MONUMENT;
    let mut e = kit::game_now(SEED, &[card, index::SHIVAN_DRAGON], &[], &[], &[]);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::White, 2),
            (ManaColor::Black, 1),
            (ManaColor::Green, 1),
        ],
    );
    kit::use_ability(&mut e, P0, card, 1, &[], &[]);
    assert_eq!(pt(&e, tokens_of(&e, P0)[0]), (5, 5));
}
