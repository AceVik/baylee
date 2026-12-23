//! "The next [filter] spell you cast this turn ..."
//! (`Duration::UntilNextMatchingSpell`): an effect waits for that spell, and
//! casting it is what ends the wait (CR 601.2i), whatever the effect did for
//! the cast.

use baylee_cards_dsl::{Duration, Filter, Modifier};
use baylee_core::ids::{EffectId, ObjectId, SeatSet};

use super::Resolution;
use crate::effects::{ContinuousEffect, EffectFilter, EffectOrigin};
use crate::state::GameState;

/// Registers `modifier` for the resolving player's next spell matching
/// `filter`. It ends with the turn if no such spell is cast.
///
/// "You cast" is kept with the filter, so that nothing that reads the effect
/// can give it to another player's spell. A permission to cast names its
/// player itself and is asked of a card, which may be another player's.
pub(super) fn register(
    state: &mut GameState,
    res: &Resolution,
    filter: &'static Filter,
    modifier: Modifier,
) {
    let caster = (!is_permission(modifier)).then(|| {
        let mut caster = SeatSet::new();
        caster.insert(res.controller);
        caster
    });
    let filter = if crate::eval::filter_reads_chosen_subtype(filter) {
        let chosen = res.rule_context().resolved_subtype.or_else(|| {
            state
                .object(res.source)
                .and_then(|source| source.chosen_subtype)
        });
        let Some(subtype) = chosen else { return };
        EffectFilter::DslWithSubtype(filter, subtype, caster)
    } else {
        caster.map_or(EffectFilter::Dsl(filter), |caster| {
            EffectFilter::DslControlledBy(filter, caster)
        })
    };
    let timestamp = state.next_timestamp();
    state.effects.register(ContinuousEffect {
        id: EffectId::new(0),
        source: (res.source != ObjectId::NO_SOURCE).then_some(res.source),
        controller: res.controller,
        origin: EffectOrigin::NextMatchingSpell,
        layer: modifier.layer(),
        timestamp,
        duration: Duration::UntilEndOfTurn,
        filter,
        modifier,
    });
    state.invalidate_projections();
}

/// Whether what `modifier` says was used up by casting the spell: what it
/// cost, when it could be cast. Anything else is said of the spell itself.
fn is_about_the_cast(modifier: Modifier) -> bool {
    crate::casting::is_spell_cost_modifier(modifier) || is_permission(modifier)
}

/// Whether `modifier` says when or for what a card may be cast.
fn is_permission(modifier: Modifier) -> bool {
    matches!(
        modifier,
        Modifier::GrantFlash { .. } | Modifier::MayCastWithAltCost { .. }
    )
}

/// Ends the wait of `spent`, the effects that waited for `spell`: what they
/// say of the spell itself ("has cascade") holds for it from now on.
pub(crate) fn hand_over(state: &mut GameState, spell: ObjectId, spent: &[EffectId]) {
    let kept: Vec<ContinuousEffect> = state
        .effects
        .iter()
        .filter(|fx| spent.contains(&fx.id) && !is_about_the_cast(fx.modifier))
        .cloned()
        .collect();
    state.effects.remove_where(|fx| spent.contains(&fx.id));
    if kept.is_empty() {
        return;
    }
    for fx in kept {
        let filter = EffectFilter::object(state, spell);
        state.effects.register(ContinuousEffect {
            origin: EffectOrigin::Resolution,
            filter,
            ..fx
        });
    }
    state.invalidate_projections();
    state.refresh_characteristics();
}
