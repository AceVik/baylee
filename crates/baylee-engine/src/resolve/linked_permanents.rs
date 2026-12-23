//! Permanents that one ability of a source links to it and another one names:
//! "assimilated with [this object]" (CR 701.72c, 607.2).

use baylee_cards_dsl::TargetSpec;
use baylee_core::ids::{DamageSourceRef, ObjectId};

use super::{Resolution, subjects};
use crate::object::Rider;
use crate::state::GameState;

/// The object the resolving ability came from, as it was then: a source that
/// has left still knows what it linked (CR 113.7a).
fn source(state: &GameState, res: &Resolution) -> Option<DamageSourceRef> {
    state
        .recorded_ability_source(res.on_stack)
        .or_else(|| subjects::source(state, res))
}

/// `Effect::LinkPermanent`.
pub(super) fn link(state: &mut GameState, res: &Resolution, target: TargetSpec) {
    let Some(source) = source(state, res) else {
        return;
    };
    let link = Rider::LinkedPermanent(source);
    for id in super::zones::spec_objects(state, res, target) {
        let there = state
            .source_identity(id)
            .is_some_and(|permanent| subjects::on_battlefield(state, permanent));
        if there
            && let Some(object) = state.object_mut(id)
            && !object.riders.contains(&link)
        {
            object.riders.push(link);
        }
    }
}

/// `ZoneSel::LinkedPermanents`, in the order of the battlefield.
pub(super) fn of(state: &GameState, res: &Resolution) -> Vec<ObjectId> {
    let Some(link) = source(state, res).map(Rider::LinkedPermanent) else {
        return Vec::new();
    };
    state
        .battlefield_seen()
        .filter(|&id| {
            state
                .object(id)
                .is_some_and(|object| object.riders.contains(&link))
        })
        .collect()
}
