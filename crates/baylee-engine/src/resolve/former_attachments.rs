//! What was attached to a permanent as it left the battlefield
//! (`Effect::CaptureAttachments`, CR 603.10a, 608.2h).

use super::remembered::{RememberedLki, RememberedObject, remember_while};
use super::{Pending, Resolution, matches_in_resolution_with_chars, players_of, subjects, wave15b};
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;
use baylee_cards_dsl::{DefinedObjects, Effect, Filter, PlayerRel, TargetSpec};
use baylee_core::ids::{DamageSourceRef, ObjectId};

pub(super) fn capture(state: &mut GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    let Effect::CaptureAttachments {
        of,
        filter,
        controlled_by,
        then,
    } = op
    else {
        unreachable!("only the capture of attachments is dispatched here")
    };
    remember_while(state, res, then, op, |state, res| {
        worn(state, res, of)
            .into_iter()
            .filter_map(|id| remembered(state, res, id, filter, controlled_by))
            .collect()
    })
}

/// The Auras, Equipment and Fortifications on `of`, or that were on it as it
/// left the battlefield.
fn worn(state: &GameState, res: &Resolution, of: TargetSpec) -> Vec<ObjectId> {
    let host = match of {
        TargetSpec::ThisObject => subjects::source(state, res),
        TargetSpec::EventObject => subjects::event(state, res),
        other => wave15b::resolve_defined_objects(state, res, DefinedObjects::Spec(other))
            .first()
            .copied(),
    };
    let Some(host) = host else {
        return Vec::new();
    };
    if subjects::on_battlefield(state, host) {
        return state
            .battlefield_seen()
            .filter(|id| {
                state
                    .object(*id)
                    .is_some_and(|object| object.attached_to == Some(host.object))
            })
            .collect();
    }
    state
        .journal
        .departure_attachments(host.object, host.version)
        .or_else(|| {
            let (_, worn) = state
                .ltb_attachments
                .iter()
                .rfind(|(other, _)| *other == host.object)?;
            Some(worn.as_slice())
        })
        .map_or_else(Vec::new, <[ObjectId]>::to_vec)
}

/// One attachment as it last was on the battlefield, if it is asked for.
fn remembered(
    state: &GameState,
    res: &Resolution,
    id: ObjectId,
    filter: &'static Filter,
    controlled_by: Option<PlayerRel>,
) -> Option<RememberedObject> {
    let you = res.controller;
    let object = state.object_or_departed(id)?;
    let stays = object.zone == Zone::Battlefield;
    let chars = if stays {
        object.characteristics()
    } else {
        state
            .last_known_characteristics(id)
            .unwrap_or_else(|| GameObject::characteristics(object))
    };
    let controller = if stays {
        object.controller
    } else {
        state.last_known_controller(id)?
    };
    (controlled_by.is_none_or(|who| players_of(who, state, you, res).contains(&controller))
        && matches_in_resolution_with_chars(filter, state, object, chars, you, res, None))
    .then(|| RememberedObject {
        reference: DamageSourceRef {
            object: id,
            version: object.version,
        },
        lki: RememberedLki::from_ltb(object.owner, controller, chars),
    })
}
