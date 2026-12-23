//! What a group of targets adds up to, for a requirement that limits it
//! ([`TargetReq::with_total_at_most`]).

use baylee_cards_dsl::{Amount, TargetMeasure, TargetReq};
use baylee_core::ids::ObjectId;

use crate::object::{GameObject, Rider};
use crate::state::GameState;

/// What one target counts for, as it is now and in the zone it is in: a
/// creature card's power in a graveyard is the one its own rules text gives it
/// there (CR 604.3), and no power is 0 (CR 208.5).
pub(crate) fn weight(state: &GameState, of: TargetMeasure, id: ObjectId) -> i64 {
    state.object(id).map_or(0, |object| {
        let read = object.characteristics();
        match of {
            TargetMeasure::ManaValue => i64::from(read.mana_value()),
            TargetMeasure::Power => i64::from(read.power.unwrap_or(0)),
        }
    })
}

/// The limit in numbers, where `x` is the X of the spell or ability and
/// `event_amount` the number its trigger recorded.
pub(crate) fn limit(most: &Amount, x: u32, event_amount: Option<u32>) -> i64 {
    match most {
        Amount::Fixed(n) => i64::from(*n),
        Amount::X => i64::from(x),
        Amount::EventAmount => i64::from(event_amount.unwrap_or(0)),
        _ => unreachable!("`with_total_at_most` takes no other limit"),
    }
}

/// The number the triggered ability `obj` recorded with its event.
pub(crate) fn event_amount(obj: &GameObject) -> Option<u32> {
    obj.riders.iter().find_map(|rider| match rider {
        Rider::EventAmount(amount) => Some(*amount),
        _ => None,
    })
}

/// Whether `targets` still keep the limit `req` puts on the spell or ability
/// `obj`; `true` where it puts none.
pub(crate) fn kept(
    state: &GameState,
    obj: &GameObject,
    req: TargetReq,
    targets: &[ObjectId],
) -> bool {
    req.total_at_most().is_none_or(|(of, most)| {
        targets.iter().map(|id| weight(state, of, *id)).sum::<i64>()
            <= limit(most, obj.x_value, event_amount(obj))
    })
}
