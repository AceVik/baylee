//! Wheel and Deal (ONS #121), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "Any number of target opponents each discard their hands, then draw seven
/// cards. Draw a card."
#[test]
fn wheel_and_deal_gives_the_opponent_seven_new_cards() {
    let mut e = lk::game_now(
        SEED,
        &[],
        &[],
        &[index::WHEEL_AND_DEAL, sol_ring()],
        &[index::GRIZZLY_BEARS, gray_ogre()],
    );
    let bears = in_hand(&e, lk::P1, index::GRIZZLY_BEARS).unwrap();
    let ogre = in_hand(&e, lk::P1, gray_ogre()).unwrap();
    let held = lk::cards_in_hand(&e, lk::P0);
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, lk::P0, index::WHEEL_AND_DEAL);
    let Pending::ChooseTargets { player_options, .. } = e.pending().clone() else {
        panic!("the opponents, got {:?}", e.pending());
    };
    assert_eq!(player_options, [lk::P1], "opponents only");
    lk::aim(&mut e, &[], &[lk::P1]);
    lk::settle(&mut e);
    for card in [bears, ogre] {
        assert_eq!(lk::zone_of(&e, card), Zone::Graveyard);
    }
    assert_eq!(lk::cards_in_hand(&e, lk::P1), 7);
    assert_eq!(lk::cards_in_hand(&e, lk::P0), held - 1 + 1);
    assert!(in_hand(&e, lk::P0, sol_ring()).is_some());
}
