//! Additional costs the caster answers with more than yes or no
//! (`FaceDef::chosen_costs`): any number of objects, a cost paid any number
//! of times, a chosen number, a chosen creature type.
//!
//! All of them are announced with the other additional costs (CR 601.2b),
//! which is before the targets are chosen (CR 601.2c) and before the total
//! cost is known (CR 601.2f). They are asked before X here, so that the X a
//! caster is offered already knows what the named objects take off the cost.
//! Nothing is paid until the mana is (CR 601.2h): the objects are remembered
//! on the wizard and asked once more as they pay.

#[allow(clippy::wildcard_imports)] // the casting wizard's vocabulary
use super::*;
use crate::engine::{cost_deeds, cost_wizard};
use crate::object::{GameObject, Rider};
use baylee_cards_dsl::{ChosenCost, Cost, FaceDef};
use baylee_core::ids::SubtypeId;

/// How many entries of `FaceDef::chosen_costs` may be paid repeatedly. No
/// printed card has more than Primitive Justice's two.
pub(crate) const REPEATED_COSTS: usize = 2;

/// The answer to one entry of `FaceDef::chosen_costs`.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) enum CostAnswer {
    /// The objects that pay it, each once.
    Objects(Vec<ObjectId>),
    /// How often it is paid.
    Times(u8),
    /// The chosen number.
    Number(u32),
    /// The chosen creature type.
    Type(SubtypeId),
}

impl CastWizard {
    /// The face's chosen costs, none for a spell cast face down: it is a 2/2
    /// with no text (CR 708.2a).
    fn chosen_costs_of(&self, face: &FaceDef) -> &'static [ChosenCost] {
        if self.masked || self.option == Some(CastModeKind::Disguise) {
            &[]
        } else {
            face.chosen_costs
        }
    }

    /// Whether an entry of the face's chosen costs has no answer yet.
    pub(super) fn owes_a_chosen_cost(&self, face: &FaceDef) -> bool {
        self.chosen_costs.len() < self.chosen_costs_of(face).len()
    }

    /// Every object named for one of them.
    fn named_for_chosen_costs(&self) -> impl Iterator<Item = ObjectId> {
        self.chosen_costs
            .iter()
            .flat_map(|answer| match answer {
                CostAnswer::Objects(named) => named.as_slice(),
                _ => &[],
            })
            .copied()
    }

    /// Whether `id` is named for one of them, and so pays nothing else.
    pub(super) fn names_for_a_chosen_cost(&self, id: ObjectId) -> bool {
        self.named_for_chosen_costs().any(|named| named == id)
    }

    /// The named objects that have to stay as they are until they pay: a
    /// creature to be tapped, a card to be exiled from hand. One to be
    /// sacrificed may make its mana first (CR 601.2g).
    pub(super) fn kept_for_chosen_costs(&self, face: &FaceDef) -> SmallVec<[ObjectId; 4]> {
        self.chosen_costs_of(face)
            .iter()
            .zip(&self.chosen_costs)
            .filter_map(|(cost, answer)| match (cost, answer) {
                (ChosenCost::AnyNumber { each, .. }, CostAnswer::Objects(named))
                    if !matches!(each, CostPart::Sacrifice(_)) =>
                {
                    Some(named.iter().copied())
                }
                _ => None,
            })
            .flatten()
            .collect()
    }

    /// The generic mana the named objects take off the total (CR 601.2f).
    pub(super) fn chosen_costs_less(&self, face: &FaceDef) -> u32 {
        self.chosen_costs_of(face)
            .iter()
            .zip(&self.chosen_costs)
            .map(|(cost, answer)| match (cost, answer) {
                (ChosenCost::AnyNumber { less, .. }, CostAnswer::Objects(named)) => {
                    u32::from(*less).saturating_mul(u32::try_from(named.len()).unwrap_or(u32::MAX))
                }
                _ => 0,
            })
            .fold(0, u32::saturating_add)
    }

    /// How many copies of the spell the answers pay for.
    pub(super) fn chosen_costs_copies(&self, face: &FaceDef) -> u8 {
        self.chosen_costs_of(face)
            .iter()
            .zip(&self.chosen_costs)
            .map(|(cost, answer)| match (cost, answer) {
                (ChosenCost::AnyNumber { copies: true, .. }, CostAnswer::Objects(named)) => {
                    u8::try_from(named.len()).unwrap_or(u8::MAX)
                }
                (ChosenCost::Repeated { copies: true, .. }, CostAnswer::Times(n)) => *n,
                _ => 0,
            })
            .fold(0, u8::saturating_add)
    }

    /// How often each repeated cost is paid, by its place on the face.
    pub(in crate::engine) fn times_costs_paid(&self) -> [u8; REPEATED_COSTS] {
        let mut times = [0; REPEATED_COSTS];
        for (slot, answer) in times.iter_mut().zip(&self.chosen_costs) {
            if let CostAnswer::Times(n) = answer {
                *slot = *n;
            }
        }
        times
    }

    /// The mana of the repeated costs, for every time each is paid.
    pub(in crate::engine) fn with_repeated_costs(
        &self,
        face: &FaceDef,
        total: ManaCost,
    ) -> ManaCost {
        self.chosen_costs_of(face)
            .iter()
            .zip(&self.chosen_costs)
            .fold(total, |total, (cost, answer)| match (cost, answer) {
                (ChosenCost::Repeated { cost, .. }, CostAnswer::Times(n)) => {
                    total.combine_n(&cost.mana, u32::from(*n))
                }
                _ => total,
            })
    }

    /// Writes on the spell what later reads it: how often a cost was paid,
    /// and the chosen creature type. Each cast decides afresh.
    pub(super) fn write_chosen_costs(&self, spell: &mut GameObject) {
        spell
            .riders
            .retain(|r| !matches!(r, Rider::CostPaidTimes(..) | Rider::TypeChosenToCast));
        for (at, answer) in (0_u8..).zip(&self.chosen_costs) {
            match answer {
                CostAnswer::Times(n) if *n > 0 => {
                    spell.riders.push(Rider::CostPaidTimes(at, *n));
                }
                CostAnswer::Type(subtype) => {
                    spell.chosen_subtype = Some(*subtype);
                    spell.riders.push(Rider::TypeChosenToCast);
                }
                _ => {}
            }
        }
    }
}

/// The generic mana the objects that could be named for the chosen costs of
/// `face` would take off its cost, for the offer (CR 601.2f).
pub(crate) fn chosen_cost_reduction(
    state: &crate::state::GameState,
    face: &FaceDef,
    player: PlayerId,
    card: ObjectId,
) -> u32 {
    face.chosen_costs
        .iter()
        .map(|cost| match cost {
            ChosenCost::AnyNumber { each, less, .. } if *less > 0 => {
                let named = cost_wizard::options(state, player, card, each)
                    .into_iter()
                    .filter(|&id| id != card)
                    .count();
                u32::from(*less).saturating_mul(u32::try_from(named).unwrap_or(u32::MAX))
            }
            _ => 0,
        })
        .fold(0, u32::saturating_add)
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// The next question of the face's chosen costs, or `None` once each has
    /// an answer. One that nothing could pay is answered without asking.
    pub(super) fn ask_chosen_cost(&self, wizard: &mut CastWizard) -> Option<Pending> {
        let face = self.wizard_face(wizard);
        let costs = wizard.chosen_costs_of(face);
        let player = wizard.player;
        while let Some(cost) = costs.get(wizard.chosen_costs.len()) {
            match cost {
                ChosenCost::AnyNumber { each, less, .. } => {
                    let mut options = cost_wizard::options(&self.state, player, wizard.card, each);
                    options.retain(|&id| id != wizard.card && !wizard.spends(id));
                    let max = u8::try_from(options.len()).unwrap_or(u8::MAX);
                    if max > 0 {
                        return Some(Pending::ChooseCards {
                            player,
                            options,
                            min: self.fewest_named(wizard, *less, max),
                            max,
                            prompt: cost_wizard::prompt(each),
                            total: None,
                        });
                    }
                    wizard.chosen_costs.push(CostAnswer::Objects(Vec::new()));
                }
                ChosenCost::Repeated { cost, .. } => {
                    let max = self.times_payable(wizard, cost);
                    if max > 0 {
                        return Some(Pending::ChooseNumber {
                            player,
                            min: 0,
                            max,
                            reason: NumberPrompt::Replicate { cost: cost.mana },
                        });
                    }
                    wizard.chosen_costs.push(CostAnswer::Times(0));
                }
                ChosenCost::Number { min, max } => {
                    return Some(Pending::ChooseNumber {
                        player,
                        min: u32::from(*min),
                        max: u32::from(*max),
                        reason: NumberPrompt::Choice,
                    });
                }
                ChosenCost::CreatureType => {
                    return Some(Pending::ChooseSubtype {
                        player,
                        options: baylee_core::generated::subtypes::ALL_CREATURE_TYPES
                            .iter()
                            .collect(),
                    });
                }
            }
        }
        None
    }

    /// The fewest objects that have to be named for the spell to be payable,
    /// where the floating mana is all there is. With mana still to make, or
    /// something else that pays beside it, any number may turn out right.
    fn fewest_named(&self, wizard: &CastWizard, less: u8, most: u8) -> u8 {
        let face = self.wizard_face(wizard);
        if less == 0
            || wizard.makes_mana_after_choices()
            || wizard.is_harmonize()
            || super::teamwork::pays_beside_mana(
                &self.state,
                wizard.player,
                wizard.card,
                face,
                wizard.face_index(),
            )
            || self.can_make_mana_for_cast(wizard.player)
        {
            return 0;
        }
        let mut probe = wizard.clone();
        let asked = probe.chosen_costs.len();
        (0..=most)
            .find(|&n| {
                probe.chosen_costs.truncate(asked);
                probe
                    .chosen_costs
                    .push(CostAnswer::Objects(vec![wizard.card; usize::from(n)]));
                probe.reduction = Some(self.frozen_spell_reduction(&probe));
                self.wizard_pool_can_pay(&probe, wizard_total_cost(face, &probe))
            })
            .unwrap_or(0)
    }

    /// The most times a repeated cost may be announced: what its other parts
    /// allow, as many targets as there are for a spell that counts its
    /// targets by it (CR 601.2c), and what the mana pays where no more can be
    /// made ([`Self::replicate_bound`]).
    fn times_payable(&self, wizard: &CastWizard, cost: &Cost) -> u32 {
        let face = self.wizard_face(wizard);
        let mut probe = wizard.clone();
        let asked = probe.chosen_costs.len();
        let bound = casting::greatest_affordable(REPLICATE_CEILING, |n| {
            probe.chosen_costs.truncate(asked);
            probe
                .chosen_costs
                .push(CostAnswer::Times(u8::try_from(n).unwrap_or(u8::MAX)));
            !self.counted_targets_missing(&probe)
                && (cost.parts.is_empty()
                    || (self
                        .state
                        .can_pay_life(probe.player, probe.total_life_cost(face))
                        && casting::additional_payment_capacity_for(
                            &self.state,
                            probe.player,
                            probe.card,
                            face,
                            probe.cost_choice(),
                            &[],
                        )
                        .is_some()))
        });
        if bound == 0
            || cost.mana == ManaCost::ZERO
            || wizard.makes_mana_after_choices()
            || self.can_make_mana_for_cast(wizard.player)
        {
            return bound;
        }
        bound.min(self.replicate_bound(wizard, face, &cost.mana))
    }

    /// Takes one answer and goes on with the cast. The question has already
    /// checked it against what it offered.
    pub(in crate::engine) fn answer_chosen_cost(&mut self, answer: CostAnswer) {
        let mut wizard = self.cast_wizard.take().expect("wizard active");
        if let CostAnswer::Number(n) = answer {
            // The card carries it from here, as it does an announced X: the
            // targets chosen next may read it (CR 601.2c).
            wizard.x = n;
            if let Some(spell) = self.state.object_mut(wizard.card) {
                spell.x_value = n;
            }
        }
        let named = matches!(&answer, CostAnswer::Objects(named) if !named.is_empty());
        wizard.chosen_costs.push(answer);
        if named {
            self.sync_wizard_reduction(&mut wizard);
        }
        self.cast_wizard = Some(wizard);
        self.continue_cast_wizard();
    }

    /// Pays with every object named (CR 601.2h). Asked again here: the mana
    /// was made after they were named, and one that was spent on it, or that
    /// left, pays nothing.
    pub(super) fn pay_chosen_costs(
        &mut self,
        wizard: &CastWizard,
        batch: &mut crate::graveyard_order::PaymentBatch,
    ) -> Result<(), EngineError> {
        let costs = wizard.chosen_costs_of(self.wizard_face(wizard));
        for (cost, answer) in costs.iter().zip(&wizard.chosen_costs) {
            let (ChosenCost::AnyNumber { each, .. }, CostAnswer::Objects(named)) = (cost, answer)
            else {
                continue;
            };
            let options = cost_wizard::options(&self.state, wizard.player, wizard.card, each);
            if named.iter().any(|id| !options.contains(id)) {
                return Err(EngineError::IllegalAction(
                    "an object named for an additional cost can no longer pay it",
                ));
            }
            for &id in named {
                batch.before_part(&mut self.state, each);
                cost_wizard::pay(&mut self.state, wizard.player, each, id)?;
            }
        }
        Ok(())
    }
}

// --- "an opponent gains 3 life" ---

impl CastWizard {
    /// Pays one deed of this cast. The life of `CostDeed::OpponentGainsLife`
    /// goes to the opponent chosen for it, the next of `chosen`; with only
    /// one who could gain it nobody was asked.
    pub(super) fn pay_deed(
        &self,
        state: &mut crate::state::GameState,
        deed: CostDeed,
        chosen: &mut impl Iterator<Item = PlayerId>,
    ) -> Result<(), EngineError> {
        if let CostDeed::OpponentGainsLife(n) = deed
            && let Some(opponent) = chosen.next()
        {
            if !cost_deeds::who_may_gain_life(state, self.player).contains(&opponent) {
                return Err(EngineError::IllegalAction(
                    "the chosen opponent can no longer gain life",
                ));
            }
            state.change_life(opponent, i32::from(n), Cause::Cost);
            return Ok(());
        }
        cost_deeds::pay(state, self.player, self.card, None, deed)
    }
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// The question which opponent gains the life of the next
    /// `CostDeed::OpponentGainsLife` this cast pays, while more than one can.
    pub(super) fn ask_who_gains_life(&self, wizard: &CastWizard) -> Option<Pending> {
        let owed = super::wizard_cost_parts(self.wizard_face(wizard), wizard.cost_choice())
            .filter(|part| matches!(part, CostPart::Do(CostDeed::OpponentGainsLife(_))))
            .count();
        if wizard.life_goes_to.len() >= owed {
            return None;
        }
        let options = cost_deeds::who_may_gain_life(&self.state, wizard.player);
        (options.len() > 1).then_some(Pending::ChoosePlayer {
            player: wizard.player,
            options,
        })
    }
}
