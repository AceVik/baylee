//! `psychic_surgery.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// "You may look at the top two cards of that library. You may exile one of
/// those cards": of the opponent who shuffled, as they search for a land.
#[test]
fn one_of_the_two_on_top_is_exiled() {
    let surgery = card_index("e5128230-3535-4f77-8b97-20d0791e7b1d");
    let mut e = lk::game_now(SEED, &[surgery], &[], &[], &[index::ATTUNE_WITH_AETHER]);
    lk::next_main(&mut e, P1);
    lk::float(&mut e, P1, &[(ManaColor::Green, 1)]);
    cast_with_floating(&mut e, P1, index::ATTUNE_WITH_AETHER);
    lk::go_on(&mut e);
    let (player, lands) = lk::card_choice(&mut e);
    assert_eq!(player, P1);
    lk::choose(&mut e, &lands[..1]);
    lk::go_on(&mut e);
    let before = lk::top_of(&e, P1, 2);
    lk::may(&mut e, P0, true);
    let (player, offer) = lk::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(offer.len(), 2);
    assert!(before.iter().all(|card| offer.contains(card)));
    lk::choose(&mut e, &[before[0]]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, before[0]), Zone::Exile);
    assert_eq!(lk::top_of(&e, P1, 1), [before[1]]);
}
