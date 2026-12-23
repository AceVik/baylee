//! The remembered cards change zones as one event (`Effect::MoveRemembered`):
//! "each opponent exiles a card from their graveyard".
//!
//! Every player chooses in turn order, and then all the cards move at once
//! (CR 101.4). The choices are the `first` of the capture this stands in.

use std::sync::Arc;

use baylee_cards_dsl::{ChooseMove, Effect};
use baylee_core::ids::{DamageSourceRef, ObjectId};

use super::{AwaitingOp, Resolution, answers, remembered, wave13a};
use crate::choice::Pending;
use crate::state::GameState;

pub(super) fn start(
    state: &mut GameState,
    res: &mut Resolution,
    to: ChooseMove,
    op: Effect,
) -> Option<Pending> {
    let cards = res
        .subject
        .remembered()
        .unwrap_or_default()
        .iter()
        .map(|card| card.reference)
        .collect();
    together(state, res, cards, to, op)
}

/// Moves the cards as one event, once the owner of a commander among them has
/// said where it goes; that answer leads here again. One that has moved
/// meanwhile is another object and stays (CR 400.7).
pub(super) fn together(
    state: &mut GameState,
    res: &mut Resolution,
    cards: Vec<DamageSourceRef>,
    to: ChooseMove,
    op: Effect,
) -> Option<Pending> {
    let ids: Vec<ObjectId> = cards
        .iter()
        .filter(|card| {
            state
                .object(card.object)
                .is_some_and(|object| object.version == card.version)
        })
        .map(|card| card.object)
        .collect();
    let mut planned = Vec::new();
    wave13a::collect_planned_moves(state, res.controller, &ids, to, &mut planned);
    if let Some(pending) = answers::ask_commander_for_selection(
        state,
        res,
        AwaitingOp::MoveTogether { cards, to, op },
        &[],
        &planned,
    ) {
        return Some(pending);
    }
    if matches!(to, ChooseMove::Battlefield { .. }) && ids.len() > 1 {
        state.entries.stage_simultaneous(&ids);
    }
    let pending = wave13a::move_groups_together(
        state,
        res,
        &[(to, ids.clone())],
        (ChooseMove::None, &[]),
        op,
    );
    follow(state, res, &ids);
    pending
}

/// The rest of the instruction still finds what it moved (CR 400.7j).
fn follow(state: &mut GameState, res: &mut Resolution, moved: &[ObjectId]) {
    let Some(list) = &res.subject.remembered_objects else {
        return;
    };
    let mut now = list.to_vec();
    for card in &mut now {
        if moved.contains(&card.reference.object)
            && let Some(object) = state.source_identity(card.reference.object)
        {
            card.reference = object;
        }
    }
    res.subject.remembered_objects = Some(Arc::from(now));
    remembered::sync_state_remembered(state, res);
}
