//! Targets their spell's or ability's controller does not choose: an opponent
//! ("target creature of an opponent's choice"), the defending player, the
//! first target's controller.
//!
//! What may be targeted is still asked of the controller (hexproof, "an
//! opponent controls"); only who answers the question is another.

use super::{CardLookup, Engine, EngineError, LoopDetection, PlanKind};
use crate::choice::Pending;
use crate::eval;
use crate::text_changes::RuleContext;
use crate::trigger::PendingTrigger;
use baylee_cards_dsl::{TargetChooser, TargetReq, TargetSpec};
use baylee_core::ids::{ObjectId, PlayerId};

/// Whether an opponent chooses among what they themselves control ("target
/// creature of an opponent's choice they control").
pub(crate) const fn they_control(req: TargetReq) -> bool {
    matches!(
        (req.chooser, req.spec),
        (TargetChooser::Opponent, TargetSpec::ObjectOfEventPlayer(_))
    )
}

/// Such a requirement once it is known who chooses.
pub(crate) const fn controlled_by(mut req: TargetReq, opponent: PlayerId) -> TargetReq {
    if let TargetSpec::ObjectOfEventPlayer(filter) = req.spec {
        req.spec = TargetSpec::ObjectControlledBy(filter, opponent);
    }
    req
}

impl<L: CardLookup, D: LoopDetection> Engine<L, D> {
    /// The requirement as the choosing opponent of this activation has it. The
    /// ability keeps it on the stack, so on resolution the target must still
    /// be theirs (CR 608.2b).
    pub(super) fn of_the_choosing_opponent(&self, req: TargetReq) -> TargetReq {
        match self.activation_target_choice.opponent {
            Some(opponent) if they_control(req) => controlled_by(req, opponent),
            _ => req,
        }
    }

    /// Has the activator name the opponent who chooses among what they
    /// control, before their options are read. An opponent who controls too
    /// few cannot be named. `None` while that question stands.
    ///
    /// # Errors
    /// No opponent controls enough.
    pub(super) fn ask_choosing_opponent(
        &mut self,
        req: TargetReq,
        activator: PlayerId,
        context: RuleContext,
        wall_only: bool,
        plan: impl FnOnce() -> PlanKind,
    ) -> Result<Option<TargetReq>, EngineError> {
        if !they_control(req) {
            return Ok(Some(req));
        }
        let least = usize::from(req.min);
        let able: Vec<PlayerId> = self
            .opponents_in_turn_order(activator)
            .into_iter()
            .filter(|&opponent| {
                eval::target_options_in_domain(
                    &controlled_by(req, opponent).spec,
                    &self.state,
                    activator,
                    context,
                    self.activation_x,
                    wall_only,
                )
                .len()
                    >= least
            })
            .collect();
        match able.as_slice() {
            [] => {
                self.activation_x = None;
                Err(EngineError::IllegalAction("no legal targets"))
            }
            [only] => {
                self.activation_target_choice.opponent = Some(*only);
                Ok(Some(controlled_by(req, *only)))
            }
            _ => {
                self.pending_plan = Some(plan());
                self.pending = Pending::ChoosePlayer {
                    player: activator,
                    options: able,
                };
                self.awaiting_answer = true;
                Ok(None)
            }
        }
    }

    /// The controller of an activation's first target, read off the plan for
    /// its second targets.
    pub(super) fn first_target_controller(&self, plan: &PlanKind) -> Result<PlayerId, EngineError> {
        let first = match plan {
            PlanKind::ActivateAbilitySecondTargets { targets, .. } => targets.first(),
            _ => None,
        };
        first
            .and_then(|id| self.state.object(*id))
            .map(|object| object.controller)
            .ok_or(EngineError::IllegalAction(
                "no first target whose controller chooses",
            ))
    }

    /// The opponent who chooses the targets of a trigger being put on the
    /// stack; its controller names one where there are several. `None` while
    /// that question stands.
    pub(super) fn choosing_opponent_of(&mut self, trigger: &PendingTrigger) -> Option<PlayerId> {
        let opponents = self.opponents_in_turn_order(trigger.controller);
        if let Some(named) = self.activation_graveyard.take()
            && opponents.contains(&named)
        {
            return Some(named);
        }
        match opponents.as_slice() {
            // The game is over with nobody left to choose.
            [] => Some(trigger.controller),
            [only] => Some(*only),
            _ => {
                self.pending_plan = Some(PlanKind::ChooseTriggerTargetGroup {
                    source: trigger.source,
                    ability_index: trigger.ability_index,
                    mode: trigger.chosen_mode,
                });
                self.pending = Pending::ChoosePlayer {
                    player: trigger.controller,
                    options: opponents,
                };
                self.awaiting_answer = true;
                None
            }
        }
    }

    /// The player `source` attacks (CR 508.5), its controller where it attacks
    /// nobody any more.
    pub(super) fn defending_chooser(&self, source: ObjectId, controller: PlayerId) -> PlayerId {
        eval::defending_player_of(&self.state, source, controller).unwrap_or(controller)
    }

    /// Who chooses the second or third targets of a trigger already on the
    /// stack, where that is neither its controller nor the event's player.
    pub(super) fn later_trigger_chooser(
        &self,
        on_stack: ObjectId,
        chooser: TargetChooser,
    ) -> PlayerId {
        let object = self
            .state
            .object(on_stack)
            .expect("a trigger that is asking for its targets");
        let controller = object.controller;
        match chooser {
            TargetChooser::DefendingPlayer => {
                let source = object.ability.map_or(on_stack, |ability| ability.source);
                self.defending_chooser(source, controller)
            }
            TargetChooser::FirstTargetController => object
                .targets
                .first()
                .and_then(|id| self.state.object(*id))
                .map_or(controller, |target| target.controller),
            TargetChooser::Opponent => {
                panic!("opponent chooser requires an activation announcement")
            }
            // Chance answers the controller's question (`random_targets`).
            TargetChooser::Controller
            | TargetChooser::ConstrainedController(_)
            | TargetChooser::EventPlayer
            | TargetChooser::AtRandom => controller,
        }
    }
}
