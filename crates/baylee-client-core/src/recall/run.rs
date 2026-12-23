//! A run: several equal triggers waiting at once, answered with one draft.
//!
//! Nothing here is a memory. The player has just said what each of them
//! does, saw what it comes to, and sent it; [`Plan`] gives those answers to
//! the questions as they come, one by one, and stops at the first that is
//! not one of them. [`Order`] is how the client knows how many wait. Both
//! end with the turn: what is left of them then was not about the next one.

use super::Subject;
use super::verdict::{Given, Kind, Question};
use crate::interaction::Interaction;
use crate::triggerorder::sheet::key_of;
use baylee_core::ids::ObjectId;
use baylee_engine::choice::Pending;
use baylee_view::OrderedTrigger;
use std::collections::VecDeque;

/// The triggers a player has put in order and that will still ask for a
/// target, the next to go on the stack first (CR 603.3b, 603.3d).
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Order {
    turn: u32,
    waiting: VecDeque<Option<Subject>>,
}

impl Order {
    /// Read off the question that was answered: `top_first` is the answer,
    /// and what resolves first goes on the stack last.
    #[must_use]
    pub fn answered(rows: &[OrderedTrigger], top_first: &[ObjectId], turn: u32) -> Self {
        Self {
            turn,
            waiting: top_first
                .iter()
                .rev()
                .filter_map(|handle| rows.iter().find(|row| row.handle == *handle))
                .filter(|row| row.asks_targets)
                .map(key_of)
                .collect(),
        }
    }

    /// The question of a `subject` stands now. Answers how many of the same
    /// wait, this one included, and forgets those before it. One question
    /// calls this once.
    pub fn arrive(&mut self, subject: Subject, turn: u32) -> usize {
        let at = self.waiting.iter().position(|s| *s == Some(subject));
        let Some(at) = at.filter(|_| self.turn == turn) else {
            self.waiting.clear();
            return 1;
        };
        self.waiting.drain(..=at);
        1 + self.waiting.iter().filter(|s| **s == Some(subject)).count()
    }
}

/// The rest of a run the player has answered.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Plan {
    subject: Subject,
    turn: u32,
    /// One answer for each question that follows.
    rest: VecDeque<Given>,
}

impl Plan {
    /// The answers after the first, `None` when there are none.
    #[must_use]
    pub fn new(subject: Subject, turn: u32, rest: impl IntoIterator<Item = Given>) -> Option<Self> {
        let rest: VecDeque<Given> = rest.into_iter().collect();
        (!rest.is_empty()).then_some(Self {
            subject,
            turn,
            rest,
        })
    }

    /// The answer to the question that stands, if it belongs to this run and
    /// can still be given. A trigger of another kind between two of these is
    /// the player's and leaves the run as it is; what is refused ends it
    /// ([`Self::is_over`]).
    pub fn give(
        &mut self,
        question: Option<Question>,
        i: &Interaction,
        turn: u32,
    ) -> Option<Given> {
        if self.turn != turn {
            self.rest.clear();
        }
        let Some(question) = question else {
            if !matches!(i.pending(), Pending::ChooseTargets { .. }) {
                self.rest.clear();
            }
            return None;
        };
        if question.subject != self.subject {
            return None;
        }
        let given = self.rest.pop_front()?;
        let fits = match (question.kind, given) {
            (Kind::Target { .. }, Given::Target(pick)) => i.offers_pick(pick),
            (Kind::Target { optional }, Given::No) => optional,
            _ => false,
        };
        if !fits {
            self.rest.clear();
            return None;
        }
        Some(given)
    }

    /// Whether nothing is left to give.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.rest.is_empty()
    }
}
