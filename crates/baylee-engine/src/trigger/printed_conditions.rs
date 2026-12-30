//! Timing of conditions folded into the trigger or its event selector.
//! Only "if" immediately following the event is intervening (CR 603.4).
use crate::{
    object::{GameObject, Rider},
    state::GameState,
};
use baylee_cards_dsl::{AbilityDef, Amount, Condition, Effect, Filter, Trigger, TriggerZone};
use baylee_core::ids::ObjectId;

/// "Draw a card if ..." belongs to the instruction. It can become true
/// after combat damage, while the ability is on the stack.
pub(crate) fn draw_if(ability: &AbilityDef) -> Option<Condition> {
    match ability {
        AbilityDef::Triggered {
            trigger: Trigger::DealsCombatDamageToPlayer(Filter::This),
            condition:
                Some(
                    check @ Condition::AmountAtLeast(
                        Amount::CreaturesEnteredUnderYourControlThisTurn,
                        2,
                    ),
                ),
            effects:
                [
                    Effect::DrawCards {
                        amount: Amount::Fixed(1),
                    },
                ],
            ..
        } => Some(*check),
        _ => None,
    }
}

/// Check the parts of an event selector that can change after the event.
/// The spell's mana value stays fixed even if the spell itself has gone.
pub(crate) fn selector_failed(
    state: &GameState,
    stack: &GameObject,
    source: ObjectId,
    ability: &'static AbilityDef,
) -> Option<bool> {
    if draw_if(ability).is_some() {
        return Some(false);
    }
    let AbilityDef::Triggered {
        trigger,
        zone,
        effects,
        condition: None,
        ..
    } = ability
    else {
        return None;
    };
    let version = || {
        stack
            .riders
            .iter()
            .find_map(|r| match r {
                Rider::TriggerSourceVersion(v) | Rider::AbilitySourceVersion(v) => Some(*v),
                _ => None,
            })
            .or_else(|| state.recorded_ability_source(stack.id).map(|id| id.version))
    };
    match (trigger, zone, *effects) {
        (
            Trigger::DealtDamage(Filter::And([Filter::HasType(types), Filter::This])),
            TriggerZone::Battlefield,
            [
                Effect::SacrificeAmountForPlayers {
                    amount: Amount::EventAmount,
                    ..
                },
            ],
        ) if *types == baylee_core::types::TypeSet::CREATURE => Some(
            !state
                .damage_source(source, version())?
                .characteristics()
                .types
                .contains(*types),
        ),
        (
            Trigger::AttacksAndIsntBlocked(_),
            TriggerZone::Exile,
            [Effect::PutOntoBattlefieldAttacking { .. }],
        ) => Some(!state.object(source).is_some_and(|o| {
            o.zone == crate::zone::Zone::Exile && version().is_none_or(|v| o.version == v)
        })),
        (
            Trigger::SpellCast(Filter::And(
                [
                    Filter::CmcEqualsAmount(Amount::Plus {
                        base: Amount::CountersOnSource(kind),
                        offset: 1,
                    }),
                    Filter::ControlledByYou,
                ],
            )),
            TriggerZone::Battlefield,
            [
                Effect::AddCounter { kind: added, .. },
                Effect::CreateToken { .. },
            ],
        ) if kind == added => {
            let mana_value = stack
                .riders
                .iter()
                .find_map(|r| match r {
                    Rider::EventManaValue(value) => Some(*value),
                    _ => None,
                })
                .or_else(|| {
                    state
                        .object(stack.event_object?)
                        .map(|spell| spell.characteristics().mana_value())
                })?;
            let counters = state.damage_source(source, version())?.counters.get(*kind);
            Some(mana_value != u32::from(counters) + 1)
        }
        _ => None,
    }
}
