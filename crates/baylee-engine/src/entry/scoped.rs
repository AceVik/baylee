//! Counters an instruction gives to what enters while it is carried out
//! ([`baylee_cards_dsl::Effect::EntersWith`]).

use baylee_cards_dsl::{CounterKind, Filter};
use baylee_core::ids::{ObjectId, PlayerId};

use super::Entries;
use crate::state::GameState;
use crate::zone::Zone;

/// One open instruction.
#[derive(Clone, Copy, Debug, Hash)]
pub(crate) struct EntersWith {
    /// The spell or ability on the stack it belongs to: with it gone
    /// (CR 800.4a) nothing enters this way any more.
    pub(crate) on_stack: ObjectId,
    /// Who carries it out.
    pub(crate) controller: PlayerId,
    pub(crate) filter: &'static Filter,
    pub(crate) kind: CounterKind,
    pub(crate) count: u16,
}

impl Entries {
    pub(crate) fn open_counters(&mut self, scope: EntersWith) {
        self.scoped_counters.push(scope);
    }

    /// Ends the innermost instruction of `on_stack`, and whatever a departed
    /// player's ability left open.
    pub(crate) fn close_counters(&mut self, on_stack: ObjectId) {
        if let Some(at) = self
            .scoped_counters
            .iter()
            .rposition(|scope| scope.on_stack == on_stack)
        {
            self.scoped_counters.truncate(at);
        }
    }
}

/// Whether anything that enters now may get counters this way.
pub(super) fn any(state: &GameState) -> bool {
    state
        .entries
        .scoped_counters
        .iter()
        .any(|scope| open(state, scope))
}

/// The counters `prospective`, which is as it would be on the battlefield
/// (CR 614.12), enters with.
pub(super) fn counters_for(
    state: &GameState,
    prospective: &crate::object::GameObject,
) -> Vec<(CounterKind, u16)> {
    state
        .entries
        .scoped_counters
        .iter()
        .filter(|scope| {
            open(state, scope)
                && crate::eval::matches(
                    scope.filter,
                    state,
                    prospective,
                    scope.controller,
                    scope.on_stack,
                )
        })
        .map(|scope| (scope.kind, scope.count))
        .collect()
}

fn open(state: &GameState, scope: &EntersWith) -> bool {
    state
        .object(scope.on_stack)
        .is_some_and(|object| object.zone == Zone::Stack)
}
