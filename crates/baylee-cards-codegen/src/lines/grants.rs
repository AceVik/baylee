//! Activated costs granted by otherwise unshaped abilities.

use baylee_cards_dsl::AbilityDef;

/// The activated cost granted by a static, copy clause or spell body.
/// These otherwise unshaped abilities use [`super::LineShape::Grant`].
///
/// Abilities with an existing shape (activated, triggered, saga) retain their
/// own sentence even when their resolving effects also grant an ability.
pub(super) fn granted_cost(ability: &AbilityDef) -> Option<baylee_cards_dsl::Cost> {
    use baylee_cards_dsl::{CopyMod, Modifier};
    let cost = |modifier: &Modifier| match modifier {
        Modifier::GrantActivated { cost, .. } => Some(*cost),
        _ => None,
    };
    match ability {
        AbilityDef::Static(rule) => cost(&rule.modifier),
        AbilityDef::CopyOnEnter { mods, .. } | AbilityDef::CopyOnEnterUntilEot { mods, .. } => {
            mods.iter().find_map(|m| match m {
                CopyMod::Grant(modifier) => cost(modifier),
                CopyMod::GrantAbility(
                    AbilityDef::Activated { cost, .. }
                    | AbilityDef::ActivatedConditional { cost, .. }
                    | AbilityDef::ModalActivated { cost, .. },
                ) => Some(*cost),
                _ => None,
            })
        }
        AbilityDef::Spell { effects, .. } => {
            let mut found = None;
            baylee_cards_dsl::effect::Effect::walk(effects, &mut 0, &mut |effect| {
                if found.is_none()
                    && let baylee_cards_dsl::effect::Effect::CreateContinuousEffect {
                        modifier, ..
                    } = effect
                {
                    found = cost(modifier);
                }
            });
            found
        }
        _ => None,
    }
}

/// Keyword grant phrase when an otherwise unshaped static grants `Encore` or
/// `Embalm` (`Modifier::GrantsEncoreManaCost`, `Modifier::GrantsEmbalmManaCost`).
pub(super) fn grants_keyword(ability: &AbilityDef) -> Option<&'static str> {
    use baylee_cards_dsl::Modifier;
    match ability {
        AbilityDef::Static(rule) => match rule.modifier {
            Modifier::GrantsEncoreManaCost => Some("has encore"),
            Modifier::GrantsEmbalmManaCost => Some("has embalm"),
            _ => None,
        },
        _ => None,
    }
}

/// Is this line the "Max speed — …" sentence of this conditional grant?
///
/// Max speed is a static ability that gives the object the ability after the
/// dash while its controller's speed is 4 (CR 702.178a). So the line keeps the
/// shape of what it grants while the definition has the shape of a grant, and
/// only the condition brings the two together.
pub(super) fn max_speed_fits(ability: &AbilityDef, line: &str) -> bool {
    let AbilityDef::Static(rule) = ability else {
        return false;
    };
    rule.condition == Some(baylee_cards_dsl::Condition::MaxSpeed)
        && granted_cost(ability).is_some_and(|cost| {
            super::without_reminder(line)
                .strip_prefix("Max speed — ")
                .is_some_and(|granted| {
                    super::ability_colon(granted).is_some() && super::cost_fits(&cost, granted)
                })
        })
}
