//! All Good Things...: three cards go into exile, and what they have in common
//! pays.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use baylee_engine::{event::Cause, zone::ZonePosition};
use kit::P0;

const THINGS: CardIndex = index::ALL_GOOD_THINGS;
const BEARS: CardIndex = index::GRIZZLY_BEARS;
/// An artifact creature, a land creature and an artifact land: any two of them
/// share a card type.
const PAIRS: [CardIndex; 3] = [index::MEMNITE, index::DRYAD_ARBOR, index::DARKSTEEL_CITADEL];

/// Chapters I to III, each of which draws two cards and exiles one of `cards`;
/// stops in the turn before chapter IV.
fn three_chapters(cards: [CardIndex; 3]) -> (Engine<RegistryLookup>, [ObjectId; 3]) {
    let hand = [&[THINGS], &cards[..]].concat();
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let ids = cards.map(|card| in_hand(&e, P0, card).unwrap());
    kit::float(&mut e, P0, &[(ManaColor::Green, 4), (ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, THINGS);
    let library = |e: &Engine<RegistryLookup>| {
        let library = e.state().zones.list(ZoneLocation::Library(P0));
        library.len()
    };
    let full = library(&e);
    for (turn, card) in ids.into_iter().enumerate() {
        pass_until_choice(&mut e);
        assert_eq!(e.state().turn.active, P0);
        // Two for each chapter so far, and one in each draw step since.
        assert_eq!(full - library(&e), 2 * (turn + 1) + turn);
        let (player, options) = kit::card_choice(&mut e);
        assert_eq!(player, P0);
        assert_eq!(
            options.len(),
            kit::cards_in_hand(&e, P0),
            "any card, chapter {turn}"
        );
        let none = PlayerAction::ChooseObjects { objects: vec![] };
        assert!(e.apply(P0, none).is_err(), "one has to go");
        kit::choose(&mut e, &[card]);
        assert_eq!(kit::zone_of(&e, card), Zone::Exile);
        kit::settle(&mut e);
    }
    (e, ids)
}

/// On to the next question about cards, discarding Forests at cleanup.
fn pass_until_choice(e: &mut Engine<RegistryLookup>) {
    walk(e, |e| matches!(e.pending(), Pending::ChooseCards { .. }));
}

fn walk(e: &mut Engine<RegistryLookup>, pred: impl Fn(&Engine<RegistryLookup>) -> bool) {
    loop {
        pass_until(e, |e| {
            pred(e) || matches!(e.pending(), Pending::DiscardChoice { .. })
        });
        if pred(e) {
            return;
        }
        let Pending::DiscardChoice { player, count } = e.pending().clone() else {
            unreachable!()
        };
        let forests = e.state().zones.list(ZoneLocation::Hand(player)).iter();
        let forests = forests.copied().filter(|&id| {
            let card = e.state().object(id).and_then(|o| o.card);
            card.is_some_and(|card| card.index == forest())
        });
        let objects = forests.take(usize::from(count)).collect();
        e.apply(player, PlayerAction::ChooseObjects { objects })
            .expect("Forests were drawn");
    }
}

/// Chapter IV, and what it did to the life total.
fn gained(e: &mut Engine<RegistryLookup>) -> i32 {
    let before = kit::life(e, P0);
    walk(e, |e| e.state().turn.active != P0);
    walk(e, |e| {
        e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
    });
    kit::settle(e);
    assert!(
        on_battlefield(e, P0, THINGS).is_none(),
        "sacrificed after IV"
    );
    kit::life(e, P0) - before
}

/// "If all cards exiled with this Saga share a card type, you gain 10 life":
/// three creature cards do, whatever else two of them are.
#[test]
fn three_creature_cards_share_a_type() {
    let (mut e, _) = three_chapters([BEARS, index::MEMNITE, index::DRYAD_ARBOR]);
    assert_eq!(gained(&mut e), 10);
}

/// One type has to be on all of them.
#[test]
fn a_type_of_every_two_is_not_enough() {
    let (mut e, _) = three_chapters(PAIRS);
    assert_eq!(gained(&mut e), 0);
}

/// Only what is still in exile counts: a single card shares a type with
/// itself, and of none it is true as well (the card's rulings).
#[test]
fn one_card_or_none_shares_a_type() {
    for gone in [2, 3] {
        let (mut e, cards) = three_chapters(PAIRS);
        for &card in &cards[..gone] {
            let state = e.dev_state_mut(P0).unwrap();
            let graveyard = ZoneLocation::Graveyard(P0);
            state
                .move_object(card, graveyard, ZonePosition::Top, Cause::Setup)
                .unwrap();
        }
        e.refresh_offer();
        assert_eq!(gained(&mut e), 10, "{gone} of three left exile");
    }
}
