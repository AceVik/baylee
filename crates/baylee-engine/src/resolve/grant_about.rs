//! An ability a creature gains about one exiled card
//! (`Effect::GrantAboutRemembered`): "whenever this creature deals combat
//! damage to a player, copy the exiled card".

use baylee_cards_dsl::{Duration, Modifier, TargetSpec};

use super::Resolution;
use crate::state::GameState;

/// What `target` names gains `ability`, about the one card that is remembered.
///
/// The effect that grants it has that card for its source, so the ability
/// knows it as the object it was granted by, and several abilities of one
/// creature each know their own. The link on the card ends when the card
/// leaves exile (CR 400.7); its acquisition is a number no ability printed on
/// the creature or copied to it has, so none of those finds the card.
pub(super) fn grant(
    state: &mut GameState,
    res: &Resolution,
    target: TargetSpec,
    ability: &'static baylee_cards_dsl::AbilityDef,
) {
    let Some(card) = res
        .subject
        .remembered()
        .and_then(<[_]>::first)
        .map(|card| card.reference)
        .filter(|card| super::subjects::is_current(state, *card))
    else {
        return;
    };
    let modifier = Modifier::GrantTriggeredDefinition(ability);
    let gaining = match target {
        TargetSpec::EventObject => super::subjects::event(state, res).into_iter().collect(),
        _ => super::zones::spec_objects(state, res, target)
            .into_iter()
            .filter_map(|id| state.source_identity(id))
            .collect::<Vec<_>>(),
    };
    for creature in gaining {
        if !super::subjects::is_current(state, creature)
            || state
                .object(creature.object)
                .is_none_or(|o| o.zone != crate::zone::Zone::Battlefield)
        {
            continue;
        }
        let filter = crate::effects::EffectFilter::ObjectIs(creature.object, creature.version);
        if !crate::permanent_guards::permits_resolution_effect(
            state,
            filter,
            modifier,
            res.controller,
        ) {
            continue;
        }
        let timestamp = state.next_timestamp();
        if let Some(exiled) = state.object_mut(card.object) {
            exiled.riders.push(crate::object::Rider::LinkedExile {
                source: creature,
                acquisition: timestamp,
            });
        }
        state.effects.register(crate::effects::ContinuousEffect {
            id: baylee_core::ids::EffectId::new(0),
            source: Some(card.object),
            controller: res.controller,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration: Duration::Indefinitely,
            filter,
            modifier,
        });
    }
}

/// The exiled card the resolving ability was granted about.
pub(super) fn card(
    state: &GameState,
    res: &Resolution,
) -> Option<baylee_core::ids::DamageSourceRef> {
    let card = super::granted_source(state, res.on_stack)?;
    let creature = super::subjects::source(state, res)?;
    let object = state.object(card.object)?;
    (object.version == card.version
        && object.zone == crate::zone::Zone::Exile
        && object.riders.iter().any(|rider| {
            matches!(rider, crate::object::Rider::LinkedExile { source, .. } if *source == creature)
        }))
    .then_some(card)
}
