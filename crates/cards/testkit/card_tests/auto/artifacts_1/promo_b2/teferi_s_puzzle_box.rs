//! Teferi's Puzzle Box (9ED #312), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

/// "At the beginning of each player's draw step, that player puts the cards
/// in their hand on the bottom of their library in any order, then draws that
/// many cards": the opponent orders their own hand (CR 401.4), the drawn card
/// among it, and the Box's controller is asked nothing.
#[test]
fn teferi_s_puzzle_box_replaces_the_hand_of_the_active_player() {
    let mut e = lk::game_now(
        SEED,
        &[index::TEFERI_S_PUZZLE_BOX],
        &[],
        &[],
        &[index::GRIZZLY_BEARS, gray_ogre()],
    );
    let bears = in_hand(&e, lk::P1, index::GRIZZLY_BEARS).unwrap();
    let ogre = in_hand(&e, lk::P1, gray_ogre()).unwrap();
    pass_until(&mut e, |e| matches!(e.pending(), Pending::Arrange { .. }));
    assert_eq!(e.state().turn.active, lk::P1);
    let Pending::Arrange { player, cards, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!(player, lk::P1);
    assert_eq!(cards.len(), 3, "two cards and the one just drawn");
    let drawn = *cards.iter().find(|id| ![bears, ogre].contains(id)).unwrap();
    lk::arrange(&mut e, &[drawn, ogre, bears]);
    lk::settle(&mut e);
    let library = e.state().zones.list(ZoneLocation::Library(lk::P1));
    assert_eq!(library[..3], [bears, ogre, drawn], "the last is the bottom");
    assert_eq!(lk::cards_in_hand(&e, lk::P1), 3);
}
