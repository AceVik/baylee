//! `feather_the_redeemed.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// The spell that targets her controller's creature comes back to hand.
#[test]
fn a_spell_on_an_own_creature_returns_at_the_end_step() {
    let feather = card_index("aa219936-661b-4ccb-8741-78b70cff2b1a");
    let mut e = lk::game_now(SEED, &[feather], &[], &[index::GIANT_GROWTH], &[]);
    let card = in_hand(&e, P0, index::GIANT_GROWTH).unwrap();
    let angel = lk::obj(&e, P0, feather);
    lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, P0, index::GIANT_GROWTH, &[angel], &[]);
    assert_eq!(lk::zone_of(&e, card), Zone::Exile);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(lk::zone_of(&e, card), Zone::Hand);
}
