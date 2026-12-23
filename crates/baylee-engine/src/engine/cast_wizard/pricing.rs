//! Prices left after the selected option consumes its fixed generic cost.
#[allow(clippy::wildcard_imports)]
use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct FrozenReduction {
    pub total: u32,
    pub remainder: u32,
    pub colored_only_remainder: ManaCost,
    pub mana_remainder: ManaCost,
    pub allowance: casting::SourceAllowance,
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    pub(in crate::engine) fn wizard_source_allowance(
        &self,
        wizard: &CastWizard,
    ) -> casting::SourceAllowance {
        let frozen = wizard
            .reduction
            .unwrap_or_else(|| self.frozen_spell_reduction(wizard));
        // What the taps and exiles pay of the generic part: a convoke tap
        // that pays a coloured symbol (CR 702.51a) takes nothing off it.
        let colored = wizard_total_cost(self.wizard_face(wizard), wizard)
            .convoked_colored(&self.convoke_tap_colors(wizard))
            .1;
        let selected = u32::try_from(wizard.delve_exiles.len() + wizard.convoke_taps.len())
            .unwrap_or(u32::MAX)
            .saturating_sub(colored)
            .saturating_add(wizard.harmonize_reduction(&self.state));
        frozen.allowance.reduced(selected)
    }

    pub(in crate::engine) fn sync_wizard_reduction(&self, wizard: &mut CastWizard) {
        let (frozen, life_inc) = self.frozen_spell_reduction_and_life(wizard);
        wizard.reduction = Some(frozen);
        wizard.target_life_increase = wizard.target_life_increase.max(life_inc);
    }

    pub(in crate::engine) fn frozen_spell_reduction(&self, wizard: &CastWizard) -> FrozenReduction {
        self.frozen_spell_reduction_and_life(wizard).0
    }

    fn frozen_spell_reduction_and_life(&self, wizard: &CastWizard) -> (FrozenReduction, u32) {
        let def = self
            .state
            .object(wizard.card)
            .and_then(|object| object.card)
            .and_then(|card| self.lookup.card(card.index))
            .expect("wizard card known");
        let index = wizard.face_index();
        let face = self.wizard_face(wizard);
        let form = match spend_for(&self.state, wizard, face) {
            casting::SpendFor::SpellAs(_, form) => Some(form),
            casting::SpendFor::KickedSpell(_, _, form) => form,
            _ => None,
        };
        let is_fused = wizard.option == Some(CastModeKind::Fused);
        let adjustment = if is_fused {
            let mut object = self
                .state
                .object(wizard.card)
                .expect("wizard card exists")
                .clone();
            object.x_value = 0;
            if wizard.bargained && !object.riders.contains(&crate::object::Rider::Bargained) {
                object.riders.push(crate::object::Rider::Bargained);
            }
            if (wizard.optional_cost_paid || wizard.option == Some(CastModeKind::OptionalCost))
                && !object
                    .riders
                    .contains(&crate::object::Rider::OptionalCostPaid)
            {
                object.riders.push(crate::object::Rider::OptionalCostPaid);
            }
            casting::spell_adjustment_with_def(&self.state, wizard.player, &object, Some(def))
        } else {
            let mut object = self
                .state
                .object(wizard.card)
                .expect("wizard card exists")
                .clone();
            object.x_value = 0;
            if wizard.bargained && !object.riders.contains(&crate::object::Rider::Bargained) {
                object.riders.push(crate::object::Rider::Bargained);
            }
            if (wizard.optional_cost_paid || wizard.option == Some(CastModeKind::OptionalCost))
                && !object
                    .riders
                    .contains(&crate::object::Rider::OptionalCostPaid)
            {
                object.riders.push(crate::object::Rider::OptionalCostPaid);
            }
            object.base = std::sync::Arc::new(crate::object::Characteristics::from_face(
                def,
                index,
                object.base.name,
            ));
            object.cache.clear();
            object.face_index = u8::try_from(index).unwrap_or(0);
            if let Some(form) = form {
                object = form.project(&object);
            }
            casting::spell_adjustment_with_def(&self.state, wizard.player, &object, Some(def))
        };
        (
            self.frozen_spell_reduction_from(wizard, def, &adjustment),
            adjustment.life_increase,
        )
    }

    fn frozen_spell_reduction_from(
        &self,
        wizard: &CastWizard,
        def: &'static baylee_cards_dsl::CardDef,
        adjustment: &casting::SpellAdjustment,
    ) -> FrozenReduction {
        let face = self.wizard_face(wizard);
        let is_fused = wizard.option == Some(CastModeKind::Fused);
        let printed = if wizard.masked || wizard.option == Some(CastModeKind::Disguise) {
            0
        } else if is_fused {
            casting::printed_reduction(&self.state, &def.faces[0], wizard.player, wizard.card)
                .saturating_add(casting::printed_reduction(
                    &self.state,
                    &def.faces[1],
                    wizard.player,
                    wizard.card,
                ))
        } else {
            casting::printed_reduction(&self.state, face, wizard.player, wizard.card)
        };
        let adjustment = &adjustment.discounted(self.emerge_discount(wizard));
        let total = adjustment.reduction.saturating_add(printed);
        let raw = raw_option_cost(&self.state, def, face, wizard);
        let raw_with_inc = raw
            .combine(&adjustment.mana_increase)
            .with_more_generic(adjustment.increase);
        let (after_co, colored_only_remainder) =
            raw_with_inc.with_less_mana_remainder(&adjustment.colored_only_reduction, true);
        let (after_mana, mana_remainder) =
            after_co.with_less_mana_remainder(&adjustment.mana_reduction, false);
        let fixed = after_mana.generic_total();
        FrozenReduction {
            total,
            remainder: total.saturating_sub(fixed),
            colored_only_remainder,
            mana_remainder,
            allowance: casting::base_allowance(&self.state, spend_for(&self.state, wizard, face))
                .adjusted(
                    adjustment.eligible_increase,
                    adjustment
                        .increase
                        .saturating_sub(adjustment.eligible_increase),
                    total,
                ),
        }
    }

    /// What the permanent chosen for `CastModeKind::Emerge` takes off the
    /// cost: nothing before one is.
    pub(in crate::engine) fn emerge_discount(
        &self,
        wizard: &CastWizard,
    ) -> casting::offering::Discount {
        wizard
            .emerge_sacrifice
            .filter(|_| wizard.option == Some(CastModeKind::Emerge))
            .and_then(|id| self.state.object(id))
            .zip(wizard.chosen_emerge())
            .map_or_else(casting::offering::Discount::default, |(victim, way)| {
                casting::offering::Discount::of(self.wizard_face(wizard), &way, victim)
            })
    }

    /// Computes the priced `CastModeKind::Emerge` mana cost after subtracting
    /// what the sacrifice takes off (`CR 702.119a`, `CR 601.2f`).
    pub(in crate::engine) fn emerge_option_cost(
        &self,
        wizard: &CastWizard,
        discount: casting::offering::Discount,
    ) -> ManaCost {
        let def = self
            .state
            .object(wizard.card)
            .and_then(|object| object.card)
            .and_then(|card| self.lookup.card(card.index))
            .expect("wizard card known");
        let face = self.wizard_face(wizard);
        let emerge = wizard.chosen_emerge().expect("emerge option");
        let adjustment = casting::face_adjustment(
            &self.state,
            wizard.player,
            wizard.card,
            def,
            wizard.face_index(),
            None,
        );
        let printed = casting::printed_reduction(&self.state, face, wizard.player, wizard.card);
        adjustment.discounted(discount).price(emerge.cost, printed)
    }

    fn build_target_pricing_objects(
        &self,
        wizard: &CastWizard,
        object: &crate::object::GameObject,
        def: &'static baylee_cards_dsl::CardDef,
        face_idx: usize,
        form: Option<casting::SpellForm>,
    ) -> (crate::object::GameObject, crate::object::GameObject) {
        let is_fused = wizard.option == Some(CastModeKind::Fused);
        let mut baseline = object.clone();
        baseline.x_value = 0;
        if (wizard.optional_cost_paid || wizard.option == Some(CastModeKind::OptionalCost))
            && !baseline
                .riders
                .contains(&crate::object::Rider::OptionalCostPaid)
        {
            baseline.riders.push(crate::object::Rider::OptionalCostPaid);
        }
        baseline.targets.clear();
        baseline.target_players = baylee_core::ids::SeatSet::new();
        baseline.chosen_player = None;
        baseline.set_second(SmallVec::new(), None);
        baseline.set_second_players(baylee_core::ids::SeatSet::new());
        baseline.set_extra_targets(Vec::new());
        if !is_fused {
            baseline.base = std::sync::Arc::new(crate::object::Characteristics::from_face(
                def,
                face_idx,
                object.base.name,
            ));
            baseline.cache.clear();
            baseline.face_index = u8::try_from(face_idx).unwrap_or(0);
        }
        if let Some(form) = form {
            baseline = form.project(&baseline);
        }
        let mut targeted = baseline.clone();
        targeted.x_value = wizard.x;
        if wizard.bargained && !targeted.riders.contains(&crate::object::Rider::Bargained) {
            targeted.riders.push(crate::object::Rider::Bargained);
        }
        targeted.targets.clone_from(&wizard.targets);
        targeted.target_players = wizard.target_players;
        if self
            .wizard_target_req(wizard)
            .is_some_and(|req| matches!(req.spec, TargetSpec::AnyPlayer | TargetSpec::AnyOpponent))
            && let Some(p) = wizard.chosen_player
        {
            targeted.target_players.insert(p);
        }
        targeted.set_second(wizard.second_targets.clone(), None);
        targeted.set_second_players(wizard.second_target_players);
        if !wizard.extra_targets.is_empty() {
            let extra = wizard
                .extra_targets
                .iter()
                .enumerate()
                .filter_map(|(i, (targets, players))| {
                    let (_, _, req) = self.wizard_extra_clause(wizard, 2 + i)?;
                    Some(crate::object::ExtraTargetInstance {
                        targets: targets.clone(),
                        players: *players,
                        req: Some(req),
                    })
                })
                .collect();
            targeted.set_extra_targets(extra);
        }
        (baseline, targeted)
    }

    /// Recomputes cast-time dynamic cost modifiers (CR 601.2b/c -> 601.2f, such
    /// as `AbilityDef::PerExtraTargetCost` for Strive, `Filter::SpellTargetingAffected`,
    /// `Filter::TargetsPermanentYouControl`, `Modifier::ReduceCostIfTargets`, and
    /// `Modifier::AdjustSpellCostByCast` for `DistinctTargets` and `XPaid`).
    /// Idempotent across X and target stages.
    pub(in crate::engine) fn refresh_target_cost_adjustments(&self, wizard: &mut CastWizard) {
        let Some(object) = self.state.object(wizard.card) else {
            return;
        };
        let Some(def) = object.card.and_then(|c| self.lookup.card(c.index)) else {
            return;
        };
        let face_idx = wizard.face_index();
        let extra = wizard.extra_target_count();
        let strive_increase = if wizard.masked || wizard.option == Some(CastModeKind::Disguise) {
            ManaCost::ZERO
        } else {
            def.per_extra_target_cost(face_idx)
                .map_or(ManaCost::ZERO, |per| ManaCost::ZERO.combine_n(&per, extra))
        };
        let self_statics = !wizard.masked
            && wizard.option != Some(CastModeKind::Disguise)
            && casting::card_has_self_spell_cost_statics(def);
        if !self.state.effects.may_change_spell_costs() && !self_statics {
            wizard.target_increase = strive_increase;
            return;
        }
        let face = self.wizard_face(wizard);
        let form = match spend_for(&self.state, wizard, face) {
            casting::SpendFor::SpellAs(_, form) => Some(form),
            casting::SpendFor::KickedSpell(_, _, form) => form,
            _ => None,
        };
        let (baseline, targeted) =
            self.build_target_pricing_objects(wizard, object, def, face_idx, form);
        let without =
            casting::spell_adjustment_with_def(&self.state, wizard.player, &baseline, Some(def));
        let with_targets =
            casting::spell_adjustment_with_def(&self.state, wizard.player, &targeted, Some(def));
        wizard.target_increase = strive_increase.combine(
            &with_targets
                .mana_increase
                .with_less_mana(&without.mana_increase, true)
                .with_more_generic(with_targets.increase.saturating_sub(without.increase)),
        );
        wizard.target_life_increase = with_targets.life_increase;
        let extra_colored_only = with_targets
            .colored_only_reduction
            .with_less_mana(&without.colored_only_reduction, true);
        let extra_mana_red = with_targets
            .mana_reduction
            .with_less_mana(&without.mana_reduction, true);
        let avoided_increase = without.increase.saturating_sub(with_targets.increase);
        let extra_red = with_targets
            .reduction
            .saturating_sub(without.reduction)
            .saturating_add(avoided_increase);
        let mut frozen = self.frozen_spell_reduction_from(wizard, def, &without);
        frozen.total = frozen.total.saturating_add(extra_red);
        frozen.remainder = frozen.remainder.saturating_add(extra_red);
        frozen.colored_only_remainder = frozen.colored_only_remainder.combine(&extra_colored_only);
        frozen.mana_remainder = frozen.mana_remainder.combine(&extra_mana_red);
        frozen.allowance =
            casting::base_allowance(&self.state, spend_for(&self.state, wizard, face)).adjusted(
                with_targets.eligible_increase,
                with_targets
                    .increase
                    .saturating_sub(with_targets.eligible_increase),
                frozen.total.saturating_add(extra_mana_red.generic_total()),
            );
        wizard.reduction = Some(frozen);
    }
}

/// Reconstruct only the selected alternative's unreduced fixed cost. This
/// preserves credit when an option's displayed price already clamped to zero.
#[allow(clippy::too_many_lines)] // Exhaustive per-CastModeKind unreduced cost table.
fn raw_option_cost(
    state: &crate::state::GameState,
    def: &'static baylee_cards_dsl::CardDef,
    face: &baylee_cards_dsl::FaceDef,
    wizard: &CastWizard,
) -> ManaCost {
    let library_top = matches!(wizard.announced, Some(CastModeKind::LibraryTopLife { .. }));
    let plot_alt = wizard.alternative_cost == Some(CastModeKind::Plot);
    let normal = if let Some(override_cost) = wizard.override_mana_cost {
        override_cost
    } else if wizard.free || wizard.masked || library_top || plot_alt {
        ManaCost::ZERO
    } else if wizard.alternative_cost == Some(CastModeKind::Madness) {
        state
            .object(wizard.card)
            .and_then(|o| casting::effective_madness_cost(o, face))
            .expect("madness")
            .mana
    } else {
        face.mana_cost
    };
    let raw = match wizard.option {
        Some(CastModeKind::Normal | CastModeKind::Face(_)) | None => normal,
        Some(CastModeKind::OptionalCost) => {
            normal.combine(&face.optional_cost.expect("optional cost").mana)
        }
        // Only kicker's additional mana survives the alternative zero base.
        Some(CastModeKind::Kicked) if library_top || wizard.override_mana_cost.is_some() => face
            .additional_costs
            .iter()
            .fold(normal, |cost, additional| cost.combine(&additional.mana)),
        Some(CastModeKind::Kicked) => casting::kicked_mana_cost(face),
        Some(CastModeKind::Alternative(index)) => face.alternative_costs.get(index).map_or_else(
            || {
                let extra_idx = index.saturating_sub(face.alternative_costs.len());
                casting::granted_stack_alternatives(
                    state,
                    wizard.player,
                    wizard.card,
                    wizard.face_index(),
                )
                .get(extra_idx)
                .map_or(ManaCost::ZERO, |(cost, _)| *cost)
            },
            |a| a.cost.mana,
        ),
        Some(CastModeKind::Prototype) => face.prototype.expect("prototype").cost,
        Some(CastModeKind::Disguise) => const { ManaCost::parse("{3}") },
        Some(CastModeKind::Miracle) => wizard
            .override_mana_cost
            .or_else(|| {
                casting::effective_miracle_cost(
                    state,
                    state.object(wizard.card).expect("miracle card"),
                    face,
                )
            })
            .expect("miracle"),
        Some(CastModeKind::Madness) => {
            casting::effective_madness_cost(state.object(wizard.card).expect("madness card"), face)
                .expect("madness")
                .mana
        }
        Some(CastModeKind::Foretell) => casting::effective_foretell_cost(
            state.object(wizard.card).expect("foretell card"),
            face,
        )
        .expect("foretell"),
        Some(CastModeKind::Flashback) => face.flashback.expect("flashback"),
        Some(CastModeKind::BeamMeUp) => {
            casting::effective_beam_me_up_cost(state, wizard.card, face).expect("beam me up")
        }
        Some(CastModeKind::Mayhem) => {
            casting::effective_mayhem_cost(state, wizard.card, face).expect("mayhem")
        }
        Some(CastModeKind::Dash) => face.dash.expect("dash"),
        Some(CastModeKind::Blitz) => {
            casting::effective_blitz_cost(
                state,
                wizard.player,
                wizard.card,
                face,
                wizard.face_index(),
            )
            .expect("blitz")
            .mana
        }
        Some(CastModeKind::Warp) => {
            casting::effective_warp_cost(state, state.object(wizard.card).expect("warp card"), face)
                .expect("warp")
                .mana
        }
        Some(CastModeKind::Sneak) => {
            casting::sneak_cost_for(
                state,
                wizard.player,
                wizard.card,
                Some(def),
                wizard.face_index(),
            )
            .expect("sneak")
            .mana
        }
        Some(CastModeKind::Awaken) => {
            super::wave10b::face_awaken(def, wizard.face_index())
                .expect("awaken")
                .1
                .mana
        }
        Some(CastModeKind::Emerge) => wizard.chosen_emerge().expect("emerge").cost,
        Some(CastModeKind::Fused) => def.faces[0].mana_cost.combine(&def.faces[1].mana_cost),
        Some(CastModeKind::Mutate) => face.mutate.expect("mutate"),
        Some(CastModeKind::Bestow) => face.bestow.expect("bestow").mana,
        Some(CastModeKind::JumpStart | CastModeKind::Retrace) => face.mana_cost,
        Some(CastModeKind::Escape) => face.escape.expect("escape").cost,
        Some(CastModeKind::Impending) => face.impending.expect("impending").1,
        Some(CastModeKind::Plot | CastModeKind::PlayLandFace(_)) => ManaCost::ZERO,
        Some(
            CastModeKind::Dungeon(_)
            | CastModeKind::DungeonRoom { .. }
            | CastModeKind::MutatePosition(_)
            | CastModeKind::Colors(_)
            | CastModeKind::Counter(_)
            | CastModeKind::Permission(_)
            | CastModeKind::EscapeGranted { .. }
            | CastModeKind::LibraryTopLife { .. }
            | CastModeKind::SpellEnding(_)
            | CastModeKind::VoteOption(_),
        ) => {
            unreachable!("resolution choices are not spell costs")
        }
        Some(CastModeKind::Mode(index)) => {
            modal_single_cost(def, wizard.face_index(), index, normal, library_top)
        }
        Some(CastModeKind::Modes(set)) => {
            modal_set_cost(def, face, wizard.face_index(), set, normal)
        }
        Some(CastModeKind::RepeatedModes(packed)) => {
            modal_repeated_set_cost(def, wizard.face_index(), packed, normal)
        }
    };
    let raw = if wizard.option != Some(CastModeKind::Kicked)
        && (wizard.selected_alt_grant().is_some_and(|r| r.kicked)
            || matches!(
                wizard.announced,
                Some(
                    CastModeKind::EscapeGranted { kicked: true, .. }
                        | CastModeKind::LibraryTopLife { kicked: true, .. }
                )
            )) {
        face.additional_costs
            .iter()
            .fold(raw, |cost, additional| cost.combine(&additional.mana))
    } else {
        raw
    };
    wizard
        .selected_alt_grant()
        .and_then(|r| r.extra_cost)
        .map_or(raw, |extra| raw.combine(&extra.mana))
}

fn modal_single_cost(
    def: &baylee_cards_dsl::CardDef,
    face_idx: usize,
    index: usize,
    normal: ManaCost,
    library_top: bool,
) -> ManaCost {
    def.abilities_for_face(face_idx)
        .iter()
        .find_map(|ability| {
            let (modes, ..) = ability.modal_spell()?;
            let mode = modes.get(index)?;
            // A cost-overriding mode is another alternative cost, which
            // the library-top reader does not combine with this route.
            Some(if library_top {
                normal
            } else {
                mode.cost_override.unwrap_or(normal)
            })
        })
        .expect("modal spell")
}

fn modal_set_cost(
    def: &baylee_cards_dsl::CardDef,
    face: &baylee_cards_dsl::FaceDef,
    face_idx: usize,
    set: u8,
    normal: ManaCost,
) -> ManaCost {
    def.abilities_for_face(face_idx)
        .iter()
        .find_map(|ability| {
            let (modes, choose, _) = ability.modal_spell()?;
            let base = casting::mode_set_cost(normal, modes, set);
            Some(
                if choose.is_one()
                    && let Some(entwine) = face.entwine
                {
                    base.combine(&entwine.mana)
                } else {
                    base
                },
            )
        })
        .expect("modal spell")
}

fn modal_repeated_set_cost(
    def: &baylee_cards_dsl::CardDef,
    face_idx: usize,
    packed: u32,
    normal: ManaCost,
) -> ManaCost {
    def.abilities_for_face(face_idx)
        .iter()
        .find_map(|ability| {
            let (modes, ..) = ability.modal_spell()?;
            Some(casting::repeated_mode_set_cost(normal, modes, packed))
        })
        .expect("modal spell")
}
