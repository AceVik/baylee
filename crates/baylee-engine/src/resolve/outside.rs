//! A card its owner takes from outside the game into their hand
//! ([`Effect::WishFromOutside`]), and two of which another player picks one
//! ([`Effect::RevealTwoFromOutside`]).
//!
//! [`Effect::WishFromOutside`]: baylee_cards_dsl::Effect::WishFromOutside
//! [`Effect::RevealTwoFromOutside`]: baylee_cards_dsl::Effect::RevealTwoFromOutside

use super::{AwaitingOp, GameEvent, GameState, Pending, Resolution, eval};
use crate::choice::ChoicePrompt;
use crate::event::Cause;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::Filter;
use baylee_core::ids::ObjectId;

/// The cards the player owns outside the game that qualify. Commander has
/// nothing there (CR 903.11), and a card in exile is in the game.
fn outside(state: &GameState, res: &Resolution, filter: &Filter) -> Vec<ObjectId> {
    let player = res.controller;
    let mut options = state.draw_wish_options(player);
    options.retain(|&card| {
        state.object(card).is_some_and(|card| {
            eval::matches_with_context(filter, state, card, player, res.rule_context())
        })
    });
    options
}

/// Asks which card, where there is one to take.
pub(super) fn ask(
    state: &GameState,
    res: &mut Resolution,
    filter: &Filter,
    may: bool,
    reveal: bool,
) -> Option<Pending> {
    let player = res.controller;
    let options = outside(state, res, filter);
    if options.is_empty() {
        return None;
    }
    res.awaiting = Some(AwaitingOp::OutsideTheGame { reveal });
    Some(Pending::ChooseCards {
        player,
        options,
        min: u8::from(!may),
        max: 1,
        prompt: ChoicePrompt::Wish,
        total: None,
    })
}

/// Shows the card to everybody if the text says so, and puts it into its
/// owner's hand.
pub(super) fn answered(
    state: &mut GameState,
    res: &Resolution,
    chosen: Option<ObjectId>,
    reveal: bool,
) {
    let Some(card) = chosen.filter(|&card| {
        state
            .object(card)
            .is_some_and(|card| card.zone == Zone::OutsideGame)
    }) else {
        return;
    };
    let player = res.controller;
    if reveal {
        state.journal.record(GameEvent::Revealed {
            player,
            cards: vec![card],
        });
    }
    let _ = state.move_object(
        card,
        ZoneLocation::Hand(player),
        ZonePosition::Top,
        Cause::Effect,
    );
}

/// Asks for one of the two cards: for the first where another card has a
/// different name, and for the second among those.
pub(super) fn ask_for_two(
    state: &GameState,
    res: &mut Resolution,
    filter: &'static Filter,
    first: Option<ObjectId>,
) -> Option<Pending> {
    let cards = outside(state, res, filter);
    let name = |card: ObjectId| state.object(card).map(|card| card.characteristics().name);
    let options: Vec<ObjectId> = cards
        .iter()
        .copied()
        .filter(|&card| match first {
            Some(first) => name(card) != name(first),
            None => cards.iter().any(|&other| name(other) != name(card)),
        })
        .collect();
    if options.is_empty() {
        super::remembered::note_captured_empty(res);
        return None;
    }
    res.awaiting = Some(AwaitingOp::TwoFromOutside { filter, first });
    Some(Pending::ChooseCards {
        player: res.controller,
        options,
        min: u8::from(first.is_some()),
        max: 1,
        prompt: ChoicePrompt::Wish,
        total: None,
    })
}

/// Takes one answer. With the second card both are shown to every player.
pub(super) fn one_of_two(
    state: &mut GameState,
    res: &mut Resolution,
    filter: &'static Filter,
    first: Option<ObjectId>,
    card: ObjectId,
) -> Option<Pending> {
    let Some(first) = first else {
        return ask_for_two(state, res, filter, Some(card));
    };
    let cards = vec![first, card];
    res.subject.note_captured_ids(&cards);
    state.journal.record(GameEvent::Revealed {
        player: res.controller,
        cards,
    });
    None
}
