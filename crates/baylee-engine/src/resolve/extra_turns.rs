//! Extra turns with rules or an ability of their own
//! (`Effect::ExtraTurnWithEndStep`, `Effect::ExtraTurnWith`, CR 500.7).

use super::{Resolution, source_version};
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::state::{DelayedAction, DelayedTrigger, DelayedWhen, GameState};
use baylee_cards_dsl::{Duration, Effect, Filter, Modifier};
use baylee_core::ids::{DamageSourceRef, EffectId, PlayerId};

/// The resolution's controller takes an extra turn after this one. What
/// belongs to that turn waits for it, under whatever turns are created later.
pub(super) fn take(
    state: &mut GameState,
    res: &Resolution,
    during: &'static [Modifier],
    end_step: &'static [Effect],
) {
    let you = res.controller;
    if state.has_left(you) {
        return;
    }
    let version = source_version(state, res).unwrap_or(0);
    let when = DelayedWhen::ExtraTurnPending(state.extra_turns.len());
    if !during.is_empty() {
        state.delayed.push(DelayedTrigger {
            controller: you,
            when,
            action: DelayedAction::RulesForTurn {
                source: DamageSourceRef {
                    object: res.source,
                    version,
                },
                during,
            },
        });
    }
    if !end_step.is_empty() || during.is_empty() {
        state.delayed.push(DelayedTrigger {
            controller: you,
            when,
            action: DelayedAction::Trigger {
                source: res.source,
                source_version: version,
                effects: end_step,
                text: res.text,
            },
        });
    }
    state.extra_turns.push_front(you);
}

/// The rules of the turn that begins hold until it ends.
pub(crate) fn apply_rules(
    state: &mut GameState,
    controller: PlayerId,
    source: DamageSourceRef,
    during: &'static [Modifier],
) {
    for &modifier in during {
        let timestamp = state.next_timestamp();
        state.effects.register(ContinuousEffect {
            id: EffectId::new(0),
            source: Some(source.object),
            controller,
            origin: EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration: Duration::UntilEndOfTurn,
            filter: EffectFilter::Dsl(&Filter::Any),
            modifier,
        });
    }
    state.invalidate_projections();
    state.refresh_characteristics();
}
