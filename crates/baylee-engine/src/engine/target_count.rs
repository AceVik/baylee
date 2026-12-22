//! Where each kind of announcement reads a number of targets that is a count
//! ([`TargetReq::counted`]): with a spell's, an activation's or a trigger's
//! own facts beside it. `eval::target_count` does the reading.
//!
//! Every function here is asked at the point a requirement is obtained, so
//! the target question after it sees an ordinary number. The requirement
//! kept on a spell stays the printed one: once its costs are paid the count
//! may read differently, and nothing asks it again.

use super::cast_wizard::CastWizard;
use super::{CardLookup, Engine};
use crate::eval::target_count::{Announcement, CastFacts, settle};
use crate::text_changes::RuleContext;
use baylee_cards_dsl::{AbilityDef, TargetReq, Trigger};
use baylee_core::ids::{ObjectId, PlayerId};

impl CastWizard {
    /// What this cast has announced that its targets may depend on.
    pub(super) fn cast_facts(&self) -> CastFacts {
        CastFacts {
            bargained: self.bargained,
            gift_promised: self.gift_recipient.is_some(),
        }
    }
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// A requirement of the spell being cast.
    pub(super) fn settle_wizard_count(&self, wizard: &CastWizard, req: TargetReq) -> TargetReq {
        if req.counted_bounds().is_none() {
            return req;
        }
        settle(
            req,
            &self.state,
            &Announcement {
                you: wizard.player,
                context: crate::eval::live_context(&self.state, wizard.card),
                source_version: None,
                x: Some(wizard.x),
                event_amount: None,
                cast: Some(wizard.cast_facts()),
            },
        )
    }

    /// A requirement of an activated or loyalty ability, before its cost.
    pub(super) fn settle_activation_count(
        &self,
        player: PlayerId,
        source: ObjectId,
        ability_index: u32,
        req: TargetReq,
    ) -> TargetReq {
        if req.counted_bounds().is_none() {
            return req;
        }
        settle(
            req,
            &self.state,
            &Announcement {
                you: player,
                context: self.ability_rule_context(source, ability_index),
                source_version: self.state.object(source).map(|o| o.version),
                x: self.activation_x,
                event_amount: None,
                cast: None,
            },
        )
    }

    /// A requirement of a triggered ability about to be put on the stack.
    pub(super) fn settle_trigger_count(
        &self,
        trigger: &crate::trigger::PendingTrigger,
        req: TargetReq,
    ) -> TargetReq {
        if req.counted_bounds().is_none() {
            return req;
        }
        // Only an enters trigger has an X: the one its source was cast with.
        let x = matches!(
            self.trigger_abilities(trigger)
                .get(trigger.ability_index as usize),
            Some(
                AbilityDef::Triggered {
                    trigger: Trigger::ETB,
                    ..
                } | AbilityDef::ModalTriggered {
                    trigger: Trigger::ETB,
                    ..
                }
            )
        )
        .then(|| {
            self.state
                .damage_source(trigger.source, trigger.source_version)
                .map(|o| o.x_value)
        })
        .flatten();
        settle(
            req,
            &self.state,
            &Announcement {
                you: trigger.controller,
                context: RuleContext {
                    source: trigger.source,
                    text: trigger.text,
                    resolved_name: None,
                    resolved_subtype: None,
                    reference: trigger.event_object,
                    event_mana_value: trigger.event_mana_value,
                },
                source_version: trigger.source_version,
                x,
                event_amount: trigger.event_amount,
                cast: None,
            },
        )
    }

    /// A later requirement of the triggered ability just put on the stack,
    /// whose own targets are still being chosen (CR 603.3d).
    pub(super) fn settle_stacked_count(&self, on_stack: ObjectId, req: TargetReq) -> TargetReq {
        let Some(object) = self
            .state
            .object(on_stack)
            .filter(|_| req.counted_bounds().is_some())
        else {
            return req;
        };
        let source = object.ability.map_or(on_stack, |at| at.source);
        let source_version = object
            .riders
            .iter()
            .find_map(|rider| match rider {
                crate::object::Rider::AbilitySourceVersion(version) => Some(*version),
                _ => None,
            })
            .or_else(|| {
                self.state
                    .recorded_ability_source(on_stack)
                    .map(|source| source.version)
            });
        settle(
            req,
            &self.state,
            &Announcement {
                you: object.controller,
                context: RuleContext {
                    source,
                    text: crate::eval::live_context(&self.state, on_stack).text,
                    resolved_name: None,
                    resolved_subtype: None,
                    reference: object.event_object,
                    event_mana_value: None,
                },
                source_version,
                x: Some(object.x_value),
                event_amount: Some(object.event_amount()),
                cast: None,
            },
        )
    }
}
