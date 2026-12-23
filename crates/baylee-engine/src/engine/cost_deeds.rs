//! Costs that are something the payer does and that ask the payer nothing:
//! [`CostPart::Do`]. One place says whether such a cost can be paid and pays
//! it, for a spell, an activated ability and a price at resolution alike.

use super::{Cause, EngineError};
use crate::state::GameState;
use crate::zone::{Zone, ZoneLocation, ZonePosition};
use baylee_cards_dsl::{CostDeed, CostPart};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId};

/// The deeds among `parts`.
fn deeds(parts: &[CostPart]) -> impl Iterator<Item = CostDeed> {
    parts.iter().filter_map(|part| match part {
        CostPart::Do(deed) => Some(*deed),
        _ => None,
    })
}

/// Whether the permanent that grants the ability is spent by its cost.
pub(crate) fn spends_the_grantor(parts: &[CostPart]) -> bool {
    deeds(parts).any(|deed| deed == CostDeed::UnattachGrantor)
}

/// Whether every [`CostPart::Do`] of one cost can be paid, all of them
/// together. A cost must be paid in full (CR 118.3).
pub(crate) fn payable(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    parts: &[CostPart],
) -> bool {
    if !parts.iter().any(|part| matches!(part, CostPart::Do(_))) {
        return true;
    }
    // Every card the cost takes off the library (CR 701.17b).
    let from_library: usize = parts
        .iter()
        .map(|part| match part {
            CostPart::Do(CostDeed::Mill(n)) | CostPart::ExileTopOfLibrary(n) => usize::from(*n),
            _ => 0,
        })
        .sum();
    state.zones.list(ZoneLocation::Library(player)).len() >= from_library
        && deeds(parts).all(|deed| match deed {
            CostDeed::Mill(_) => true,
            CostDeed::UnattachSelf => is_worn(state, source),
            // Which permanent grants the ability is known where the ability
            // is planned ([`grantor_is_worn`]).
            CostDeed::UnattachGrantor => true,
            // "A cost that involves having that player gain life can't be
            // paid" for a player who can't gain life (CR 119.7).
            CostDeed::OthersGainLife(_) => others(state, player).all(|p| !state.cant_gain_life(p)),
            CostDeed::OpponentGainsLife(_) => !who_may_gain_life(state, player).is_empty(),
            CostDeed::RevealHand | CostDeed::ExileGraveyard => true,
        })
}

/// Whether the granting permanent is attached to the permanent it gives the
/// ability to.
pub(crate) fn grantor_is_worn(
    state: &GameState,
    source: ObjectId,
    grantor: Option<DamageSourceRef>,
) -> bool {
    grantor.is_some_and(|grantor| {
        state.object(grantor.object).is_some_and(|object| {
            object.version == grantor.version
                && object.zone == Zone::Battlefield
                && object.attached_to == Some(source)
        })
    })
}

fn is_worn(state: &GameState, id: ObjectId) -> bool {
    state
        .object(id)
        .is_some_and(|object| object.zone == Zone::Battlefield && object.is_attached())
}

/// The opponents of `player` who can gain life, and so the ones a cost may
/// give it to (CR 119.7).
pub(crate) fn who_may_gain_life(state: &GameState, player: PlayerId) -> Vec<PlayerId> {
    crate::eval::players(baylee_cards_dsl::PlayerRel::Opponent, state, player)
        .unwrap_or_default()
        .into_iter()
        .filter(|&p| !state.has_left(p) && !state.cant_gain_life(p))
        .collect()
}

/// Every other player still in the game, in turn order.
fn others(state: &GameState, player: PlayerId) -> impl Iterator<Item = PlayerId> {
    (0..state.players.len())
        .map(|distance| state.apnap_player(distance))
        .filter(move |p| *p != player && !state.has_left(*p))
}

/// Pays one deed.
pub(crate) fn pay(
    state: &mut GameState,
    player: PlayerId,
    source: ObjectId,
    grantor: Option<DamageSourceRef>,
    deed: CostDeed,
) -> Result<(), EngineError> {
    match deed {
        CostDeed::Mill(n) => {
            let count = usize::from(n);
            if state.zones.list(ZoneLocation::Library(player)).len() < count {
                return Err(EngineError::IllegalAction(
                    "not enough cards in library to mill",
                ));
            }
            state.mill_top(player, count);
        }
        CostDeed::UnattachSelf => unattach(state, source)?,
        CostDeed::UnattachGrantor => {
            let grantor = grantor
                .filter(|g| grantor_is_worn(state, source, Some(*g)))
                .ok_or(EngineError::IllegalAction(
                    "the granting permanent is not attached",
                ))?;
            unattach(state, grantor.object)?;
        }
        CostDeed::OthersGainLife(n) => {
            for other in others(state, player).collect::<Vec<_>>() {
                state.change_life(other, i32::from(n), Cause::Cost);
            }
        }
        CostDeed::OpponentGainsLife(n) => {
            let opponent = who_may_gain_life(state, player).first().copied().ok_or(
                EngineError::IllegalAction("no opponent can gain the life of this cost"),
            )?;
            state.change_life(opponent, i32::from(n), Cause::Cost);
        }
        CostDeed::RevealHand => {
            let cards = state.zones.list(ZoneLocation::Hand(player)).clone();
            state
                .journal
                .record(crate::event::GameEvent::Revealed { player, cards });
        }
        CostDeed::ExileGraveyard => {
            // One event for all of them (CR 603.2c): the caller's batch
            // holds the cost together.
            for card in state.zones.list(ZoneLocation::Graveyard(player)).clone() {
                let owner = state.object(card).map_or(player, |o| o.owner);
                state.move_object(
                    card,
                    ZoneLocation::Exile(owner),
                    ZonePosition::Top,
                    Cause::Cost,
                )?;
            }
        }
    }
    Ok(())
}

/// Moves an attached permanent off what it is attached to (CR 701.3d).
fn unattach(state: &mut GameState, id: ObjectId) -> Result<(), EngineError> {
    if !is_worn(state, id) {
        return Err(EngineError::IllegalAction("the permanent is not attached"));
    }
    let object = state.object_mut(id).expect("read above");
    object.attached_to = None;
    object.set_attached_player(None);
    state.invalidate_projections();
    Ok(())
}
