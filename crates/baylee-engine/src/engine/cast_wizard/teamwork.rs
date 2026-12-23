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

/// Above this many choices of creatures an offer is made without a proof that
/// it can be paid.
const MOST_CHOICES: usize = 4096;

/// What makes two creatures interchangeable for a teamwork cost.
#[derive(PartialEq, Eq)]
struct Kind {
    power: u32,
    /// The mana it would no longer make.
    makes: Option<crate::engine::activation_reach::TapReach>,
    /// Which of the sources that tap a creature beside themselves it can help.
    helps: Vec<bool>,
}

/// The total power every teamwork cost of this cast asks for.
fn teamwork_needed(face: &'static baylee_cards_dsl::FaceDef, choice: impl Into<CostChoice>) -> u32 {
    wizard_cost_parts(face, choice)
        .map(|part| match part {
            CostPart::Teamwork(total) => u32::from(*total),
            _ => 0,
        })
        .sum()
}

/// Whether something besides mana may pay for this spell, chosen later.
pub(super) fn pays_beside_mana(
    state: &GameState,
    player: PlayerId,
    card: ObjectId,
    face: &'static baylee_cards_dsl::FaceDef,
    at: usize,
) -> bool {
    face.waterbend
        || casting::has_delve(state, card, face, player, at)
        || casting::has_convoke(state, card, face, player, at)
        || casting::has_improvise_for(state, card, face, player, at)
}

impl CastWizard {
    /// Whether an earlier answer of this cast already spends `id`.
    pub(super) fn spends(&self, id: ObjectId) -> bool {
        self.convoke_taps.contains(&id)
            || self.names_for_a_chosen_cost(id)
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

    /// The creatures this cast has named for its teamwork cost, and what it
    /// has named for a chosen cost that needs it as it is
    /// (`FaceDef::chosen_costs`).
    fn named_for_teamwork(&self, wizard: &CastWizard) -> SmallVec<[ObjectId; 4]> {
        let face = self.wizard_face(wizard);
        wizard_cost_parts(face, wizard.cost_choice())
            .filter(|part| asks_for_a_group(part))
            .zip(&wizard.evidence_exiles)
            .filter(|(part, _)| matches!(part, CostPart::Teamwork(_)))
            .flat_map(|(_, group)| group.iter().copied())
            .chain(wizard.kept_for_chosen_costs(face))
            .collect()
    }

    /// Takes the mana abilities that would spend a creature named for teamwork
    /// off the mana offered while the cast is being paid (CR 601.2g): its own,
    /// the land type's of a creature land among them, and one of another
    /// permanent that only a named creature could help to pay (Springleaf
    /// Drum). Such a creature could make mana, and the cost it was named for
    /// could then not be paid: the whole cast would be reversed (CR 734.1).
    ///
    /// The granted special actions stay: life and mana pay for them.
    pub(in crate::engine) fn keep_teamwork_untapped(
        &self,
        wizard: &CastWizard,
        legal: &mut crate::choice::LegalActions,
    ) {
        if wizard.evidence_exiles.is_empty() && wizard.chosen_costs.is_empty() {
            return;
        }
        let named = self.named_for_teamwork(wizard);
        if named.is_empty() {
            return;
        }
        let stays = |source: ObjectId, index: u32| {
            let Some(
                AbilityDef::Activated { cost, .. }
                | AbilityDef::ModalActivated { cost, .. }
                | AbilityDef::ActivatedConditional { cost, .. },
            ) = self.activation_definition(source, index)
            else {
                return false;
            };
            let own = named.contains(&source) && cost.parts.iter().any(cost_wizard::spends_itself);
            !own && self.payable_beside(wizard.player, source, cost.parts, &named)
        };
        legal.mana_abilities.retain(|id| !named.contains(id));
        legal
            .abilities
            .retain(|&(source, index)| stays(source, index));
        legal
            .unpaid_abilities
            .retain(|&(source, index, _)| stays(source, index));
    }

    /// Whether the objects `parts` asks for are there without `named`.
    fn payable_beside(
        &self,
        player: PlayerId,
        source: ObjectId,
        parts: &[CostPart],
        named: &[ObjectId],
    ) -> bool {
        cost_wizard::asking_parts(parts).all(|part| {
            let menu = cost_wizard::menu(&self.state, player, source, parts, part);
            let left = menu.iter().filter(|id| !named.contains(id)).count();
            if left == menu.len() {
                return true;
            }
            let wanted = match part {
                CostPart::TapN { count, .. } => usize::try_from(*count).unwrap_or(usize::MAX),
                CostPart::TapX(_) | CostPart::SacrificeX(_) => 0,
                _ => parts.iter().filter(|other| *other == part).count(),
            };
            left >= wanted
        })
    }

    /// What `part` of an activation may be paid with ([`cost_wizard::menu`]),
    /// without the creatures the cast this window pays for has named for its
    /// teamwork cost.
    pub(in crate::engine) fn cost_menu(
        &self,
        player: PlayerId,
        source: ObjectId,
        parts: &[CostPart],
        part: &CostPart,
    ) -> Vec<ObjectId> {
        let mut menu = cost_wizard::menu(&self.state, player, source, parts, part);
        if let Some(crate::engine::PaymentWindow {
            suspended: crate::engine::PaymentContinuation::Miracle { wizard, .. },
            ..
        }) = &self.mana_window
            && wizard.player == player
            && !(wizard.evidence_exiles.is_empty() && wizard.chosen_costs.is_empty())
        {
            let named = self.named_for_teamwork(wizard);
            menu.retain(|id| !named.contains(id));
        }
        menu
    }

    /// Whether creatures can be named for the teamwork cost of `paying` and
    /// its mana still be made without them, both decided together: of two
    /// Llanowar Elves and a Forest, teamwork 2 takes the mana of {1}{G}.
    ///
    /// Read as loosely as the mana is ([`super::super::activation_reach`]):
    /// it refuses only what no choice of creatures could pay.
    pub(super) fn teamwork_beside_the_mana(&self, paying: &CastWizard) -> bool {
        let face = self.wizard_face(paying);
        let needed = teamwork_needed(face, paying.cost_choice());
        if needed == 0 {
            return true;
        }
        let at = paying.face_index();
        let (state, player, card) = (&self.state, paying.player, paying.card);
        if paying.is_harmonize() || pays_beside_mana(state, player, card, face, at) {
            return true;
        }
        let cost = wizard_total_cost(face, paying);
        if self.wizard_pool_can_pay(paying, cost) {
            return true;
        }
        let cost = self.north_star_payment(paying, cost);
        let spend = spend_for(state, paying, face);
        self.creatures_beside_mana(player, card, needed, &cost, spend, &|id| paying.spends(id))
    }

    /// [`Self::teamwork_beside_the_mana`] for a way of casting that is only
    /// being offered: with the optional cost, or with the mode set whose price
    /// teamwork is (`FaceDef::entwine`).
    pub(super) fn way_beside_the_mana(
        &self,
        player: PlayerId,
        card: ObjectId,
        face: &'static baylee_cards_dsl::FaceDef,
        way: CastModeKind,
        cost: &ManaCost,
    ) -> bool {
        let needed = teamwork_needed(face, Some(way));
        let spend = casting::SpendFor::Spell(card);
        needed == 0
            || pays_beside_mana(&self.state, player, card, face, 0)
            || self.can_pay_mana(player, spend, cost)
            || self.creatures_beside_mana(player, card, needed, cost, spend, &|_| false)
    }

    fn creatures_beside_mana(
        &self,
        player: PlayerId,
        card: ObjectId,
        needed: u32,
        cost: &ManaCost,
        spend: casting::SpendFor,
        spent: &dyn Fn(ObjectId) -> bool,
    ) -> bool {
        let mut legal = self.compute_legal_for_mana(player);
        self.narrow_to_mana(&mut legal);
        let Some(mana) = self.cast_mana(player, spend, &legal) else {
            return true;
        };
        let part = CostPart::Teamwork(0);
        let payment = cost_wizard::PowerPayment::new(&self.state, card, &part);
        let creatures: Vec<ObjectId> = cost_wizard::options(&self.state, player, card, &part)
            .into_iter()
            .filter(|&id| !spent(id) && payment.weight(id) > 0)
            .collect();
        let helpers: Vec<Vec<ObjectId>> = mana
            .paired
            .iter()
            .map(|&(source, part)| {
                let mut menu = cost_wizard::options(&self.state, player, source, part);
                menu.retain(|&id| id != source);
                menu
            })
            .collect();
        // Creatures that count alike are interchangeable, so only how many of
        // each kind are named matters: twenty Elves are twenty-one choices.
        let mut kinds: Vec<(Kind, Vec<ObjectId>)> = Vec::new();
        for id in creatures {
            let kind = Kind {
                power: u32::try_from(payment.weight(id)).unwrap_or(0),
                makes: mana.taps.get(&id).copied(),
                helps: helpers.iter().map(|menu| menu.contains(&id)).collect(),
            };
            match kinds.iter_mut().find(|(known, _)| *known == kind) {
                Some((_, ids)) => ids.push(id),
                None => kinds.push((kind, vec![id])),
            }
        }
        let choices = kinds
            .iter()
            .fold(1_usize, |n, (_, ids)| n.saturating_mul(ids.len() + 1));
        if choices > MOST_CHOICES {
            return true;
        }
        (0..choices).any(|mut choice| {
            let mut power = 0_u32;
            let mut named: Vec<ObjectId> = Vec::new();
            for (kind, ids) in &kinds {
                let count = choice % (ids.len() + 1);
                choice /= ids.len() + 1;
                power = power.saturating_add(
                    kind.power
                        .saturating_mul(u32::try_from(count).unwrap_or(u32::MAX)),
                );
                named.extend(&ids[..count]);
            }
            power >= needed && {
                let alone: Vec<ObjectId> = mana
                    .paired
                    .iter()
                    .zip(&helpers)
                    .filter(|(_, menu)| menu.iter().all(|id| named.contains(id)))
                    .map(|(&(source, _), _)| source)
                    .collect();
                named.extend(alone);
                mana.without(&named).pays(cost)
            }
        })
    }

    /// Whether the creatures `tapped` for convoke leave enough of them for
    /// the teamwork cost of the same cast.
    pub(in crate::engine) fn convoke_leaves_teamwork(
        &self,
        wizard: &CastWizard,
        tapped: &[ObjectId],
    ) -> bool {
        let needed = teamwork_needed(self.wizard_face(wizard), wizard.cost_choice());
        needed == 0 || teamwork_reachable(&self.state, wizard.player, wizard.card, needed, tapped)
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
