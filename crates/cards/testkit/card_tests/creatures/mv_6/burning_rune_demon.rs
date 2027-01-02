//! `burning_rune_demon.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

/// Exactly two cards with different names are found, an opponent says which
/// one comes to hand, and the other goes to the graveyard.
#[test]
fn an_opponent_splits_the_two_cards_found() {
    let demon = card_index("d551fae8-6b40-4118-b9db-29d2f5dff405");
    let (bolt, growth) = (index::LIGHTNING_BOLT, index::GIANT_GROWTH);
    let mut e = lk::game_now(SEED, &[], &[], &[demon, bolt, growth], &[]);
    let bolt = lk::put_on_top(&mut e, P0, bolt);
    let growth = lk::put_on_top(&mut e, P0, growth);
    lk::float(&mut e, P0, &[(ManaColor::Black, 6)]);
    lk::cast_until_asked(&mut e, P0, demon);
    lk::may(&mut e, P0, true);
    lk::choose(&mut e, &[bolt]);
    let (_, left) = lk::card_choice(&mut e);
    assert!(!left.contains(&bolt) && left.contains(&growth));
    lk::choose(&mut e, &[growth]);
    for _ in 0..3 {
        match e.pending().clone() {
            Pending::ChoosePlayer { player, options } => {
                assert_eq!((player, options.as_slice()), (P0, [P1].as_slice()));
                e.apply(player, PlayerAction::ChoosePlayer(P1)).unwrap();
            }
            Pending::ChooseCards { player, .. } => {
                assert_eq!(player, P1, "the opponent chooses");
                lk::choose(&mut e, &[growth]);
            }
            _ => break,
        }
    }
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, growth), Zone::Hand);
    assert_eq!(lk::zone_of(&e, bolt), Zone::Graveyard);
}
