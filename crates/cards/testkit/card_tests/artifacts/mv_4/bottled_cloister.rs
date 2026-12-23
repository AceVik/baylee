//! Bottled Cloister: the hand is away while the opponent plays.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1fd5e5e7-f23d-4891-86c4-268195ea09fc")
}

/// "At the beginning of each opponent's upkeep, exile all cards from your hand
/// face down. At the beginning of your upkeep, return all cards you own exiled
/// with this artifact to your hand, then draw a card."
#[test]
fn the_hand_is_away_during_the_opponents_turn() {
    let (bolt, ogre) = (index::LIGHTNING_BOLT, index::GRAY_OGRE);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt, ogre], &[ogre]);
    let mine = [bolt, ogre].map(|c| in_hand(&e, P0, c).unwrap());
    kit::next_main(&mut e, P1);
    assert_eq!(kit::cards_in_hand(&e, P0), 0);
    assert_eq!(
        kit::cards_in_hand(&e, P1),
        2,
        "the opponent keeps theirs and drew"
    );
    for id in mine {
        let object = e.state().object(id).unwrap();
        assert_eq!(object.zone, Zone::Exile);
        assert_eq!(
            [P0, P1].map(|p| object.may_look_at_exile(p)),
            [false, false]
        );
    }
    kit::next_main(&mut e, P0);
    assert!(mine.iter().all(|id| kit::zone_of(&e, *id) == Zone::Hand));
    assert_eq!(
        kit::cards_in_hand(&e, P0),
        4,
        "two back, one from it, one from the draw step"
    );
}
