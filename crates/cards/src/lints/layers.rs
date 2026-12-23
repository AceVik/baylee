//! Layers, and the doors an ability is granted through.

use super::*;
use crate::dsl::effect::Amount;

/// Every `(layer, modifier)` pair a continuous effect inside this effect
/// states, the wrappers included.
///
/// The recursion is the one [`swept_filters`] does and for the same reason —
/// a continuous effect inside a conditional is still a continuous effect,
/// and the pool has exactly one of those (Jin-Gitaxias's kicked half). Both
/// ask [`Effect::branches`] which effects those are, rather than listing
/// them: the pair this lint is about appears in one variant, and every other
/// variant is either a carrier or has nothing to say, so the one arm covers
/// both cases.
pub(super) fn declared_layers(effect: &Effect) -> Vec<(Layer, Modifier)> {
    // The early return is exact rather than a shortcut: a continuous effect
    // carries no branches, so there is nothing under it to walk.
    if let Effect::CreateContinuousEffect {
        layer, modifier, ..
    } = effect
    {
        return vec![(*layer, *modifier)];
    }
    if let Effect::Vote { options, .. } = effect {
        return options
            .iter()
            .flat_map(|opt| opt.effects.iter().flat_map(declared_layers))
            .collect();
    }
    if let Effect::ReflexiveModal {
        ability: AbilityDef::ModalTriggered { modes, .. },
        ..
    } = effect
    {
        return modes
            .iter()
            .flat_map(|mode| mode.effects.iter().flat_map(declared_layers))
            .collect();
    }
    let (then, otherwise) = effect.branches();
    then.iter()
        .chain(otherwise)
        .flat_map(declared_layers)
        .collect()
}

/// A continuous effect declared on a layer its modifier does not belong to
/// (CR 613.1).
///
/// Returns `(declared, derived, modifier)`, which is what a failure has to
/// print: the modifier names the effect, and the two layers say which way
/// round the disagreement is.
///
/// This is the lint that lets [`crate::dsl::static_ability!`] take two
/// arguments. The layer is a function of the modifier — "all permanents are
/// artifacts" is layer 4 whatever a card says — so
/// [`Modifier::layer`](crate::dsl::Modifier::layer) is the one answer and a
/// hand-written literal is free to disagree with it. Measured over the whole
/// pool before the derivation existed: 108 pairings, 25 modifiers, no
/// modifier on two layers. That is what makes the table trustworthy and this
/// sweep is what keeps it so, including for the raw literals that stay raw.
pub(super) fn layer_fault(ability: &AbilityDef) -> Option<(Layer, Layer, Modifier)> {
    let from_static = match ability {
        AbilityDef::Static(sa) => vec![(sa.layer, sa.modifier)],
        _ => Vec::new(),
    };
    from_static
        .into_iter()
        .chain(
            branches(ability)
                .into_iter()
                .flat_map(|branch| branch.effects.iter().flat_map(declared_layers)),
        )
        .find(|(declared, modifier)| *declared != modifier.layer())
        .map(|(declared, modifier)| (declared, modifier.layer(), modifier))
}

/// An amount that counts a power, a toughness or a hand size
/// ([`PtCount::Of`](crate::dsl::PtCount::Of)) and is not known to do without
/// powers, toughnesses and what only a resolution knows.
///
/// The count is made while powers and toughnesses are being worked out
/// (CR 613.4a), so one of them read here would be whatever the last refresh
/// left. A list of what is known to be safe rather than of what is not: a new
/// amount is refused until somebody has looked.
pub(super) fn counted_size_fault(ability: &AbilityDef) -> Option<&'static Amount> {
    let of_static = match ability {
        AbilityDef::Static(sa) => Some(sa.modifier),
        _ => None,
    };
    let found = std::cell::Cell::new(None);
    for modifier in of_static.into_iter().chain(
        branches(ability)
            .into_iter()
            .flat_map(|branch| branch.effects.iter().flat_map(declared_layers))
            .map(|(_, modifier)| modifier),
    ) {
        modifier.any_counted_amount(&|amount| {
            let fault = !counts_without_sizes(amount);
            if fault {
                found.set(Some(amount));
            }
            fault
        });
    }
    found.get()
}

fn counts_without_sizes(amount: &Amount) -> bool {
    match amount {
        Amount::Devotion { .. }
        | Amount::HighestOpponentHandSize
        | Amount::CardsDrawnThisTurn(_)
        | Amount::YourSpeed => true,
        Amount::CountOf { filter, .. }
        | Amount::TotalManaValueInZone { filter, .. }
        | Amount::DistinctCardTypesInZone { filter, .. } => !asks_for_a_size(filter),
        _ => false,
    }
}

/// Whether a filter asks for a power or a toughness.
fn asks_for_a_size(filter: &Filter) -> bool {
    match filter {
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(asks_for_a_size),
        Filter::Not(inner) => asks_for_a_size(inner),
        Filter::ToughnessAtMost(_)
        | Filter::ToughnessAtLeast(_)
        | Filter::PowerAtLeast(_)
        | Filter::PowerAtMost(_)
        | Filter::PowerLessThanSourcePower
        | Filter::ToughnessLessThanSourcePower
        | Filter::PowerAtMostSourcePower
        | Filter::PowerAtMostAmount(_)
        | Filter::PowerAtLeastAmount(_)
        | Filter::PowerEqualsAmount(_)
        | Filter::ToughnessEqualsAmount(_)
        | Filter::PowerEqualsChosenNumber
        | Filter::ToughnessEqualsChosenNumber => true,
        _ => false,
    }
}

/// Where an effect list an ability resolves through came from.
///
/// A reflexive trigger can arrive through any door an effect list can, and a
/// sweep that knows one of them reports a clean pool having read part of
/// it. That is how the CR 605.1 sweeps were found blind to grants. The
/// discriminant indexes the per-door counts a sweep holds its floor
/// against.
#[derive(Clone, Copy, Debug)]
pub(super) enum Door {
    /// Printed on the card or token.
    Printed = 0,
    /// Granted by an [`AbilityDef::Static`].
    Static = 1,
    /// Granted by an [`Effect::CreateContinuousEffect`] as a list resolves.
    Effect = 2,
    /// Granted by a [`CopyMod::Grant`](crate::dsl::ability::CopyMod::Grant)
    /// inside a copy clause.
    Copy = 3,
}

/// Appends `(effects, goes on the stack, door)` for every ability a modifier grants.
pub(super) fn push_granted_lists(
    modifier: &Modifier,
    door: Door,
    lists: &mut Vec<(&'static [Effect], bool, Door)>,
) {
    match modifier {
        Modifier::GrantActivated {
            effects,
            mana_ability,
            ..
        } => lists.push((effects, !*mana_ability, door)),
        Modifier::GrantTriggered { effects, .. }
        | Modifier::GrantTriggeredUpToOne { effects, .. } => lists.push((effects, true, door)),
        Modifier::GrantActivatedDefinition(ab) | Modifier::GrantTriggeredDefinition(ab) => {
            lists.extend(
                resolving_lists(ab)
                    .into_iter()
                    .map(|(effects, stack, _)| (effects, stack, door)),
            );
        }
        Modifier::GrantStatic { modifier, .. } => push_granted_lists(modifier, door, lists),
        _ => {}
    }
}

/// Every effect list an ability can resolve through, whether it resolves
/// off the stack, and the door it came through.
///
/// A list is on the stack unless it is a mana ability, printed or granted
/// (CR 605.3b). That is the one question [`reflexive_fault_in`] needs
/// answered about where a list came from. The `match` is exhaustive with no
/// wildcard for the reason [`branches`] gives.
pub(super) fn resolving_lists(ability: &AbilityDef) -> Vec<(&'static [Effect], bool, Door)> {
    use crate::dsl::ability::CopyMod;
    let mut lists: Vec<(&'static [Effect], bool, Door)> = Vec::new();
    match ability {
        AbilityDef::Spell { effects, .. }
        | AbilityDef::Triggered { effects, .. }
        | AbilityDef::Loyalty { effects, .. }
        | AbilityDef::SagaChapter { effects, .. } => lists.push((effects, true, Door::Printed)),
        AbilityDef::Activated {
            effects,
            mana_ability,
            ..
        }
        | AbilityDef::ActivatedConditional {
            effects,
            mana_ability,
            ..
        } => lists.push((effects, !*mana_ability, Door::Printed)),
        AbilityDef::ModalSpell { modes, .. }
        | AbilityDef::Modal { modes, .. }
        | AbilityDef::ModalTriggered { modes, .. } => {
            lists.extend(modes.iter().map(|m| (m.effects, true, Door::Printed)));
        }
        AbilityDef::ModalActivated {
            modes,
            mana_ability,
            ..
        } => {
            lists.extend(
                modes
                    .iter()
                    .map(|m| (m.effects, !*mana_ability, Door::Printed)),
            );
        }
        AbilityDef::Static(rule) => {
            push_granted_lists(&rule.modifier, Door::Static, &mut lists);
        }
        AbilityDef::CopyOnEnter { mods, .. } | AbilityDef::CopyOnEnterUntilEot { mods, .. } => {
            for m in *mods {
                match m {
                    CopyMod::Grant(modifier) => {
                        push_granted_lists(modifier, Door::Copy, &mut lists);
                    }
                    CopyMod::GrantAbility(granted) => {
                        lists.extend(
                            resolving_lists(granted)
                                .into_iter()
                                .map(|(effects, stack, _)| (effects, stack, Door::Copy)),
                        );
                    }
                    _ => {}
                }
            }
        }
        AbilityDef::Unimplemented
        | AbilityDef::StartYourEngines
        | AbilityDef::Ward { .. }
        | AbilityDef::WardWaterbend { .. }
        | AbilityDef::Toxic { .. }
        | AbilityDef::Prepared { .. }
        | AbilityDef::Echo { .. }
        | AbilityDef::Unearth { .. }
        | AbilityDef::Encore { .. }
        | AbilityDef::PerExtraTargetCost(_)
        | AbilityDef::Splice { .. }
        | AbilityDef::Awaken { .. }
        | AbilityDef::Champion { .. }
        | AbilityDef::Replacement(_)
        | AbilityDef::Suspend { .. } => {}
    }
    // The effect door, read off every list already found, including the
    // ones this loop adds: a granted ability may itself grant one.
    let mut i = 0;
    while i < lists.len() {
        let (effects, ..) = lists[i];
        let mut seen = 0_usize;
        Effect::walk(effects, &mut seen, &mut |effect| {
            if let Effect::CreateContinuousEffect { modifier, .. } = effect {
                push_granted_lists(modifier, Door::Effect, &mut lists);
            }
        });
        i += 1;
    }
    lists
}

/// Copiable exception abilities, including those within resolving copy effects.
pub(super) fn copiable_grants(ability: &AbilityDef) -> Vec<&'static AbilityDef> {
    use crate::dsl::ability::CopyMod;
    let mut found = Vec::new();
    let mut read = |mods: &'static [CopyMod]| {
        found.extend(mods.iter().filter_map(|m| match m {
            CopyMod::GrantAbility(granted) => Some(*granted),
            _ => None,
        }));
    };
    if let AbilityDef::CopyOnEnter { mods, .. } | AbilityDef::CopyOnEnterUntilEot { mods, .. } =
        ability
    {
        read(mods);
    }
    for (effects, ..) in resolving_lists(ability) {
        let mut seen = 0;
        Effect::walk(effects, &mut seen, &mut |effect| match effect {
            Effect::CreateTokenCopyOfTarget { mods, .. }
            | Effect::CreateTokenCopyOfSource { mods }
            | Effect::CreateTokenCopyOfEquipped { mods, .. }
            | Effect::CreateTokenCopy { mods, .. }
            | Effect::CreateTokenCopyOfDeparted { mods, .. }
            | Effect::ChooseAndCreateTokenCopy { mods, .. }
            | Effect::CopyTargetSpell { mods }
            | Effect::CopySpellOrAbility { mods, .. }
            | Effect::BecomeCopyOfTarget { mods, .. }
            | Effect::BecomeCopy { mods, .. }
            | Effect::BecomeCopyUntilYourNextTurn { mods, .. } => read(mods),
            _ => {}
        });
    }
    found
}
