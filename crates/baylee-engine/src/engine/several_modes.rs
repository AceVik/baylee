//! Choosing several modes of a triggered ability as it is put on the stack
//! (CR 603.3c, 700.2b), and carrying them out (CR 608.2c). What was chosen is
//! kept as `crate::trigger_modes` says.

use super::Engine;
use crate::choice::{CastModeDesc, CastModeKind};
use crate::eval;
use crate::object::GameObject;
use crate::resolve::{ModalTargetStep, Resolution};
use crate::trigger::PendingTrigger;
use baylee_cards_dsl::{Effect, SpellMode, TriggerModes};
use baylee_core::ids::{ObjectId, SeatSet};

/// What an ability that chose several modes does, and the targets each mode
/// has: the first mode's, and those of the modes after it.
pub(super) struct SeveralModes {
    pub program: Vec<Effect>,
    pub first: Option<ModalTargetStep>,
    pub later: Vec<ModalTargetStep>,
}

impl SeveralModes {
    /// Puts the targets of the modes into `res`, which was built with every
    /// target of the ability and begins where the journal has come to `now`.
    pub(super) fn bind(self, res: &mut Resolution, now: usize) {
        if let Some(step) = self.first {
            res.begin_mode(step, now);
        }
        res.subject.set_modal_steps(self.later);
    }
}

impl<L: super::CardLookup, D: super::LoopDetection> Engine<L, D> {
    /// The sets of modes the controller of the queued trigger `t` may choose
    /// from, or nothing where its ability chooses one mode. `used` are the
    /// modes chosen before that may not be chosen again.
    ///
    /// Nothing is offered where no mode can be chosen, and the ability is
    /// removed from the stack (CR 603.3c). A mode without a legal target
    /// cannot be chosen (CR 700.2a), and neither can fewer modes than the
    /// ability says: "choose both instead" with one of the two illegal
    /// chooses nothing, and the ability is removed (Depth Defiler kicked
    /// while no creature is on the battlefield).
    ///
    /// Choosing none stands last: a seat that takes the first offer it is
    /// given chooses modes.
    pub(in crate::engine) fn trigger_mode_sets(
        &self,
        t: &PendingTrigger,
        used: u64,
    ) -> Option<Vec<CastModeDesc>> {
        let abilities = self.trigger_abilities(t);
        let ability = abilities.get(t.ability_index as usize)?;
        let several = ability.several_trigger_modes()?;
        let (modes, choose) = several;
        let open = modes
            .iter()
            .enumerate()
            .take(8)
            .filter(|(index, mode)| used & (1 << index) == 0 && self.mode_is_choosable(t, mode))
            .fold(0_u8, |open, (index, _)| open | 1 << index);
        let printed = u32::try_from(modes.len().min(8)).unwrap_or(8);
        let max = self.most_modes(t, choose).min(printed);
        let min = choose.min.map_or(max, u32::from);
        let sets: Vec<u8> = (1..=u8::MAX)
            .filter(|set| {
                set & !open == 0
                    && (min..=max).contains(&set.count_ones())
                    && self.targets_different_players(t, several, *set)
            })
            .collect();
        let none = (choose.optional || min == 0) && !sets.is_empty();
        Some(
            sets.into_iter()
                .chain(none.then_some(0))
                .zip(0..)
                .map(|(set, index)| CastModeDesc {
                    index,
                    kind: CastModeKind::Modes(set),
                    cost: baylee_core::mana::ManaCost::ZERO,
                })
                .collect(),
        )
    }

    /// "Choose up to X": counted as the modes are chosen, with the X of the
    /// spell the source was (CR 107.3m).
    fn most_modes(&self, t: &PendingTrigger, choose: &TriggerModes) -> u32 {
        let context = crate::text_changes::RuleContext {
            source: t.source,
            text: t.text,
            resolved_name: None,
            resolved_subtype: None,
            reference: t.event_object,
            event_mana_value: None,
            event_amount: None,
        };
        let (x, ..) = super::abilities::etb_announced_from_source(
            &self.state,
            t.source,
            &self.trigger_abilities(t),
            t.ability_index,
        );
        eval::amount_with_event_amount(
            &choose.max,
            &self.state,
            t.controller,
            context,
            Some(x),
            t.source_version,
            t.event_amount,
        )
    }

    /// Whether the modes of `set` can each target a different player, where
    /// the ability says they must.
    fn targets_different_players(
        &self,
        t: &PendingTrigger,
        several: (&'static [SpellMode], &TriggerModes),
        set: u8,
    ) -> bool {
        if !several.1.different_players {
            return true;
        }
        let pools: Vec<eval::DistinctGroupPool> = crate::trigger_modes::clauses(several, set)
            .iter()
            .map(|(_, _, req)| {
                let (objects, players) = self.trigger_target_options(t, req.spec, false);
                eval::DistinctGroupPool {
                    needed: usize::from(req.min),
                    distinct_from_prior: true,
                    objects,
                    players,
                }
            })
            .collect();
        eval::can_complete_target_groups(&[], SeatSet::new(), &pools)
    }

    /// The front trigger's controller chose none of its modes: the ability is
    /// removed from the stack (CR 603.3c). It has triggered all the same.
    pub(in crate::engine) fn no_mode_chosen(&mut self, source: ObjectId, ability_index: u32) {
        self.cleanup_check_acted();
        if let Some(t) = self.trigger_queue.pop_front() {
            debug_assert!(
                t.source == source && t.ability_index == ability_index,
                "the modal plan and the queue's front are the same trigger",
            );
            self.record_trigger_fired(&t);
        }
    }

    /// Whether the ability `on_stack` chooses several modes, read off the
    /// list it was put on the stack with.
    pub(in crate::engine) fn chooses_several_modes(&self, on_stack: ObjectId) -> bool {
        self.state
            .object(on_stack)
            .is_some_and(|obj| self.several_modes_of(obj).is_some())
    }

    fn several_modes_of(
        &self,
        obj: &GameObject,
    ) -> Option<(&'static [SpellMode], &'static TriggerModes)> {
        let loc = obj.ability?;
        if loc.index == baylee_core::ids::AbilityRef::SYNTHETIC
            || crate::choice::granted_slot(loc.index).is_some()
        {
            return None;
        }
        let abilities = obj.own_abilities.as_ref().map_or_else(
            || {
                self.state
                    .object(loc.source)
                    .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |o| {
                        o.printed_abilities(&self.lookup)
                    })
            },
            crate::copiable_abilities::AbilityDefs::from,
        );
        abilities.get(loc.index as usize)?.several_trigger_modes()
    }

    /// The modes chosen for the ability `obj` on the stack, if it chooses
    /// several, as they are carried out.
    pub(super) fn several_modes_program(&self, obj: &GameObject) -> Option<SeveralModes> {
        let (modes, _) = self.several_modes_of(obj)?;
        let (program, _, _, first, later) = Self::build_multi_modal_steps(
            &self.state,
            obj,
            true,
            crate::casting::chosen_modes(modes, obj.modes),
        );
        Some(SeveralModes {
            program,
            first,
            later,
        })
    }
}
