//! What becomes of cards found from the top of a library: suspended in exile,
//! counted by their mana value, or only looked at and spoken of afterwards.

use super::{
    Amount, Cause, GameState, ObjectId, PlayerRel, Resolution, TargetSpec, ZoneLocation,
    ZonePosition, amount2, players_of, subjects,
};
use crate::object::Rider;
use crate::zone::Zone;
use baylee_cards_dsl::CounterKind;

/// [`baylee_cards_dsl::Effect::SuspendCard`] (CR 702.62b).
pub(super) fn suspend(
    state: &mut GameState,
    res: &Resolution,
    target: TargetSpec,
    counters: Amount,
) {
    let card = match target {
        TargetSpec::EventObject => {
            subjects::event(state, res).filter(|card| subjects::is_current(state, *card))
        }
        TargetSpec::ThisObject => subjects::moving_source(state, res),
        _ => res
            .targets
            .first()
            .and_then(|&id| subjects::target(state, res, id)),
    };
    let Some(card) = card.filter(|card| {
        state
            .object(card.object)
            .is_some_and(|object| object.zone == Zone::Exile && object.card.is_some())
    }) else {
        return;
    };
    let counters =
        u16::try_from(amount2(&counters, state, res.controller, res)).unwrap_or(u16::MAX);
    if counters > 0 {
        crate::replacement::put_counters_by(
            state,
            res.controller,
            card.object,
            CounterKind::Time,
            counters,
        );
    }
    let has_it = state
        .object(card.object)
        .is_some_and(|object| crate::eval::has_suspend(state, object));
    if !has_it && let Some(object) = state.object_mut(card.object) {
        object.riders.push(Rider::Suspend);
    }
}

/// [`baylee_cards_dsl::Effect::ExileUntilManaValue`]: one card after the other, so the one that
/// reaches the total is the last.
pub(super) fn exile_until_mana_value(
    state: &mut GameState,
    res: &Resolution,
    library: PlayerRel,
    at_least: u16,
) {
    let Some(player) = players_of(library, state, res.controller, res)
        .first()
        .copied()
    else {
        return;
    };
    let mut total = 0_u32;
    while total < u32::from(at_least) {
        let Some(&top) = state.zones.list(ZoneLocation::Library(player)).last() else {
            return;
        };
        let owner = state.object(top).map_or(player, |object| object.owner);
        let _ = state.move_object(
            top,
            ZoneLocation::Exile(owner),
            ZonePosition::Top,
            Cause::Effect,
        );
        match state.object(top) {
            Some(card) if card.zone == Zone::Exile => total += card.characteristics().mana_value(),
            // It cannot leave: the rest cannot be reached either.
            Some(card) if card.zone == Zone::Library => return,
            // Another effect sent it elsewhere: not exiled this way.
            _ => {}
        }
    }
}

/// "Look at the top six cards of your library … from among them": inside a
/// [`baylee_cards_dsl::Effect::CaptureAffected`] the cards looked at are the ones spoken of.
pub(super) fn remember_looked_at(
    state: &GameState,
    res: &mut Resolution,
    library: PlayerRel,
    count: Amount,
) {
    let Some(player) = players_of(library, state, res.controller, res)
        .first()
        .copied()
    else {
        return;
    };
    let count = amount2(&count, state, res.controller, res) as usize;
    let looked: Vec<ObjectId> = state
        .zones
        .list(ZoneLocation::Library(player))
        .iter()
        .rev()
        .take(count)
        .copied()
        .collect();
    res.subject.note_captured_ids(&looked);
}
