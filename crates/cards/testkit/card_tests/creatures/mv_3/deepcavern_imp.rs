//! Deepcavern Imp: its echo is a discarded card, asked for once.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("1f295f2f-969a-4b82-98d1-7fe307ec83a7")
}

/// The Imp cast from player 0's hand, at the echo question of the next upkeep.
fn at_its_echo(rest: &[CardIndex]) -> (Engine<RegistryLookup>, ObjectId, Vec<ObjectId>) {
    let hand: Vec<CardIndex> = [card()].into_iter().chain(rest.iter().copied()).collect();
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    let imp = kit::obj(&e, P0, card());
    let (asked, options) = kit::card_choice(&mut e);
    assert_eq!((asked, e.state().turn.active), (P0, P0));
    (e, imp, options)
}

/// "Echo—Discard a card."
#[test]
fn a_discarded_card_keeps_it_for_good() {
    let bears = index::GRIZZLY_BEARS;
    let (mut e, imp, options) = at_its_echo(&[bears]);
    let card_paid = in_hand(&e, P0, bears).unwrap();
    assert_eq!(options, [card_paid]);
    kit::choose(&mut e, &[card_paid]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, card_paid), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, imp), Zone::Battlefield);
    let hand = kit::cards_in_hand(&e, P0);
    kit::next_main(&mut e, P0);
    kit::next_main(&mut e, P0);
    assert_eq!(
        kit::zone_of(&e, imp),
        Zone::Battlefield,
        "the next upkeep asks nothing"
    );
    assert!(kit::cards_in_hand(&e, P0) >= hand);
}

#[test]
fn unpaid_it_is_sacrificed() {
    let (mut e, imp, _) = at_its_echo(&[index::GRIZZLY_BEARS]);
    kit::choose(&mut e, &[]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, imp), Zone::Graveyard);
    assert!(in_hand(&e, P0, index::GRIZZLY_BEARS).is_some());
}
