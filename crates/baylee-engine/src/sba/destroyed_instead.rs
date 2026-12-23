//! "If … would be destroyed, instead …" of a continuous effect
//! (`Modifier::InsteadOfDestruction`, CR 614.1a).
//!
//! Applied after regeneration and a shield counter and before umbra armor,
//! an order the permanent's controller could choose (CR 616.1); the game
//! asks for it only between the replacements `damage_clearing` knows.

use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::event::Cause;
use crate::state::GameState;
use baylee_cards_dsl::{DestructionInstead, Duration, KeywordSet, Modifier};
use baylee_core::ids::{EffectId, ObjectId};

/// Replaces the destruction of `id`, if an effect does.
pub(super) fn replace(state: &mut GameState, id: ObjectId) -> bool {
    if !state.effects.may_change_player_or_sba_rules() {
        return false;
    }
    let Some(object) = state.object(id) else {
        return false;
    };
    let version = object.version;
    let Some((instead, source, controller)) = state.effects.iter().find_map(|fx| {
        let Modifier::InsteadOfDestruction(instead) = fx.modifier else {
            return None;
        };
        crate::effects::applies_to(state, fx, object).then_some((instead, fx.source, fx.controller))
    }) else {
        return false;
    };
    match instead {
        DestructionInstead::RemoveCountersAndHeal(kind) => {
            let counters = object.counters.get(kind);
            crate::replacement::remove_counters(state, id, kind, counters);
            if let Some(object) = state.object_mut(id) {
                object.damage = 0;
                object.deathtouched = false;
            }
        }
        DestructionInstead::SacrificeSourceForIndestructible => {
            // A source that can't be sacrificed stays; the rest happens.
            if let Some(source) = source {
                let _ = state.sacrifice_object(source, Cause::Effect);
            }
            let modifier = Modifier::AddKeyword(KeywordSet::INDESTRUCTIBLE);
            let timestamp = state.next_timestamp();
            state.effects.register(ContinuousEffect {
                id: EffectId::new(0),
                source,
                controller,
                origin: EffectOrigin::Resolution,
                layer: modifier.layer(),
                timestamp,
                duration: Duration::UntilEndOfTurn,
                filter: EffectFilter::ObjectIs(id, version),
                modifier,
            });
        }
    }
    state.invalidate_projections();
    true
}
