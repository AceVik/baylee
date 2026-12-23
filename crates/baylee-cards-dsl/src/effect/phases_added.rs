//! Phases and steps an effect adds to a turn (CR 500.8 to 500.10).

use super::{Amount, Effect};
use crate::filter::Filter;

/// "After this phase, there is an additional …" ([`Effect::AddPhases`]).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub struct PhasesAdded {
    /// What is added, in the order in which it happens.
    pub phases: &'static [AddedPhase],
    /// How many times all of it is added.
    pub times: Amount,
    /// Where it is added.
    pub after: PhasesAfter,
    /// What the card says about "that combat phase", the one it adds.
    pub that_combat: ThatCombat,
}

/// One phase, or the one step that is all there is of it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum AddedPhase {
    /// A combat phase.
    Combat,
    /// A main phase after the first one of the turn.
    Main,
    /// A beginning phase with its untap, upkeep and draw steps.
    Beginning,
    /// "An additional upkeep step": a beginning phase that skips its other
    /// two steps (CR 500.10).
    Upkeep,
}

/// The phase the added ones come after.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum PhasesAfter {
    /// "After this phase".
    ThisPhase,
    /// "After the second main phase this turn" (*World at War*): nothing is
    /// added once that phase is over.
    SecondMain,
}

/// What holds in the combat phase that was added, and in no other.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, crate::Parts)]
pub enum ThatCombat {
    /// Nothing special.
    Plain,
    /// "At the beginning of that combat, …": a delayed triggered ability.
    Begins(&'static [Effect]),
    /// "Only land creatures can attack during that combat phase."
    OnlyMatching(&'static Filter),
    /// "Only the chosen creatures can attack during that combat phase": the
    /// targets of the spell or ability.
    OnlyTargets,
}

impl PhasesAdded {
    /// The instructions of the delayed triggered ability it makes.
    #[must_use]
    pub const fn effects(&self) -> &'static [Effect] {
        match self.that_combat {
            ThatCombat::Begins(effects) => effects,
            ThatCombat::Plain | ThatCombat::OnlyMatching(_) | ThatCombat::OnlyTargets => &[],
        }
    }
}
