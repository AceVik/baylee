//! Teamwork N: "As an additional cost to cast this spell, you may tap any
//! number of creatures you control with total power N or more."
//!
//! Whether it is paid is the question of every optional additional cost
//! (`WizardStage::OptionalCost`, CR 601.2b). Which creatures pay it is one
//! question with one answer, asked with the other group cost, collect
//! evidence, and kept beside its groups in the order of the parts. It has no
//! {T} symbol, so a creature that came under your control this turn may pay
//! (CR 302.6), and a creature's power is the plain one: the bonus some
//! creatures have for crewing and saddling is for those two only.

#[allow(clippy::wildcard_imports)] // the casting wizard's vocabulary
use super::*;
use crate::engine::cost_wizard;
use crate::state::GameState;

/// Whether the wizard asks for this part with one group of objects
/// ([`CastWizard::evidence_exiles`]).
pub(super) const fn asks_for_a_group(part: &CostPart) -> bool {
    matches!(part, CostPart::CollectEvidence(_) | CostPart::Teamwork(_))
}

impl CastWizard {
    /// Whether an earlier answer of this cast already spends `id`.
    fn spends(&self, id: ObjectId) -> bool {
        self.convoke_taps.contains(&id)
            || self.harmonize_tap == Some(id)
            || self.returned == Some(id)
            || self.emerge_sacrifice == Some(id)
            || self.cost_objects.contains(&id)
            || self.evidence_exiles.iter().any(|group| group.contains(&id))
    }
}

/// What the offer has to know: whether the creatures `paid` leaves over reach
/// every teamwork cost of this cast. A creature with a negative power only
/// lowers a total, so nobody has to name it.
pub(crate) fn teamwork_reachable(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    needed: u32,
    paid: &[ObjectId],
) -> bool {
    let part = CostPart::Teamwork(0);
    let payment = cost_wizard::PowerPayment::new(state, card, &part);
    let available = cost_wizard::options(state, player, card, &part)
        .into_iter()
        .filter(|id| !paid.contains(id))
        .fold(0_u32, |sum, id| {
            sum.saturating_add(u32::try_from(payment.weight(id)).unwrap_or(0))
        });
    available >= needed
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// "Tap any number of untapped creatures you control with total power N or
    /// greater": the question, or `None` where nothing can pay it any more.
    pub(super) fn ask_teamwork(&self, wizard: &CastWizard, total: u8) -> Option<Pending> {
        let part = CostPart::Teamwork(total);
        let payment = cost_wizard::PowerPayment::new(&self.state, wizard.card, &part);
        let mut options = cost_wizard::options(&self.state, wizard.player, wizard.card, &part);
        options.retain(|&id| !wizard.spends(id));
        if !payment.can_reach(&options, total) {
            return None;
        }
        let weights = options.iter().map(|&id| payment.weight(id)).collect();
        Some(Pending::ChooseCards {
            player: wizard.player,
            min: 1,
            max: u8::try_from(options.len()).unwrap_or(u8::MAX),
            options,
            prompt: cost_wizard::prompt(&part),
            total: Some(crate::choice::CardTotal {
                of: crate::choice::Measure::Power,
                weights,
                at_least: Some(i32::from(total)),
                at_most: None,
            }),
        })
    }

    /// The creatures this cast has named for its teamwork cost.
    fn named_for_teamwork(&self, wizard: &CastWizard) -> SmallVec<[ObjectId; 4]> {
        let face = self.wizard_face(wizard);
        wizard_cost_parts(face, wizard.cost_choice())
            .filter(|part| asks_for_a_group(part))
            .zip(&wizard.evidence_exiles)
            .filter(|(part, _)| matches!(part, CostPart::Teamwork(_)))
            .flat_map(|(_, group)| group.iter().copied())
            .collect()
    }

    /// Takes the mana abilities that would tap a creature named for teamwork
    /// off the mana offered while the cast is being paid (CR 601.2g). Such a
    /// creature could make mana, and the cost it was named for could then not
    /// be paid: the whole cast would be reversed (CR 734.1).
    pub(in crate::engine) fn keep_teamwork_untapped(
        &self,
        wizard: &CastWizard,
        legal: &mut crate::choice::LegalActions,
    ) {
        if wizard.evidence_exiles.is_empty() {
            return;
        }
        let named = self.named_for_teamwork(wizard);
        if named.is_empty() {
            return;
        }
        let stays = |source: ObjectId, index: u32| {
            !named.contains(&source) || self.reserved_by_cost(source, index) != source
        };
        legal
            .abilities
            .retain(|&(source, index)| stays(source, index));
        legal
            .unpaid_abilities
            .retain(|&(source, index, _)| stays(source, index));
    }

    /// Pays a teamwork cost with the creatures named for it (CR 601.2h).
    /// Asked again here: the mana was made after they were named, and one that
    /// was tapped for it, or that left, pays nothing.
    pub(super) fn pay_teamwork(
        &mut self,
        wizard: &CastWizard,
        total: u8,
        named: &[ObjectId],
    ) -> Result<(), EngineError> {
        let part = CostPart::Teamwork(total);
        let options = cost_wizard::options(&self.state, wizard.player, wizard.card, &part);
        if named
            .iter()
            .enumerate()
            .any(|(i, id)| named[..i].contains(id) || !options.contains(id))
        {
            return Err(EngineError::IllegalAction(
                "a creature named for teamwork can no longer pay",
            ));
        }
        let payment = cost_wizard::PowerPayment::new(&self.state, wizard.card, &part);
        let power: i64 = named.iter().map(|&id| i64::from(payment.weight(id))).sum();
        if power < i64::from(total) {
            return Err(EngineError::IllegalAction(
                "insufficient power for teamwork",
            ));
        }
        for &id in named {
            self.state.set_tapped(id, true);
        }
        for &id in named {
            self.state.record_tap_event(id, true, Cause::Cost);
            // The creature as it was tapped, which that entry has just kept.
            let observation = self
                .state
                .journal
                .entries()
                .last()
                .and_then(|entry| entry.tap_observation);
            self.state.journal.record_with_tap_observation(
                GameEvent::TappedForTeamwork {
                    object: id,
                    player: wizard.player,
                    spell: wizard.card,
                },
                observation,
            );
        }
        Ok(())
    }
}
