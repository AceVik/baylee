//! Descriptive buckets for unresolved roles. A shape is not a compatibility
//! decision. Multiple abilities stay together rather than picking one.
use super::super::{
    AbilityDef, ActivationLimit, ActivationTiming, ActivationZone, Amount, CardIndex, CostPart,
    Effect, ManaCost, Trigger, front,
};

pub(super) fn producer(id: CardIndex) -> &'static str {
    let Some(abilities) = front(id) else {
        return "unread_or_multiface";
    };
    match abilities {
        [_, _, ..] => "multiple_abilities",
        [
            AbilityDef::Spell {
                effects,
                condition,
                targets,
                second_targets,
                third_targets,
            },
        ] => {
            if condition.is_some() {
                return "spell_conditional";
            }
            if targets.is_some() || second_targets.is_some() || third_targets.is_some() {
                return "spell_targeted";
            }
            match *effects {
                [
                    Effect::CreateTokenN {
                        amount: Amount::Fixed(2..),
                        ..
                    },
                ] => "spell_fixed_multiple",
                [
                    Effect::CreateTokenN {
                        amount: Amount::IfCondition { .. },
                        ..
                    }
                    | Effect::IfCondition { .. },
                ] => "spell_conditional",
                [Effect::CreateTokenN { .. }] => "spell_other_count",
                [Effect::CreateToken { .. }] => "spell_single",
                [_, _, ..] => "spell_multiple_effects",
                _ => "spell_other",
            }
        }
        [AbilityDef::Triggered { trigger, .. }] => match trigger {
            Trigger::EntersBattlefield(_) => "etb_trigger",
            Trigger::Dies(_) => "death_trigger",
            _ => "other_trigger",
        },
        [AbilityDef::Activated { .. }] => "activation",
        _ => "unknown",
    }
}

pub(super) fn outlet(id: CardIndex) -> &'static str {
    let Some(abilities) = front(id) else {
        return "unread_or_multiface";
    };
    let [
        AbilityDef::Activated {
            cost,
            targets,
            second_targets,
            third_targets,
            zone,
            timing,
            limit,
            cost_reduction,
            ..
        },
    ] = abilities
    else {
        return if abilities.len() > 1 {
            "multiple_abilities"
        } else {
            "unknown"
        };
    };
    if cost
        .parts
        .iter()
        .any(|p| matches!(p, CostPart::SacrificeX(_)))
    {
        return "sacrifice_x";
    }
    let targeted = targets.is_some() || second_targets.is_some() || third_targets.is_some();
    let mana = cost.mana != ManaCost::ZERO;
    match cost.parts {
        [CostPart::Sacrifice(_)] if mana && targeted => "sacrifice_mana_target",
        [CostPart::Sacrifice(_)] if mana => "sacrifice_mana",
        [CostPart::Sacrifice(_)] if targeted => "sacrifice_target",
        [CostPart::Sacrifice(_)] => {
            if *zone == ActivationZone::Battlefield
                && *timing == ActivationTiming::InstantSpeed
                && *limit == ActivationLimit::Unlimited
                && cost_reduction.is_none()
            {
                "sacrifice_filter"
            } else {
                "sacrifice_other_activation"
            }
        }
        [CostPart::SacrificeSelf] => "sacrifice_self",
        parts if parts.iter().any(|p| matches!(p, CostPart::Sacrifice(_))) => {
            "sacrifice_extra_costs"
        }
        _ => "other_activation",
    }
}

#[test]
fn producer_shapes_separate_spells_triggers_and_activations() {
    use baylee_core::generated::index::{
        GOBLIN_INSTIGATOR, GRISMOLD_THE_DREADSOWER, KRENKO_S_COMMAND, PITILESS_PLUNDERER,
        WITCH_S_OVEN,
    };
    assert_eq!(producer(KRENKO_S_COMMAND), "spell_fixed_multiple");
    assert_eq!(producer(GOBLIN_INSTIGATOR), "etb_trigger");
    assert_eq!(producer(PITILESS_PLUNDERER), "death_trigger");
    assert_eq!(producer(WITCH_S_OVEN), "activation");
    assert_eq!(producer(GRISMOLD_THE_DREADSOWER), "multiple_abilities");
}

#[test]
fn outlet_shapes_keep_costs_and_targets_distinct() {
    use baylee_core::generated::index::{
        ATTRITION, BLASTING_STATION, COPPER_LEAF_ANGEL, CORRUPTED_HARVESTER, GOBLIN_BOMBARDMENT,
        WITCH_S_OVEN,
    };
    assert_eq!(outlet(CORRUPTED_HARVESTER), "sacrifice_mana");
    assert_eq!(outlet(ATTRITION), "sacrifice_mana_target");
    assert_eq!(outlet(GOBLIN_BOMBARDMENT), "sacrifice_target");
    assert_eq!(outlet(WITCH_S_OVEN), "sacrifice_extra_costs");
    assert_eq!(outlet(COPPER_LEAF_ANGEL), "sacrifice_x");
    assert_eq!(outlet(BLASTING_STATION), "multiple_abilities");
}
