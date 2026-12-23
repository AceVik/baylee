//! Tamiyo Meets the Story Circle: attackers made harmless, and two Clues for
//! each card discarded.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d53d5d03-b180-4bdb-8801-260f8a75644d")
}

/// Casts it with these other cards in hand; chapter I has resolved.
#[track_caller]
fn begin(board: &[CardIndex], hand: &[CardIndex]) -> Engine<RegistryLookup> {
    let mut hand = hand.to_vec();
    hand.push(card());
    let mut e = kit::game_now(SEED, &[], board, &hand, &[]);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    e
}

/// "Until your next turn, whenever a creature attacks you or a planeswalker
/// you control, it gets -2/-0 until end of turn."
#[test]
fn an_attacker_loses_two_power() {
    let mut e = begin(&[index::GRIZZLY_BEARS], &[]);
    let theirs = kit::obj(&e, P1, index::GRIZZLY_BEARS);
    pass_until(
        &mut e,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == P1),
    );
    e.apply(
        P1,
        PlayerAction::DeclareAttackers {
            attackers: vec![(theirs, Defender::Player(P0))],
        },
    )
    .unwrap();
    kit::settle(&mut e);
    assert_eq!(pt(&e, theirs), (0, 2));
}

/// "Discard any number of cards, then investigate twice for each card
/// discarded this way."
#[test]
fn two_cards_are_four_clues() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = begin(&[], &[bolt, bolt, bolt]);
    let (player, options) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    let bolts: Vec<ObjectId> = options
        .into_iter()
        .filter(|id| e.state().object(*id).unwrap().card.unwrap().index == bolt)
        .take(2)
        .collect();
    kit::choose(&mut e, &bolts);
    kit::settle(&mut e);
    assert_eq!(tokens_of(&e, P0).len(), 4);
    assert_eq!(kit::zone_of(&e, bolts[1]), Zone::Graveyard);
}
