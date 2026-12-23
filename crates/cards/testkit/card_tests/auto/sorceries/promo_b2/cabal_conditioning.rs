//! Cabal Conditioning (SCG #56), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Any number of target players each discard a number of cards equal to the
/// greatest mana value among permanents you control": three for the Ogre,
/// chosen by the player who discards. The question asks for the cards to keep.
#[test]
fn cabal_conditioning_discards_as_many_as_the_greatest_mana_value() {
    let hand = [
        index::GRIZZLY_BEARS,
        index::HILL_GIANT,
        index::SERRA_ANGEL,
        sol_ring(),
    ];
    let mut e = lk::game_now(
        SEED,
        &[gray_ogre(), sol_ring()],
        &[index::SERRA_ANGEL],
        &[index::CABAL_CONDITIONING, island()],
        &hand,
    );
    let held = lk::cards_in_hand(&e, lk::P1);
    let lost = [index::GRIZZLY_BEARS, index::HILL_GIANT, sol_ring()]
        .map(|card| in_hand(&e, lk::P1, card).unwrap());
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 7)]);
    cast_with_floating(&mut e, lk::P0, index::CABAL_CONDITIONING);
    lk::aim(&mut e, &[], &[lk::P1]);
    let (player, _) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P1, "the player chooses what to discard");
    let kept: Vec<_> = e
        .state()
        .zones
        .list(ZoneLocation::Hand(lk::P1))
        .iter()
        .copied()
        .filter(|card| !lost.contains(card))
        .collect();
    assert_eq!(kept.len(), held - 3);
    lk::choose(&mut e, &kept);
    lk::settle(&mut e);
    assert_eq!(lk::cards_in_hand(&e, lk::P1), held - 3);
    for card in lost {
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    }
    assert!(in_hand(&e, lk::P0, island()).is_some(), "not a target");
}
