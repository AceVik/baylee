//! Targets that stand in a relation to one another, asked one at a time.
//!
//! "Two target creatures controlled by different players" is one instance of
//! the word "target" (CR 115.3), and the question for it would be right for
//! some pairs of its options and wrong for others. So the engine asks for one
//! target after another, each time offering the ones from which the whole
//! group can still be completed, and hands the group to the question the
//! requirement asked once it is there. Nothing after that sees a difference.

use super::{CardLookup, Engine, EngineError, LoopDetection};
use crate::choice::{CastModeKind, Pending, PlayerAction, TargetPrompt};
use crate::eval::related;
use baylee_cards_dsl::{TargetRelation, TargetReq};
use baylee_core::ids::{ObjectId, PlayerId};

/// A target question on its way, one target at a time.
#[derive(Clone, Debug, Hash)]
pub(super) struct RelatedTargets {
    relation: TargetRelation,
    /// Who chooses.
    player: PlayerId,
    /// Everything the requirement offers, and its bounds.
    options: Vec<ObjectId>,
    min: u32,
    max: u32,
    /// What has been named so far.
    chosen: Vec<ObjectId>,
}

impl RelatedTargets {
    /// The question for the whole group, as its requirement asked it.
    fn whole(&self) -> Pending {
        Pending::ChooseTargets {
            player: self.player,
            options: self.options.clone(),
            player_options: Vec::new(),
            min: self.min,
            max: self.max,
            reason: TargetPrompt::Targets,
        }
    }
}

impl<L: CardLookup, D: LoopDetection> Engine<L, D> {
    /// The targets of the group being asked for that are named already.
    pub(super) fn related_chosen(&self) -> Option<&[ObjectId]> {
        self.related.as_deref().map(|asking| &*asking.chosen)
    }

    /// Asks the target question just put for `req` one target at a time, if
    /// `req` relates its targets. Called wherever a requirement's question is
    /// put, once [`related::retain`] has been through its options.
    pub(super) fn relate_targets(&mut self, req: TargetReq) {
        if let Some(relation) = related::relation(req) {
            self.relate_again(relation);
        }
    }

    /// Starts the steps for the target question that stands. `false` where its
    /// options hold no group (a player left with some of them).
    pub(super) fn relate_again(&mut self, relation: TargetRelation) -> bool {
        self.related = None;
        let Pending::ChooseTargets {
            player,
            options,
            min,
            max,
            ..
        } = &self.pending
        else {
            return true;
        };
        let asking = RelatedTargets {
            relation,
            player: *player,
            options: options.clone(),
            min: *min,
            max: *max,
            chosen: Vec::new(),
        };
        self.ask_related(asking).is_none_or(|none| none.min == 0)
    }

    /// Leaves out the first targets of a spell that no second one fits
    /// ("target creature an opponent controls … another target creature that
    /// player controls"): with one of them named the spell can't be cast (CR
    /// 601.2c). A trigger leaves them out where it is put on the stack.
    pub(super) fn retain_partnered(
        &self,
        wizard: &super::cast_wizard::CastWizard,
        first: TargetReq,
        options: &mut Vec<ObjectId>,
    ) {
        // COMPAT(rules_revision 6): before, they were offered, and the answer
        // that named one took the cast back (CR 734.1).
        if self.state.rules_revision < 6 || first.max != 1 || first.count_is_x {
            return;
        }
        // A chosen mode's second question need not belong to its first.
        if matches!(
            wizard.option,
            Some(CastModeKind::Modes(_) | CastModeKind::RepeatedModes(_))
        ) {
            return;
        }
        let Some(second) = self.wizard_second_target_req(wizard) else {
            return;
        };
        if second.min == 0 || !crate::casting::spec_reads_reference(second.spec) {
            return;
        }
        options.retain(|&id| {
            self.wizard_target_options_relative(wizard, &second.spec, Some(id))
                .len()
                >= usize::from(second.min)
        });
    }

    /// Puts the next step, or gives the group back when there is nothing more
    /// to ask: it is full, or no other target fits it.
    fn ask_related(&mut self, asking: RelatedTargets) -> Option<RelatedTargets> {
        let named = u32::try_from(asking.chosen.len()).unwrap_or(u32::MAX);
        if named >= asking.max {
            return Some(asking);
        }
        let options = related::joinable(
            &self.state,
            asking.relation,
            &asking.chosen,
            &asking.options,
            asking.min,
        );
        if options.is_empty() {
            return Some(asking);
        }
        self.pending = Pending::ChooseTargets {
            player: asking.player,
            options,
            player_options: Vec::new(),
            min: u32::from(named < asking.min),
            max: 1,
            reason: TargetPrompt::Targets,
        };
        self.related = Some(Box::new(asking));
        None
    }

    /// Puts the question for the whole group back, for whatever is not an
    /// answer to one step of it. Its relation, if one was being asked for.
    pub(super) fn whole_related(&mut self) -> Option<TargetRelation> {
        let asking = self.related.take()?;
        self.pending = asking.whole();
        Some(asking.relation)
    }

    /// Takes an answer to one step. What comes back is the answer to go on
    /// with, given to the question for the whole group; `None` while another
    /// step stands.
    ///
    /// # Errors
    /// The step's own bounds ([`Pending::answer_fault`]).
    pub(super) fn take_related(
        &mut self,
        action: PlayerAction,
    ) -> Result<Option<PlayerAction>, EngineError> {
        if self.related.is_none() {
            return Ok(Some(action));
        }
        let fault = self.pending.answer_fault(&action);
        let named = match action {
            PlayerAction::ChooseTargets { objects, .. }
            | PlayerAction::ChooseObjects { objects } => objects,
            // Not about a step: a cast taken back.
            other => {
                self.whole_related();
                return Ok(Some(other));
            }
        };
        if let Some(fault) = fault {
            return Err(fault.into());
        }
        let Some(mut asking) = self.related.take().map(|asking| *asking) else {
            return Ok(None);
        };
        // Naming nobody ends an "up to".
        let done = named.is_empty();
        asking.chosen.extend(named);
        let asking = if done {
            asking
        } else if let Some(full) = self.ask_related(asking) {
            full
        } else {
            return Ok(None);
        };
        self.pending = asking.whole();
        Ok(Some(PlayerAction::ChooseTargets {
            objects: asking.chosen,
            players: Vec::new(),
        }))
    }
}
