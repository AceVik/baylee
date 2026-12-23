//! Ending the turn and the combat phase before their time (CR 725).
//!
//! The instruction only says so ([`Ending`](crate::state::Ending)); the
//! resolution it stands in goes on to its end. Then, in place of the
//! ordinary end of a resolution, what had triggered is dropped and the stack
//! is exiled, the machine performs state-based actions, and the next step
//! begins.

use super::{
    CardLookup, Cause, Engine, ObjectId, ObjectKind, Phase, Step, ZoneLocation, ZonePosition,
};
use crate::state::Ending;

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// CR 725.1a-b and 725.2a-b. `resolving` is the spell or ability that
    /// says it, exiled with the rest.
    pub(super) fn exile_the_stack(&mut self, resolving: ObjectId) {
        // What has triggered up to here never goes on the stack: found, so
        // that the scan stands behind it and a delayed trigger is spent, and
        // then dropped. It has triggered all the same, so one that triggers
        // only once each turn is spent.
        self.queue_new_triggers();
        for dropped in std::mem::take(&mut self.trigger_queue) {
            self.record_trigger_fired(&dropped);
        }
        self.delayed_queue.clear();
        self.state.reflexive.clear();
        self.state.discovered.clear();
        self.state.synthetic_copies.clear();
        self.state
            .delayed
            .retain(|trigger| !matches!(trigger.when, crate::state::DelayedWhen::AsResolutionEnds));
        let mut stack = self.state.zones.list(ZoneLocation::Stack).clone();
        while let Some(top) = stack.pop() {
            self.exile_from_the_stack(top);
        }
        self.apply_pending_face_changes();
        self.end_controlled_resolution(resolving);
    }

    fn exile_from_the_stack(&mut self, id: ObjectId) {
        let Some(object) = self.state.object(id) else {
            return;
        };
        if object.kind == ObjectKind::AbilityOnStack {
            // No card stands for it, so it ceases to exist (CR 725.1b).
            self.state.miracle_trigger_leaves(id);
            self.state.zones.remove(id, ZoneLocation::Stack);
            self.state.remember_damage_source(id);
            let _ = self.state.arena.remove(id);
            return;
        }
        let owner = object.owner;
        if let Some(object) = self.state.object_mut(id) {
            object.kind = ObjectKind::Card;
        }
        let _ = self.state.move_object(
            id,
            ZoneLocation::Exile(owner),
            ZonePosition::Top,
            Cause::Effect,
        );
    }

    /// CR 725.1d and 725.2d: straight to the cleanup step, or out of the
    /// combat phase.
    pub(super) fn step_after_ending(&mut self) -> (Phase, Step) {
        if self.state.ending == Some(Ending::CombatPhase) {
            return self.finish_combat_end();
        }
        if self.state.turn.phase == Phase::Combat {
            self.leave_combat();
        }
        (Phase::Ending, Step::Cleanup)
    }

    /// CR 725.1d-f and 725.2d-f: leaves the current step for the one after
    /// the ended turn or phase. In the cleanup step its turn-based actions
    /// come before anything that has triggered goes on the stack. Says
    /// whether the discard to hand size is asked for.
    pub(super) fn begin_step_after_ending(&mut self) -> bool {
        self.passes = 0;
        self.priority_holder = None;
        self.advance_step();
        let ended = self.state.ending.take();
        ended == Some(Ending::Turn) && self.cleanup_step()
    }
}
