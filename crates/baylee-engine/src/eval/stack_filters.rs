//! Stack predicates retain the kind and source of the original ability.
use super::{Filter, GameObject, GameState, PlayerId, RuleContext};
use crate::object::{AbilityLoc, ObjectKind, Rider};
use baylee_cards_dsl::AbilityDef;
use baylee_core::ids::AbilityRef;

/// The ability `object` is on the stack, or nothing for a spell.
fn on_stack(object: &GameObject) -> Option<AbilityLoc> {
    (object.kind == ObjectKind::AbilityOnStack)
        .then_some(object.ability)
        .flatten()
}

/// The definition a printed ability on the stack was put there by.
fn definition(object: &GameObject, ability: AbilityLoc) -> Option<&AbilityDef> {
    object
        .own_abilities
        .as_ref()
        .and_then(|list| list.get(ability.index as usize))
}

/// A loyalty ability, printed or gained: one with a loyalty symbol in its
/// cost (CR 606.2), whatever else its permanent may activate.
pub(super) fn is_loyalty_ability(state: &GameState, object: &GameObject) -> bool {
    let Some(ability) = on_stack(object) else {
        return false;
    };
    if object.riders.contains(&Rider::GrantedActivated) {
        return crate::effects::granted_definition(state, ability.index)
            .is_some_and(|granted| matches!(granted.definition, AbilityDef::Loyalty { .. }));
    }
    matches!(
        definition(object, ability),
        Some(AbilityDef::Loyalty { .. })
    )
}

/// Whether the ability's source matches `filter`.
fn source_matches(
    filter: &Filter,
    state: &GameState,
    object: &GameObject,
    ability: AbilityLoc,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    // CR 113.7a: live information while this incarnation remains, otherwise LKI.
    let identity = state.recorded_ability_source(object.id).or_else(|| {
        object.riders.iter().find_map(|rider| match rider {
            Rider::AbilitySourceVersion(version) => Some(baylee_core::ids::DamageSourceRef {
                object: ability.source,
                version: *version,
            }),
            _ => None,
        })
    });
    identity
        .and_then(|source| state.source_object(source))
        .is_some_and(|source| super::matches_with_context(filter, state, source, you, context))
}

pub(super) fn activated_source_matches(
    filter: &Filter,
    state: &GameState,
    object: &GameObject,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let Some(ability) = on_stack(object) else {
        return false;
    };
    let activated = object.riders.contains(&Rider::GrantedActivated)
        || definition(object, ability).is_some_and(|definition| match definition {
            AbilityDef::Activated { .. }
            | AbilityDef::ModalActivated { .. }
            | AbilityDef::ActivatedConditional { .. }
            | AbilityDef::Loyalty { .. } => true,
            // COMPAT(rules_revision 6): below it a printed unearth or encore
            // ability was not taken for the activated ability it is
            // (CR 702.84a, CR 702.141a).
            AbilityDef::Unearth { .. } | AbilityDef::Encore { .. } => state.rules_revision >= 6,
            _ => false,
        });
    activated && source_matches(filter, state, object, ability, you, context)
}

/// "Target activated or triggered ability from a … source".
pub(super) fn ability_source_matches(
    filter: &Filter,
    state: &GameState,
    object: &GameObject,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    on_stack(object)
        .is_some_and(|ability| source_matches(filter, state, object, ability, you, context))
}

/// "Target triggered ability [from a … source]". A keyword, a grant and an
/// effect put a triggered ability on the stack without a printed place of its
/// own; an activated one granted the same way says that it was activated. A
/// copy of a triggered ability is one (CR 707.10).
pub(super) fn triggered_source_matches(
    filter: &Filter,
    state: &GameState,
    object: &GameObject,
    you: PlayerId,
    context: RuleContext,
) -> bool {
    let Some(ability) = on_stack(object) else {
        return false;
    };
    let triggered = !object.riders.contains(&Rider::GrantedActivated)
        && (ability.index == AbilityRef::SYNTHETIC
            || crate::choice::granted_slot(ability.index).is_some()
            || definition(object, ability).is_some_and(|definition| {
                matches!(
                    definition,
                    AbilityDef::Triggered { .. }
                        | AbilityDef::ModalTriggered { .. }
                        | AbilityDef::SagaChapter { .. }
                        | AbilityDef::Echo { .. }
                        | AbilityDef::Ward { .. }
                        | AbilityDef::WardWaterbend { .. }
                        | AbilityDef::Champion { .. }
                )
            }));
    triggered
        && (matches!(filter, Filter::Any)
            || source_matches(filter, state, object, ability, you, context))
}
