//! Creatures put onto the battlefield blocking (`Effect::JoinBlock`,
//! CR 509.4).

use super::{Resolution, wave15b};
use crate::state::GameState;
use crate::zone::Zone;
use baylee_cards_dsl::{DefinedObjects, TargetSpec};
use baylee_core::ids::{PlayerId, TargetRef};
use baylee_core::types::TypeSet;

/// Each of `creatures` that its controller may have block `attacker` does.
/// What restricts the declaration of blockers is not asked (CR 509.4b).
pub(super) fn join(
    state: &mut GameState,
    res: &Resolution,
    creatures: DefinedObjects,
    attacker: TargetSpec,
) {
    let Some(TargetRef::Object(attacker)) = wave15b::resolve_spec_host(state, res, attacker) else {
        return;
    };
    // CR 509.4a: a creature that no longer attacks is blocked by nobody.
    let Some(defending) = state
        .combat
        .defender_of(attacker.object)
        .and_then(|defender| crate::combat::blocking_player(state, defender))
    else {
        return;
    };
    let defends = |player: PlayerId| state.turn_members(defending).any(|head| head == player);
    let creatures: Vec<_> = wave15b::resolve_defined_objects(state, res, creatures)
        .into_iter()
        .filter(|creature| {
            state.object(creature.object).is_some_and(|object| {
                let types = object.characteristics().types;
                object.zone == Zone::Battlefield
                    && types.contains(TypeSet::CREATURE)
                    && !types.contains(TypeSet::BATTLE)
                    && defends(object.controller)
                    && !state.combat.is_attacking(creature.object)
            })
        })
        .collect();
    for creature in creatures {
        state.enter_blocking(creature.object, attacker.object);
        // CR 702.22h: what blocks one creature of a band blocks each of them.
        for mate in state.combat.band_mates(attacker.object) {
            state.enter_blocking(creature.object, mate);
        }
    }
}
