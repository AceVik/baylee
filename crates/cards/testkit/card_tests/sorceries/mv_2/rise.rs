//! Rise // Fall: two creatures go to their owners' hands, or two random cards
//! are revealed and the nonland ones discarded.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("814f06aa-b48e-4c7f-b4cd-595d89176d0e")
}

/// Casts a half of the card in player 0's hand: 0 is the first.
#[track_caller]
fn cast_half(e: &mut Engine<RegistryLookup>, face: usize) {
    cast_with_floating(e, P0, card());
    if matches!(e.pending(), Pending::ChooseCastMode { .. }) {
        let half = choose_cast_kind(e, CastModeKind::Face(face));
        e.apply(P0, PlayerAction::ChooseMode(half)).unwrap();
    }
}

/// "Return target creature card from a graveyard and target creature on the
/// battlefield to their owners' hands."
#[test]
fn rise_returns_a_dead_and_a_living_creature() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let mut e = kit::game_now(SEED, &[giant], &[giant], &[card()], &[bears]);
    let dead = kit::into_graveyard(&mut e, P1, bears);
    let living = kit::obj(&e, P0, giant);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Black, 1)]);
    cast_half(&mut e, 0);
    kit::aim(&mut e, &[dead], &[]);
    kit::aim(&mut e, &[living], &[]);
    kit::settle(&mut e);
    assert_eq!(in_hand(&e, P1, bears), Some(dead));
    assert_eq!(in_hand(&e, P0, giant), Some(living));
    assert!(on_battlefield(&e, P1, giant).is_some());
}

/// "Target player reveals two cards at random from their hand, then discards
/// each nonland card revealed this way."
#[test]
fn fall_discards_the_nonland_cards_of_the_two_revealed() {
    let (bears, forest) = (index::GRIZZLY_BEARS, index::FOREST);
    for (hand, discarded) in [([bears, bears, bears], 2), ([forest, forest, forest], 0)] {
        let mut e = kit::game_now(SEED, &[], &[], &[card()], &hand);
        kit::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Red, 1)]);
        cast_half(&mut e, 1);
        kit::aim(&mut e, &[], &[P1]);
        let held = kit::cards_in_hand(&e, P1);
        kit::settle(&mut e);
        assert_eq!(kit::cards_in_hand(&e, P1), held - discarded);
        let dead = e.state().zones.list(ZoneLocation::Graveyard(P1)).len();
        assert_eq!(dead, discarded);
    }
}
