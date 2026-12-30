//! CR 805.9. Siren's Call and Maddening Imp refer to one active
//! player. A target like Nettling Imp's already identifies that player.
use super::{AwaitingOp, Pending, Resolution};
use crate::state::{
    DelayedAction, DelayedTrigger, DelayedTriggerSpec, GameState, RememberedContext,
};
use baylee_cards_dsl::{Effect, Filter, Modifier, PlayerRel};
use baylee_core::ids::PlayerId;

fn reads_active(filter: &Filter) -> bool {
    match filter {
        Filter::ControlledByActivePlayer => true,
        Filter::And(parts) => parts.iter().any(reads_active),
        _ => false,
    }
}

pub(super) fn choose(state: &GameState, res: &mut Resolution, op: Effect) -> Option<Pending> {
    if !matches!(op, Effect::CreateContinuousEffect { modifier: Modifier::AttacksEachCombat, filter, .. } if reads_active(filter))
        || res.chosen_player.is_some()
        || state.per_turn.other_head.step_subject.is_some()
    {
        return None;
    }
    let options: Vec<_> = state.turn_members(state.turn.active).collect();
    if options.len() <= 1 {
        res.chosen_player = options.first().copied();
        return None;
    }
    // The usual choice continuation advances one instruction on resume.
    res.effects.insert(
        res.pc,
        Effect::ChoosePlayerFrom {
            among: PlayerRel::ActivePlayer,
        },
    );
    res.awaiting = Some(AwaitingOp::ChoosePlayerFrom);
    Some(Pending::ChoosePlayer {
        player: res.controller,
        options,
    })
}

pub(super) fn controller(
    state: &GameState,
    res: &Resolution,
    filter: &Filter,
) -> Option<Vec<PlayerId>> {
    (state.archenemy().is_some() && reads_active(filter))
        .then(|| res.chosen_player.map(|player| vec![player]))
        .flatten()
}

fn destruction(effects: &[Effect]) -> bool {
    matches!(effects, [Effect::DestroyAll { filter, .. }] if reads_active(filter))
}

/// Bind "that player" to the delayed instruction, even if the primary leaves.
pub(super) fn remember(
    state: &mut GameState,
    res: &Resolution,
    effects: &'static [Effect],
) -> bool {
    if !destruction(effects) {
        return false;
    }
    let Some(player) = res.chosen_player else {
        return false;
    };
    state.delayed.push(DelayedTrigger {
        controller: res.controller,
        when: crate::state::DelayedWhen::NextEndStep,
        action: DelayedAction::GeneralTrigger(Box::new(DelayedTriggerSpec {
            source: res.source,
            source_version: super::source_version(state, res).unwrap_or_default(),
            effects,
            text: res.text,
            condition: None,
            targets: None,
            remembered: Some(RememberedContext {
                player: Some(player),
                ..Default::default()
            }),
            related_objects: Vec::new(),
        })),
    });
    true
}

pub(super) fn delayed_player(state: &GameState, res: &Resolution) -> Option<PlayerId> {
    if state.archenemy().is_none() || !destruction(&res.effects) {
        return None;
    }
    state
        .object(res.on_stack)?
        .riders
        .iter()
        .find_map(|r| match r {
            crate::object::Rider::EventPlayer(p) => Some(*p),
            _ => None,
        })
}
