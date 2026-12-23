//! A target whose restriction the spell's own optional cost replaces
//! (`Filter::ByOptionalCost`).

use super::additional_payment_capacity_for;
use crate::state::GameState;
use baylee_cards_dsl::{AbilityDef, CardDef, Filter, TargetReq, TargetSpec};
use baylee_core::ids::{ObjectId, PlayerId};

/// What `spec` asks for without the optional cost, and what with it.
pub(crate) const fn by_optional_cost(spec: TargetSpec) -> Option<(TargetSpec, TargetSpec)> {
    match spec.announced_filter() {
        Some(Filter::ByOptionalCost { ordinary, paid }) => {
            Some((spec.refiltered(ordinary), spec.refiltered(paid)))
        }
        _ => None,
    }
}

/// `spec` without the optional cost, or with it when the player can pay that.
pub(super) fn either_is_reachable(
    (ordinary, paid): (TargetSpec, TargetSpec),
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: Option<(&CardDef, usize)>,
    reachable: impl Fn(TargetSpec) -> bool,
) -> bool {
    let payable = || {
        face.and_then(|(def, index)| def.faces.get(index))
            .is_some_and(|printed| {
                additional_payment_capacity_for(
                    state,
                    player,
                    card,
                    printed,
                    Some(crate::choice::CastModeKind::OptionalCost),
                    &[],
                )
                .is_some()
            })
    };
    reachable(ordinary) || (reachable(paid) && payable())
}

/// Whether the front face's spell has a target with, or without, its optional
/// cost. A spell that asks for the same target both ways is not looked at.
pub(crate) fn announced_targets_reachable(
    state: &GameState,
    def: &CardDef,
    player: PlayerId,
    card: ObjectId,
    pays: bool,
) -> bool {
    def.abilities.iter().all(|ability| {
        let AbilityDef::Spell {
            targets: Some(first),
            ..
        } = ability
        else {
            return true;
        };
        let Some((ordinary, paid)) = by_optional_cost(first.spec) else {
            return true;
        };
        let asked = TargetReq {
            spec: if pays { paid } else { ordinary },
            ..*first
        };
        super::requirement_is_reachable_for(
            Some(asked),
            state,
            player,
            card,
            Some((def, 0)),
            crate::eval::target_domain::walls(Some(asked), None),
        )
    })
}
