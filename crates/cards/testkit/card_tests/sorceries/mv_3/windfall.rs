//! Windfall, played: everybody discards the hand and draws as many cards as the fullest hand held.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("08becc07-28bc-4a2f-a6b0-28a2998d2f50")
}

/// Casts Windfall from beside `mine` against `theirs`, and gives what each
/// player holds afterwards. Every old hand has to lie in a graveyard.
fn cards_drawn(mine: &[CardIndex], theirs: &[CardIndex]) -> [usize; 2] {
    let hand: Vec<CardIndex> = [card()].iter().chain(mine).copied().collect();
    let mut e = kit::game_now(SEED, &[], &[], &hand, theirs);
    let held = |e: &Engine<RegistryLookup>, seat: PlayerId| -> Vec<ObjectId> {
        e.state().zones.list(ZoneLocation::Hand(seat)).to_vec()
    };
    let windfall = in_hand(&e, P0, card()).unwrap();
    let old: Vec<ObjectId> = held(&e, P0).into_iter().chain(held(&e, P1)).collect();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::settle(&mut e);
    for id in old {
        assert_eq!(kit::zone_of(&e, id), Zone::Graveyard);
    }
    assert_eq!(kit::zone_of(&e, windfall), Zone::Graveyard);
    [P0, P1].map(|seat| kit::cards_in_hand(&e, seat))
}

#[test]
fn the_fullest_hand_says_how_many_each_player_draws() {
    let (bears, ogre) = (index::GRIZZLY_BEARS, gray_ogre());
    // Windfall itself is on the stack and no part of the hand.
    assert_eq!(cards_drawn(&[bears], &[ogre, bears, ogre]), [3, 3]);
    assert_eq!(cards_drawn(&[bears, ogre], &[ogre]), [2, 2]);
}

#[test]
fn a_player_with_an_empty_hand_draws_too_and_two_empty_hands_draw_nothing() {
    assert_eq!(cards_drawn(&[], &[gray_ogre(), gray_ogre()]), [2, 2]);
    assert_eq!(cards_drawn(&[], &[]), [0, 0]);
}

/// Below rules revision 6 the card is the stub old games recorded.
#[test]
fn an_old_game_plays_it_as_it_was() {
    let mut e = kit::game_at(5, SEED, &[], &[], &[card(), gray_ogre()], &[gray_ogre()]);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::settle(&mut e);
    assert_eq!([P0, P1].map(|seat| kit::cards_in_hand(&e, seat)), [1, 1]);
}
