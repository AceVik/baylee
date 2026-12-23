//! Costs that are something the payer does and that ask the payer nothing:
//! [`CostPart::Do`]. One place says whether such a cost can be paid and pays
//! it, for a spell, an activated ability and a price at resolution alike.

use super::{Cause, EngineError};
use crate::state::GameState;
use crate::zone::{Zone, ZoneLocation};
use baylee_cards_dsl::{Amount, CostDeed, CostPart};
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
            // The library was counted above, and which permanent grants the
            // ability is known where the ability is planned
            // ([`grantor_is_worn`]).
            CostDeed::Mill(_) | CostDeed::UnattachGrantor => true,
            CostDeed::UnattachSelf => is_worn(state, source),
            // "A cost that involves having that player gain life can't be
            // paid" for a player who can't gain life (CR 119.7).
            CostDeed::OthersGainLife(_) => others(state, player).all(|p| !state.cant_gain_life(p)),
            CostDeed::PayLife(amount) => {
                let life = life_owed(state, player, source, amount);
                life == 0 || state.can_pay_life(player, life)
            }
        })
}

/// The life [`CostDeed::PayLife`] costs now.
fn life_owed(state: &GameState, player: PlayerId, source: ObjectId, amount: &Amount) -> i32 {
    let context = crate::eval::live_context(state, source);
    let life = crate::eval::amount_with_context(amount, state, player, context, None);
    i32::try_from(life).unwrap_or(i32::MAX)
}

/// The parts of a cost as they are owed once it is fixed: an amount of life
/// that the board gives is that much life from here on, and none of it is no
/// part at all.
pub(crate) fn fixed(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    part: CostPart,
) -> Option<CostPart> {
    let CostPart::Do(CostDeed::PayLife(amount)) = part else {
        return Some(part);
    };
    match life_owed(state, player, source, amount) {
        0 => None,
        life => Some(u16::try_from(life).map_or(part, CostPart::PayLife)),
    }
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
        CostDeed::PayLife(amount) => {
            let life = life_owed(state, player, source, amount);
            if life > 0 {
                if !state.can_pay_life(player, life) {
                    return Err(EngineError::IllegalAction("not enough life"));
                }
                state.change_life(player, -life, Cause::Cost);
            }
        }
        CostDeed::OthersGainLife(n) => {
            for other in others(state, player).collect::<Vec<_>>() {
                state.change_life(other, i32::from(n), Cause::Cost);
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
