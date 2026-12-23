//! Instructions that ask several questions and act once, when the last one is
//! answered: one suspended operation for all of them, and one way back in for
//! every kind of answer.
//!
//! Package d2-3.

use baylee_cards_dsl::CounterKind;
use baylee_core::ids::ObjectId;

use super::{
    AwaitingOp, Flow, HeldChoice, Resolution, counter_kinds, finish_choice, group_choice,
    next_choice, subjects,
};
use crate::state::GameState;

/// Where such an instruction stands while it waits for an answer.
#[derive(Clone, Debug, Hash)]
pub enum Asking {
    /// `Effect::ChooseThenAllAtOnce`.
    Group(group_choice::Choosing),
    /// `Effect::CounterForEachKind`.
    CounterForEachKind(counter_kinds::ForEachKind),
    /// `Effect::SpreadCounterKind`.
    SpreadCounterKind(counter_kinds::Spread),
}

/// What came back.
#[derive(Clone, Copy)]
pub(super) enum Answer<'a> {
    YesNo(bool),
    Objects(&'a [ObjectId]),
    Counter(CounterKind),
    /// The player who was asked has left the game (CR 800.4f).
    Gone,
}

impl Asking {
    /// What earlier players have chosen and everybody may know.
    pub(super) fn held_choices(&self, state: &GameState) -> Vec<HeldChoice> {
        match self {
            Self::Group(choosing) => choosing.held_choices(state),
            Self::CounterForEachKind(_) | Self::SpreadCounterKind(_) => Vec::new(),
        }
    }
}

/// Goes on with the suspended instruction, if it is one of these.
pub(super) fn answered(
    state: &mut GameState,
    res: &mut Resolution,
    answer: Answer<'_>,
) -> Option<Flow> {
    let Some(AwaitingOp::Asking(asking)) = res
        .awaiting
        .take_if(|op| matches!(op, AwaitingOp::Asking(_)))
    else {
        return None;
    };
    let since = state.journal.last_seq();
    let next = match *asking {
        Asking::Group(choosing) => group_choice::resume(state, res, choosing, answer),
        Asking::CounterForEachKind(kinds) => {
            counter_kinds::resume_for_each(state, res, kinds, answer)
        }
        Asking::SpreadCounterKind(spread) => {
            counter_kinds::resume_spread(state, res, &spread, answer)
        }
    };
    Some(match next {
        Some(pending) => next_choice(state, res, since, pending),
        None => finish_choice(state, res, since),
    })
}

/// Goes on without the player who was asked and has left.
pub fn departed(state: &mut GameState, res: &mut Resolution) -> Flow {
    subjects::begin_resume(state, res);
    let flow = answered(state, res, Answer::Gone).unwrap_or(Flow::Complete);
    subjects::flush(state, res);
    flow
}
