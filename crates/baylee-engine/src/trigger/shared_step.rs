//! A shared step is a single event. An ability that refers to the player
//! whose step it is can trigger for each appropriate head (CR 805.4d).
use super::{Firing, PendingTrigger, condition_matches, triggered_parts};
use crate::object::Rider;
use crate::state::GameState;
use baylee_cards_dsl::{
    AbilityDef, Amount, Condition, Effect, Filter, PlayerRel, TargetReq, TargetSpec, Trigger,
};
use baylee_core::ids::{ObjectId, PlayerId};

fn is_step(trigger: &Trigger) -> bool {
    matches!(
        trigger,
        Trigger::StepBegin { .. } | Trigger::StepBeginChosenOpponent { .. }
    )
}

/// Check the intervening condition after binding the individual player.
/// The first head may fail a hand-size check that the second one meets.
pub(super) fn for_collection(
    state: &GameState,
    ability: &'static AbilityDef,
) -> Option<Firing<'static>> {
    let mut firing = triggered_parts(ability)?;
    // "When this creature enters, if [colour] was spent to cast it"
    // cannot ask for targets when that condition is false (CR 603.4).
    // The effect itself checks it again on resolution.
    // COMPAT(rules_revision 9): these entries only checked on resolution.
    if state.rules_revision >= 9
        && let AbilityDef::Triggered {
            trigger: Trigger::ETB,
            condition: None,
            targets: Some(_),
            effects:
                [
                    Effect::IfCondition {
                        condition:
                            check @ Condition::AmountAtLeast(Amount::ManaColorSpentToCast(_), 1),
                        otherwise: [],
                        ..
                    },
                ],
            ..
        } = ability
    {
        firing.condition = Some(*check);
    }
    // COMPAT(rules_revision 9): "draw ... if" was checked at damage too.
    if state.rules_revision >= 9 && super::printed_conditions::draw_if(ability).is_some() {
        firing.condition = None;
    }
    if state.shared_turns() && is_step(firing.trigger) {
        firing.condition = None;
    }
    Some(firing)
}

fn refers_to_player(relation: PlayerRel) -> bool {
    matches!(relation, PlayerRel::ActivePlayer | PlayerRel::EventPlayer)
}

fn reads_filter(filter: &Filter) -> bool {
    match filter {
        Filter::ControlledByActivePlayer => true,
        Filter::And(parts) | Filter::Or(parts) => parts.iter().any(reads_filter),
        Filter::Not(inner) => reads_filter(inner),
        _ => false,
    }
}

/// Split off "that player controls" so the target requirement put on
/// the stack can remember that player through resolution and retargeting.
fn active_target_filter(spec: TargetSpec) -> Option<&'static Filter> {
    match spec {
        TargetSpec::Object(Filter::ControlledByActivePlayer) => Some(&Filter::Any),
        TargetSpec::Object(Filter::And(
            [other, Filter::ControlledByActivePlayer] | [Filter::ControlledByActivePlayer, other],
        )) => Some(other),
        _ => None,
    }
}

/// A reflexive ability has no step trigger of its own. Kitt Kanto's
/// "that player" still refers to the turn that created the ability.
pub(crate) fn reflexive_target(
    state: &GameState,
    parent: ObjectId,
    mut req: TargetReq,
) -> TargetReq {
    if state.archenemy().is_some()
        && let Some(filter) = active_target_filter(req.spec)
        && let Some(player) = stack_subject(state, parent)
    {
        req.spec = TargetSpec::ObjectControlledBy(filter, player);
    }
    req
}

fn reads_target(req: TargetReq) -> bool {
    active_target_filter(req.spec).is_some()
        || matches!(
            req.spec,
            TargetSpec::ObjectOfEventPlayer(_) | TargetSpec::OpponentWithMoreThanActivePlayer(_)
        )
}

pub(crate) fn bind_target(trigger: &PendingTrigger, spec: TargetSpec) -> Option<TargetSpec> {
    let remaining = active_target_filter(spec)?;
    let ability = trigger
        .abilities
        .as_ref()?
        .abilities
        .get(trigger.ability_index as usize)?;
    is_step(triggered_parts(ability)?.trigger).then_some(TargetSpec::ObjectControlledBy(
        remaining,
        trigger.event_player?,
    ))
}

fn reads_amount(amount: &Amount) -> bool {
    match amount {
        Amount::HandSize(who)
        | Amount::LifeTotal(who)
        | Amount::SpellsCastThisTurn(who)
        | Amount::SpellsCastMatchingThisTurn { caster: who, .. }
        | Amount::OtherSpellsCastThisTurn { caster: who, .. } => refers_to_player(*who),
        Amount::CountOf { filter, .. }
        | Amount::BasicLandTypesAmong(filter)
        | Amount::SubtypesAmong { filter, .. } => reads_filter(filter),
        Amount::Half { base, .. } => reads_amount(base),
        Amount::Difference { left, right } => reads_amount(left) || reads_amount(right),
        Amount::UntappedLandsAtTurnStart => true,
        _ => false,
    }
}

fn reads_condition(condition: &Condition) -> bool {
    match condition {
        Condition::Not(inner) => reads_condition(inner),
        Condition::All(parts) | Condition::Any(parts) => parts.iter().any(reads_condition),
        Condition::IsMonarch(who) => refers_to_player(*who),
        Condition::BattlefieldCountAtMost(filter, _) => reads_filter(filter),
        Condition::AmountAtLeast(amount, _) => reads_amount(amount),
        Condition::AmountCompare { left, right, .. } => reads_amount(left) || reads_amount(right),
        _ => false,
    }
}

/// The printed pool uses `ActivePlayer` for "that player" on step triggers,
/// including inside payment alternatives and conditional instructions.
fn reads_effects(effects: &'static [Effect], archenemy: bool) -> bool {
    let mut reads = false;
    Effect::walk(effects, &mut 0, &mut |effect| {
        reads |= match effect {
            Effect::DealDamage {
                target: TargetSpec::Player(who),
                ..
            }
            | Effect::LoseLife { target: who, .. }
            | Effect::Mill { target: who, .. }
            | Effect::GainLifeFor { who, .. }
            | Effect::DrawCardsFor { who, .. }
            | Effect::AddManaFor { who, .. }
            | Effect::AddManaAmountFor { who, .. }
            | Effect::SacrificeFilter { who, .. }
            | Effect::SacrificeAmountForPlayers { who, .. }
            | Effect::DiscardForPlayers { who, .. }
            | Effect::DiscardHand { who }
            | Effect::DiscardRandom { who, .. }
            | Effect::ExileTop { who, .. }
            | Effect::ExileAllButBottom { who, .. }
            | Effect::ReturnChosenToHand { who, .. }
            | Effect::UntapChosenPayingEach { who, .. }
            | Effect::ChangeController {
                new_controller: who,
            }
            | Effect::CreateTokensFor { player: who, .. }
            | Effect::CreateEmblemFor { who, .. }
            | Effect::CantAttackYouNextTurn { players: who }
            | Effect::CantAttackPlayer { who, .. }
            | Effect::MayDoFor { player: who, .. }
            | Effect::PlayerMayPayOr { player: who, .. }
            | Effect::PlayerMayPayLifeOr { player: who, .. }
            | Effect::PlayerMayPayCostOr { player: who, .. }
            | Effect::PlayerMayPayTogether(baylee_cards_dsl::PriceTogether {
                player: who, ..
            })
            | Effect::PayManaToPreventDamage { player: who, .. }
            | Effect::RevealTop { player: who, .. }
            | Effect::RevealTopPlayerMayPutOntoBattlefield { player: who, .. }
            | Effect::ChooseCardEx { chooser: who, .. }
            | Effect::ModifyFilter {
                controlled_by: Some(who),
                ..
            } => refers_to_player(*who),
            Effect::ReflexiveTrigger { targets, .. } if archenemy => {
                targets.is_some_and(reads_target)
            }
            Effect::IfCondition { condition, .. } => reads_condition(condition),
            Effect::ToggleTapAll { filter }
            | Effect::ReturnAllToHand { filter, .. }
            | Effect::PutAllInLibrary { filter, .. }
            | Effect::RemoveAllCountersFilter { filter, .. }
            | Effect::TapAll { filter, .. } => reads_filter(filter),
            Effect::AddCounter { amount, .. } => reads_amount(amount),
            _ => false,
        };
    });
    reads
}

fn reads_player(ability: &AbilityDef, condition: Option<Condition>, archenemy: bool) -> bool {
    condition.as_ref().is_some_and(reads_condition)
        || match ability {
            AbilityDef::Triggered {
                effects,
                targets,
                second_targets,
                third_targets,
                ..
            } => {
                reads_effects(effects, archenemy)
                    || [*targets, *second_targets, *third_targets]
                        .into_iter()
                        .flatten()
                        .any(reads_target)
            }
            AbilityDef::ModalTriggered { modes, .. } => modes.iter().any(|mode| {
                reads_effects(mode.effects, archenemy) || mode.targets.is_some_and(reads_target)
            }),
            _ => false,
        }
}

fn matches_player(
    state: &GameState,
    t: &PendingTrigger,
    trigger: &Trigger,
    player: PlayerId,
) -> bool {
    match trigger {
        Trigger::StepBeginChosenOpponent { .. } => {
            state
                .object(t.source)
                .and_then(crate::object::GameObject::chosen_opponent_for_rules)
                == Some(player)
        }
        Trigger::StepBegin { whose, .. } => match whose {
            PlayerRel::You => player == t.controller,
            PlayerRel::EachOtherPlayer => player != t.controller,
            PlayerRel::ControllerOfAttached => {
                crate::eval::controller_of_attached(state, t.source) == Some(player)
            }
            PlayerRel::EnchantedPlayer => {
                crate::eval::enchanted_player(state, t.source) == Some(player)
            }
            _ => true, // The step matcher already checked opponent status for the team.
        },
        _ => false,
    }
}

/// A read-only view for the second head's condition. Ordinary games,
/// unconditional triggers and a captain's own rules need no projection.
pub(crate) fn for_condition(state: &GameState, player: Option<PlayerId>) -> Option<Box<GameState>> {
    let player = player.filter(|&p| p != state.turn.active || state.archenemy().is_some())?;
    let mut projected = Box::new(state.clone());
    projected.per_turn.other_head.step_subject = Some(player);
    Some(projected)
}

pub(super) fn bind_players(state: &GameState, triggers: &mut Vec<PendingTrigger>) {
    let mut other_views = [None, None, None, None];
    let mut additional = Vec::new();
    triggers.retain_mut(|t| {
        let Some(ability) = t
            .abilities
            .as_ref()
            .and_then(|list| list.abilities.get(t.ability_index as usize))
        else {
            return true;
        };
        let Some(firing) = triggered_parts(ability).filter(|f| is_step(f.trigger)) else {
            return true;
        };
        let multiple = reads_player(ability, firing.condition, state.archenemy().is_some());
        let mut keep = false;
        for player in state.turn_members(state.turn.active) {
            if !matches_player(state, t, firing.trigger, player) {
                continue;
            }
            if firing.condition.is_some() {
                let view = if player == state.turn.active && state.archenemy().is_none() {
                    state
                } else {
                    let slot = &mut other_views[usize::from(player.get())];
                    if slot.is_none() {
                        *slot = for_condition(state, Some(player));
                    }
                    slot.as_deref().unwrap_or(state)
                };
                let mut context = crate::eval::live_context(view, t.source);
                context.text = t.text;
                if !condition_matches(
                    view,
                    firing.condition,
                    t.controller,
                    context,
                    t.source_version,
                    None,
                ) {
                    continue;
                }
            }
            if keep {
                let mut next = t.clone();
                next.event_player = Some(player);
                additional.push(next);
            } else {
                t.event_player = Some(player);
                keep = true;
            }
            if !multiple || firing.once_per_turn {
                break;
            }
        }
        keep
    });
    triggers.extend(additional);
}

/// The stack copy keeps this identity even if the source leaves play.
pub(crate) fn stack_subject(state: &GameState, on_stack: ObjectId) -> Option<PlayerId> {
    if !state.shared_turns() {
        return None;
    }
    let object = state.object(on_stack)?;
    let ability = object
        .own_abilities
        .as_ref()?
        .get(object.ability?.index as usize)?;
    if !is_step(triggered_parts(ability)?.trigger) {
        return None;
    }
    object.riders.iter().find_map(|rider| match rider {
        Rider::EventPlayer(player) => Some(*player),
        _ => None,
    })
}
