//! Gifts Ungiven, played: up to four cards of different names, of which the opponent buries two.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("58aec411-167d-4709-8560-793eaaed62c5")
}

/// The spell cast at the opponent with `hidden` in the library, up to the
/// first question of the search.
fn searched(hidden: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let hand: Vec<CardIndex> = [card()].iter().chain(hidden).copied().collect();
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let found = hidden
        .iter()
        .map(|&c| kit::put_on_top(&mut e, P0, c))
        .collect();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 4)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim_player(&mut e, P1);
    (e, found)
}

/// Answers the search one card at a time until `wanted` are found, then says
/// that it is enough.
fn find(e: &mut Engine<RegistryLookup>, wanted: &[ObjectId]) {
    for &id in wanted {
        let (who, offered) = kit::card_choice(e);
        assert_eq!(who, P0, "the caster searches");
        assert!(offered.contains(&id), "a card of a new name is offered");
        kit::choose(e, &[id]);
    }
    if matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == P0) {
        kit::choose(e, &[]);
    }
}

#[test]
fn the_opponent_buries_two_of_four() {
    let (mut e, found) = searched(&[
        lightning_bolt(),
        index::CRAW_WURM,
        gray_ogre(),
        index::GRIZZLY_BEARS,
    ]);
    find(&mut e, &found);
    let (who, offered) = kit::card_choice(&mut e);
    assert_eq!((who, offered.len()), (P1, 4));
    let Pending::ChooseCards { min, max, .. } = *e.pending() else {
        panic!("the choice is a card question");
    };
    assert_eq!((min, max), (2, 2), "two of those cards");
    kit::choose(&mut e, &[found[0], found[2]]);
    kit::settle(&mut e);
    assert_eq!(
        [0, 1, 2, 3].map(|i| kit::zone_of(&e, found[i])),
        [Zone::Graveyard, Zone::Hand, Zone::Graveyard, Zone::Hand]
    );
}

/// "Up to four": with two found, both are the opponent's to bury, which is
/// how the card finds two creatures for the graveyard.
#[test]
fn two_cards_found_are_two_cards_buried() {
    let (mut e, found) = searched(&[index::CRAW_WURM, lightning_bolt()]);
    find(&mut e, &found);
    if matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == P1) {
        kit::choose(&mut e, &found);
    }
    kit::settle(&mut e);
    assert!(
        found
            .iter()
            .all(|&id| kit::zone_of(&e, id) == Zone::Graveyard)
    );
    assert_eq!(kit::cards_in_hand(&e, P0), 0);
}

#[test]
fn a_second_card_of_one_name_is_never_offered() {
    let bolt = lightning_bolt();
    let (mut e, found) = searched(&[bolt, bolt, index::CRAW_WURM]);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &[found[0]]);
    let (who, offered) = kit::card_choice(&mut e);
    assert_eq!(who, P0);
    assert!(!offered.contains(&found[1]), "it is named as the first is");
    assert!(offered.contains(&found[2]));
}
