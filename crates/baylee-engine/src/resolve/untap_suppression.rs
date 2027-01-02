//! Finite untap suppression bound to the affected permanent's incarnation.

use super::{Resolution, subjects, zones};
use crate::{
    effects::{ContinuousEffect, EffectFilter, EffectOrigin},
    state::GameState,
};
use baylee_cards_dsl::{Duration, Filter, Modifier, TargetSpec, UntapHold};
use baylee_core::ids::{EffectId, ObjectId, PlayerId, SeatSet};

/// Permanents of `player` don't untap during the next untap step
/// (`Effect::DontUntapNextUntapStep`).
pub(super) fn hold(
    state: &mut GameState,
    res: &Resolution,
    player: PlayerId,
    filter: &'static Filter,
    hold: UntapHold,
) {
    let (controller, duration) = match hold {
        UntapHold::AllInThatStep => {
            let all = EffectFilter::DslControlledBy(filter, SeatSet::from_iter([player]));
            register(state, res, player, Duration::UntilYourNextUntapStep, all);
            return;
        }
        UntapHold::ThoseInThatStep => (player, Duration::UntilYourNextUntapStep),
        UntapHold::ThoseInTheirStep => (res.controller, Duration::UntilAffectedUntapSteps(1)),
    };
    let context = res.rule_context();
    let those: smallvec::SmallVec<[(ObjectId, u32); 8]> = state
        .battlefield_seen()
        .filter_map(|id| state.object(id))
        .filter(|o| {
            o.controller == player
                && crate::eval::matches_with_context(filter, state, o, res.controller, context)
        })
        .map(|o| (o.id, o.version))
        .collect();
    for (id, version) in those {
        let one = EffectFilter::ObjectIs(id, version);
        register(state, res, controller, duration, one);
    }
}

/// One effect that keeps what `filter` names tapped for `duration`.
fn register(
    state: &mut GameState,
    res: &Resolution,
    controller: PlayerId,
    duration: Duration,
    filter: EffectFilter,
) {
    let timestamp = state.next_timestamp();
    state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: Some(res.source),
        controller,
        origin: EffectOrigin::Resolution,
        layer: Modifier::DoesNotUntap.layer(),
        timestamp,
        duration,
        filter,
        modifier: Modifier::DoesNotUntap,
    });
}

pub(super) fn apply(state: &mut GameState, res: &Resolution, target: TargetSpec, steps: u8) {
    if steps == 0 {
        return;
    }
    let objects: smallvec::SmallVec<[baylee_core::ids::ObjectId; 4]> = if !res.targeted
        && res.targets.is_empty()
        && let TargetSpec::Object(filter) = target
    {
        let context = res.rule_context();
        state
            .battlefield_seen()
            .filter(|&id| {
                state.object(id).is_some_and(|o| {
                    crate::eval::matches_with_context(filter, state, o, res.controller, context)
                })
            })
            .collect()
    } else {
        zones::spec_objects(state, res, target)
            .into_iter()
            .collect()
    };
    for id in objects {
        let reference = if target == TargetSpec::EventObject {
            subjects::event(state, res)
        } else if target == TargetSpec::ThisObject {
            subjects::source(state, res)
        } else {
            subjects::target(state, res, id)
        };
        let Some(reference) = reference.filter(|r| subjects::on_battlefield(state, *r)) else {
            continue;
        };
        register(
            state,
            res,
            res.controller,
            Duration::UntilAffectedUntapSteps(steps),
            EffectFilter::ObjectIs(reference.object, reference.version),
        );
    }
}
