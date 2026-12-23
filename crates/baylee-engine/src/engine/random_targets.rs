//! "… target creature chosen at random": the one kind of target choice
//! nobody makes.
//!
//! The ability is put on the stack the ordinary way and its question is
//! built the ordinary way, so what may be named, how many, and whether it
//! can go on the stack at all are decided by the same code as for every
//! other ability. Only the answer differs: it is drawn from the seeded
//! stream among what the question offers and taken in place, so no seat ever
//! sees the question.

use baylee_cards_dsl::{AbilityDef, TargetChooser, TargetReq};
use baylee_core::ids::PlayerId;

use super::{Engine, EngineError, LoopDetection, PlanKind};
use crate::choice::{Pending, PlayerAction};
use crate::state::CardLookup;

impl<L: CardLookup, D: LoopDetection> Engine<L, D> {
    /// Answers every target question standing that is left to chance.
    ///
    /// A loop, because an ability's next question may be one as well, and
    /// the next trigger's.
    ///
    /// # Errors
    /// Whatever taking the drawn answer reports, which the caller treats as
    /// it treats the answer that led here.
    pub(super) fn draw_random_targets(&mut self) -> Result<(), EngineError> {
        while let Some((player, action)) = self.drawn_targets() {
            self.take_answer(player, action)?;
        }
        Ok(())
    }

    /// The answer chance gives to the question standing, or `None` when it
    /// is a player's to answer.
    fn drawn_targets(&mut self) -> Option<(PlayerId, PlayerAction)> {
        if self.asked_target_requirement()?.chooser != TargetChooser::AtRandom {
            return None;
        }
        let player = self.decision_actor()?;
        let Pending::ChooseTargets {
            options,
            player_options,
            max,
            ..
        } = &self.pending
        else {
            return None;
        };
        let (options, seats) = (options.clone(), player_options.clone());
        let wanted = usize::try_from(*max)
            .unwrap_or(usize::MAX)
            .min(options.len() + seats.len());
        let mut order: Vec<usize> = (0..options.len() + seats.len()).collect();
        self.state.rng.shuffle(&mut order);
        self.state.note_chance(player);
        order.truncate(wanted);
        let mut objects = Vec::new();
        let mut players = Vec::new();
        for index in order {
            match options.get(index) {
                Some(&object) => objects.push(object),
                None => players.push(seats[index - options.len()]),
            }
        }
        Some((player, PlayerAction::ChooseTargets { objects, players }))
    }

    /// The requirement behind the target question an ability being put on the
    /// stack has asked, when it is the ability's first.
    fn asked_target_requirement(&self) -> Option<TargetReq> {
        if !matches!(self.pending, Pending::ChooseTargets { .. }) || self.cast_wizard.is_some() {
            return None;
        }
        match self.pending_plan.as_ref()? {
            PlanKind::Trigger { mode, .. } => {
                let trigger = self.trigger_queue.front()?;
                crate::object::ability_target_req(
                    self.trigger_abilities(trigger),
                    trigger.ability_index,
                    *mode,
                )
            }
            PlanKind::SyntheticTriggerTarget { trigger, .. } => trigger.synthetic_target,
            PlanKind::ActivateAbility {
                source,
                ability_index,
            } => match self
                .granted_definition(*source, *ability_index)
                .map(|granted| granted.definition)
                .or_else(|| self.activation_definition(*source, *ability_index))?
            {
                AbilityDef::Activated { targets, .. }
                | AbilityDef::ActivatedConditional { targets, .. } => targets,
                _ => None,
            },
            _ => None,
        }
    }
}
