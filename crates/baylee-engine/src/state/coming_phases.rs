//! What a turn still has before it once an effect added a phase or a step to
//! it (CR 500.8 to 500.10), and what holds in the added combat phase alone.

use std::hash::{Hash, Hasher};

use baylee_cards_dsl::Filter;
use baylee_core::ids::{DamageSourceRef, PlayerId};

use crate::object::GameObject;
use crate::state::GameState;
use crate::text_changes::RuleContext;
use crate::turn::Phase;

/// A phase of this turn that is still to come.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ComingPhase {
    /// Which phase.
    pub phase: Phase,
    /// A beginning phase that is an upkeep step and nothing else (CR 500.10).
    pub upkeep_alone: bool,
    /// What "that combat" names in [`crate::state::DelayedWhen::ThatCombat`].
    pub mark: Option<u32>,
    /// Who alone may attack in it.
    pub attackers: Option<AttackersOnly>,
}

impl From<Phase> for ComingPhase {
    fn from(phase: Phase) -> Self {
        Self {
            phase,
            upkeep_alone: false,
            mark: None,
            attackers: None,
        }
    }
}

/// A phase as it always was is hashed as it always was.
impl Hash for ComingPhase {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.phase.hash(h);
        if self.upkeep_alone {
            h.write_u16(791);
        }
        if let Some(mark) = self.mark {
            (792_u16, mark).hash(h);
        }
        if let Some(attackers) = &self.attackers {
            (793_u16, attackers).hash(h);
        }
    }
}

/// "Only these creatures can attack during that combat phase." It changes a
/// rule and no creature, so one that matches later is one of them too
/// (CR 611.2c).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub enum AttackersOnly {
    /// Creatures that match, as this player sees them.
    Matching(&'static Filter, PlayerId, RuleContext),
    /// These, as the objects they were.
    These(Vec<DamageSourceRef>),
}

impl AttackersOnly {
    /// Whether `creature` is one of them.
    #[must_use]
    pub fn allows(&self, state: &GameState, creature: &GameObject) -> bool {
        match self {
            Self::Matching(filter, you, context) => {
                crate::eval::matches_with_context(filter, state, creature, *you, *context)
            }
            Self::These(those) => those.contains(&DamageSourceRef {
                object: creature.id,
                version: creature.version,
            }),
        }
    }
}

/// The added steps of this turn, and what the phase now under way has of its
/// own. Says nothing in a hash as long as a turn is the usual one.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct AddedSteps {
    /// This beginning phase has no draw step.
    pub upkeep_alone: bool,
    /// Who alone may attack in this combat phase.
    pub attackers: Option<AttackersOnly>,
    /// The upkeep steps.
    pub upkeeps: StepsOfAKind,
    /// The end steps.
    pub end_steps: StepsOfAKind,
}

/// A turn's steps of one kind.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct StepsOfAKind {
    /// Those begun this turn.
    pub begun: u32,
    /// Those that still follow the one now under way (CR 500.9).
    pub to_come: u32,
}

impl StepsOfAKind {
    /// Whether another one follows, which is then no longer to come.
    pub fn another(&mut self) -> bool {
        let another = self.to_come > 0;
        self.to_come = self.to_come.saturating_sub(1);
        another
    }
}

impl Hash for AddedSteps {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if self.upkeep_alone {
            h.write_u16(794);
        }
        if let Some(attackers) = &self.attackers {
            (795_u16, attackers).hash(h);
        }
        for (tag, steps) in [(796_u16, self.end_steps), (797, self.upkeeps)] {
            if steps.begun > 1 || steps.to_come > 0 {
                (tag, steps.begun, steps.to_come).hash(h);
            }
        }
    }
}
