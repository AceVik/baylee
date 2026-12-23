//! Intuition, played: three cards of the searcher's choice, of which the opponent leaves them one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("3c9faba7-f2d3-4978-be94-020dc8003dc0")
}

/// Intuition cast at the opponent with `hidden` in the library, up to the
/// search.
fn searched(revision: u16, hidden: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let hand: Vec<CardIndex> = [card()].iter().chain(hidden).copied().collect();
    let mut e = kit::game_at(revision, SEED, &[], &[], &hand, &[]);
    let found = hidden
        .iter()
        .map(|&c| kit::put_on_top(&mut e, P0, c))
        .collect();
    kit::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim_player(&mut e, P1);
    (e, found)
}

#[test]
fn the_opponent_picks_the_one_card_that_is_kept() {
    let (mut e, found) = searched(6, &[lightning_bolt(), index::CRAW_WURM, gray_ogre()]);
    let (who, offered) = kit::card_choice(&mut e);
    assert_eq!(who, P0, "the caster searches");
    assert!(found.iter().all(|id| offered.contains(id)));
    let Pending::ChooseCards { min, max, .. } = *e.pending() else {
        panic!("a search is a card question");
    };
    assert_eq!((min, max), (3, 3), "three cards, no fewer");
    kit::choose(&mut e, &found);

    let (who, mut offered) = kit::card_choice(&mut e);
    offered.sort_unstable();
    let mut three = found.clone();
    three.sort_unstable();
    assert_eq!((who, offered), (P1, three), "the target chooses among them");
    let Pending::ChooseCards { min, max, .. } = *e.pending() else {
        panic!("the choice is a card question");
    };
    assert_eq!((min, max), (1, 1), "exactly one");
    kit::choose(&mut e, &[found[1]]);
    kit::settle(&mut e);
    assert_eq!(
        [0, 1, 2].map(|i| kit::zone_of(&e, found[i])),
        [Zone::Graveyard, Zone::Hand, Zone::Graveyard]
    );
    assert_eq!(kit::cards_in_hand(&e, P0), 1);
}

/// "Three cards" asks for no different names: a playset is a fine answer.
#[test]
fn three_copies_of_one_card_leave_nothing_to_choose_between() {
    let bolts = [lightning_bolt(); 3];
    let (mut e, found) = searched(6, &bolts);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &found);
    let (who, offered) = kit::card_choice(&mut e);
    assert_eq!((who, offered.len()), (P1, 3));
    kit::choose(&mut e, &[found[0]]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, found[0]), Zone::Hand);
    assert_eq!(kit::zone_of(&e, found[1]), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, found[2]), Zone::Graveyard);
}

/// Below rules revision 6 the opponent chooses the two that are lost.
#[test]
fn an_old_game_plays_it_as_it_was() {
    let (mut e, found) = searched(5, &[lightning_bolt(), index::CRAW_WURM, gray_ogre()]);
    kit::card_choice(&mut e);
    kit::choose(&mut e, &found);
    let (who, _) = kit::card_choice(&mut e);
    assert_eq!(who, P1);
    kit::choose(&mut e, &found[..2]);
    kit::settle(&mut e);
    assert_eq!(
        [0, 1, 2].map(|i| kit::zone_of(&e, found[i])),
        [Zone::Graveyard, Zone::Graveyard, Zone::Hand]
    );
}
