//! Reading an effect and the chain of sub-abilities it hands on to, with
//! the "unless" a player may pay.

use baylee_core::types::SubtypeKind;

use super::copy_haste::CopyHaste;
use super::trace::{self, Reader};
use super::{
    BlockRole, CLUE_TOKEN_SCRIPT, Chain, Params, Price, Tx, Unless, asks_for_an_object,
    counter_kind, generic_mana, is_supported_api, keyword_const,
};

#[derive(Clone, Copy)]
#[allow(clippy::struct_excessive_bools)]
pub(super) struct LineFlags {
    pub(super) targets_here: bool,
    pub(super) targets_a_player: bool,
    pub(super) single_target: bool,
    pub(super) prior_target_used: bool,
}

impl Tx<'_> {
    /// One effect and everything its `SubAbility$` chain adds.
    pub(super) fn chain_once(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let chosen = self.has_resolution_chosen_number
            || chain
                .effects
                .iter()
                .any(|e| e.starts_with("Effect::ChooseNumberEx {"));
        let saved = std::mem::replace(&mut self.has_resolution_chosen_number, chosen);
        let chosen_color = self.has_chosen_color()
            || chain
                .effects
                .iter()
                .any(|effect| effect == "Effect::ChooseColor");
        let saved_color = std::mem::replace(&mut self.has_resolution_chosen_color, chosen_color);
        let chosen_name = self.has_resolution_chosen_name
            || chain
                .effects
                .iter()
                .any(|effect| effect.starts_with("Effect::ChooseCardName {"));
        let saved_name = std::mem::replace(&mut self.has_resolution_chosen_name, chosen_name);
        let saved_single_player = self.current_single_player_rel;
        let saved_opponent_target = self.current_opponent_target;
        let saved_obj_target = self.current_object_target;
        let saved_spell_target = self.current_spell_target;
        let had_lose_life = chain
            .effects
            .iter()
            .any(|effect| effect.contains("Effect::LoseLife {"));
        let saved_lose_life = std::mem::replace(&mut self.chain_prev_lose_life, had_lose_life);
        let saved_removed_counters = self.chain_prev_removed_counters;
        let saved_countered = self.countered_this_way;
        let saved_rem_cmc = self.remembered_cmc;
        let saved_counter_rem_target = self.counter_remembered_target;
        let saved_wave28_obj_tgt = self.wave28_chain_has_object_target;
        let saved_wave28_rem_player = self.wave28_remembered_target_player;
        if !self.in_chain_resolution {
            self.wave28_chain_has_object_target = self.wave28_tree_may_target_object(spec);
            self.wave28_remembered_target_player = false;
        }
        let saved_in_chain = std::mem::replace(&mut self.in_chain_resolution, true);
        let result = trace::reading(Reader::Chain, spec, || self.chain_inner(spec, chain))
            .and_then(|()| self.hold_to_several_players(chain));
        if result.is_some() && !saved_in_chain {
            self.order_draw_and_discard(&mut chain.effects);
            self.counters_from_exiled_card(&mut chain.effects);
        }
        self.in_chain_resolution = saved_in_chain;
        self.wave28_remembered_target_player = saved_wave28_rem_player;
        self.wave28_chain_has_object_target = saved_wave28_obj_tgt;
        self.remembered_cmc = saved_rem_cmc;
        self.counter_remembered_target = saved_counter_rem_target;
        self.countered_this_way = saved_countered;
        self.chain_prev_removed_counters = saved_removed_counters;
        self.chain_prev_lose_life = saved_lose_life;
        self.current_spell_target = saved_spell_target;
        self.current_object_target = saved_obj_target;
        self.current_single_player_rel = saved_single_player;
        self.current_opponent_target = saved_opponent_target;
        self.has_resolution_chosen_name = saved_name;
        self.has_resolution_chosen_color = saved_color;
        self.has_resolution_chosen_number = saved;
        result
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn chain_inner(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let Some((mut api, mut p)) = Params::parse(spec) else {
            return self.deny("an ability spec with no `$` in it".to_string());
        };
        let starts_whenever = api == "ImmediateTrigger"
            && p.peek("TriggerDescription")
                .or_else(|| p.peek("SpellDescription"))
                .is_some_and(|d| d.trim_start().starts_with("Whenever "));
        let graveyard_description =
            if p.peek("Origin") == Some("Graveyard") || p.peek("TgtZone") == Some("Graveyard") {
                p.take("SpellDescription")
            } else {
                None
            };
        p.drop_prose();
        if self.is_plane()
            && chain.effects.is_empty()
            && chain.target.is_none()
            && let Some((effect, target)) = self.plane_instruction(&api, &p)
        {
            chain.target = target;
            chain.effects.push(effect);
            return Some(());
        }
        if self.outgrown_check.is_some()
            && p.peek("ConditionCheckSVar") == self.outgrown_check.as_deref()
        {
            p.take("ConditionCheckSVar");
        }
        if Self::lane_mixed2_asks_cast_from_hand(&api, &p) {
            return self.lane_mixed2_cast_from_hand_step(spec, p, chain);
        }
        let attacked = self.lane_triggers2_take_attacked(&mut p);
        let whom = attacked.is_some();
        chain.effects.extend(attacked);
        if api == "Dig" && p.has("Attacking") && (whom || !self.zones_only_attacks_off_the_top(&p))
        {
            return self.lane_triggers2_dig_attacking(p, chain);
        }
        if api == "Pump" && Self::is_bare_target_only_pump(&p) {
            api = "TargetOnly".to_string();
        }
        // Upstream's spelling since November 2026 of a pump that only
        // schedules its `AtEOT$` for its own source ("sacrifice it at the
        // beginning of the next end step"): `DB$ EndOfTurn | Defined$ Self |
        // AtEOT$ Sacrifice` was `DB$ Pump | Defined$ Self | AtEOT$ Sacrifice`
        // (Brackwater Elemental), and reads the same.
        if api == "EndOfTurn"
            && p.peek("Defined") == Some("Self")
            && p.has("AtEOT")
            && !p.has("NumAtt")
            && !p.has("NumDef")
            && !p.has("KW")
        {
            api = "Pump".to_string();
        }
        if self.damage_trigger_finds_sources
            && matches!(
                p.peek("Defined"),
                Some("TriggeredSources" | "TriggeredSpellAbilityTargets")
            )
        {
            return self.lane_triggers_those(&api, p, chain);
        }
        chain.could_add_mana |= api == "Mana";
        chain.moves_library |= Self::line_moves_library(&api, &p);
        if api == "ChangeZoneAll"
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Exile")
            && p.peek("RememberChanged") == Some("True")
            && self.on_a_spell
            && chain.effects.is_empty()
            && chain.target.is_none()
            && self
                .named_step(p.peek("SubAbility"))
                .is_some_and(|(api, grant)| {
                    api == "Effect"
                        && grant.peek("ForgetOnMoved") == Some("Exile")
                        && self
                            .named_step(grant.peek("SubAbility"))
                            .is_some_and(|(api, delay)| {
                                api == "DelayedTrigger"
                                    && delay.peek("PresentZone") == Some("Exile")
                            })
                })
        {
            return self.graveyard_exile_chain(p, chain);
        }
        if api == "Draw"
            && self.trigger_mode.is_some()
            && p.has("Cost")
            && p.peek("Cost")
                .is_some_and(|cost| cost.starts_with("PayLife<"))
            && p.has("NumCards")
            && spec.starts_with("AB$")
        {
            return self.life_for_cards(p, chain);
        }
        if api == "Draw" && p.peek("UnlessCost") == Some("Discard<1/Hand>") {
            return self.hand_for_cards(p, chain);
        }
        if Self::is_face_down_search(&api, &p) {
            return self.face_down_search_chain(p, chain);
        }
        if api == "UntapAll"
            && p.peek("RememberUntapped") == Some("True")
            && chain.target.is_none()
            && chain.second_target.is_none()
            && chain.third_target.is_none()
        {
            let effect = self.toggle_tap_all_effect(&p)?;
            chain.effects.push(effect);
            return Some(());
        }
        let had_first_target = chain.target.is_some();
        self.lane_effects_if_it_changed_hands(&api, &mut p, had_first_target);
        let had_second_target = chain.second_target.is_some();
        let had_third_target = chain.third_target.is_some();
        if api == "Effect"
            && chain.target.is_none()
            && p.has("ValidTgts")
            && p.peek("ReplacementEffects").is_some()
            && !p.has("UnlessCost")
            && !p.has("Condition")
            && !p.has("ConditionCheckSVar")
            && !p.has("ConditionPresent")
            && !p.has("AtEOT")
            && !p.has("ReplaceDyingDefined")
        {
            let mut probe = p.clone();
            let shield_sub = probe.take("SubAbility");
            let saved_target = chain.target.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) = self.prevention_effect_shield(probe.clone(), chain) {
                Self::push_effects_merging_kicked(&mut chain.effects, effects);
                return self.chain_sub_ability(shield_sub, chain);
            }
            chain.target = saved_target;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
        }
        if api == "Effect"
            && chain.target.is_some()
            && chain.second_target.is_none()
            && p.has("ValidTgts")
            && p.peek("ReplacementEffects").is_some()
            && p.peek("RememberObjects") == Some("ParentTarget")
            && !p.has("UnlessCost")
            && !p.has("AtEOT")
            && !p.has("ReplaceDyingDefined")
            && self.redirect_two_target_effect(&p, chain).is_some()
        {
            return Some(());
        }
        if let Some(outcome) =
            self.wave18a_try_special_chain(&api, &p, graveyard_description.as_deref(), chain)
        {
            return outcome.into_option();
        }
        if api == "PutCounter"
            && p.has("DividedAsYouChoose")
            && chain.effects.is_empty()
            && chain.target.is_none()
            && chain.second_target.is_none()
            && !p.has("UnlessCost")
            && !p.has("Condition")
            && !p.has("ConditionCheckSVar")
            && !p.has("ConditionPresent")
            && !p.has("ConditionDefined")
            && !p.has("AtEOT")
            && !p.has("ReplaceDyingDefined")
        {
            return self.wave24a_divided_counters_chain(p, chain);
        }
        if self.capture_scope.is_none()
            && api == "Cleanup"
            && p.peek("ClearRemembered") == Some("True")
            && p.has("SubAbility")
            && self.wave28a_sub_leads_to_capture(p.peek("SubAbility"))
        {
            let mut probe = p.clone();
            probe.take("ClearRemembered");
            let next = probe.take("SubAbility");
            if probe.exhausted() {
                let prev = std::mem::replace(&mut self.preceded_by_cleanup, true);
                let res = self.chain_sub_ability(next, chain);
                self.preceded_by_cleanup = prev;
                return res;
            }
        }
        if api == "DealDamage"
            && p.has("ExcessSVar")
            && chain.target.is_none()
            && chain.second_target.is_none()
            && !p.has("DamageSource")
            && !p.has("DividedAsYouChoose")
            && !p.has("UnlessCost")
            && !p.has("Condition")
            && !p.has("ConditionCheckSVar")
            && !p.has("ConditionPresent")
            && !p.has("ConditionDefined")
            && !p.has("AtEOT")
            && !p.has("ReplaceDyingDefined")
        {
            let saved_effects_len = chain.effects.len();
            let saved_target = chain.target.clone();
            let saved_up_to = chain.target_up_to;
            let saved_exact = chain.target_exact;
            let saved_range = chain.target_range;
            let saved_is_x = chain.target_is_x;
            let saved_up_to_x = chain.target_up_to_x;
            let saved_distinct_cmc = chain.target_distinct_mana_values;
            let saved_constraint = chain.target_constraint;
            let saved_second = chain.second_target.clone();
            let saved_second_up_to = chain.second_target_up_to;
            let saved_second_range = chain.second_target_range;
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if self.excess_damage_chain(spec, chain).is_some() {
                return Some(());
            }
            let first_err = self.unclaimed.borrow().clone();
            chain.effects.truncate(saved_effects_len);
            chain.target = saved_target;
            chain.target_up_to = saved_up_to;
            chain.target_exact = saved_exact;
            chain.target_range = saved_range;
            chain.target_is_x = saved_is_x;
            chain.target_up_to_x = saved_up_to_x;
            chain.target_distinct_mana_values = saved_distinct_cmc;
            chain.target_constraint = saved_constraint;
            chain.second_target = saved_second;
            chain.second_target_up_to = saved_second_up_to;
            chain.second_target_range = saved_second_range;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            if self
                .wave24a_single_excess_damage_chain(spec, chain)
                .is_some()
            {
                return Some(());
            }
            if self.unclaimed.borrow().is_none() {
                if let Some(err) = first_err {
                    *self.unclaimed.borrow_mut() = Some(err);
                } else {
                    self.note("unclaimed parameter `DealDamage.ExcessSVar`".to_string());
                }
            }
            return None;
        }
        if api == "DealDamage"
            && p.has("DivideEvenly")
            && self.wave29_fireball_deal_damage(&p, chain).is_some()
        {
            return Some(());
        }
        if self.lane_whole(&api, &p, chain).is_some()
            || self
                .lane_targets_second_group(&api, &p, spec, chain)
                .is_some()
        {
            return Some(());
        }
        let mut local_kicked_target: Option<String> = None;
        let (targets_here, mut sub) = if let Some(child_sub) =
            self.try_kicked_target_replacement(&api, &mut p, chain)
        {
            (true, child_sub)
        } else if self.lane_targets_kicked_instead(&api, &p, chain).is_some() {
            return Some(());
        } else if let Some(kicked_target) = self.try_kicked_only_target(&api, &mut p, chain) {
            local_kicked_target = Some(kicked_target);
            (true, p.take("SubAbility"))
        } else {
            p.claim_label("ValidTgtsDesc", "ValidTgts");
            let valid = p.take("ValidTgts");
            let targets_here = valid.is_some();
            if let Some(valid) = valid {
                // CR 702.33g: a target of a part that happens only if the
                // spell was kicked is chosen only then. A target line
                // gated on kicking that no rule above turned into
                // `kicked_targets` would be demanded on every cast.
                let if_paid = self.lane_effects_target_if_paid(&mut p, chain);
                if if_paid.is_none() && self.line_is_gated_on_kicking(&p) {
                    return self.deny(if chain.target.is_some() {
                        "a kicked-only second target".to_string()
                    } else if p.peek("Condition") == Some("Kicked") {
                        "an unsupported kicked-only target".to_string()
                    } else {
                        "a target behind a kicked condition read through \
                             `ConditionCheckSVar$` or `ConditionPresent$`"
                            .to_string()
                    });
                }
                if if_paid.is_none() && self.line_is_gated_on_optional_cost(&p) {
                    return self.deny("a target behind an `OptionalCost` condition".to_string());
                }
                self.chain_target(
                    &api,
                    &mut p,
                    &valid,
                    chain,
                    graveyard_description.as_deref(),
                )?;
                if let Some(another) = if_paid {
                    self.lane_effects_mark_if_paid(chain, another)?;
                }
            }
            (targets_here, p.take("SubAbility"))
        };
        let second_target_here = !had_second_target && chain.second_target.is_some();
        // "Damage equal to that permanent's mana value to target creature":
        // within the second target's scope every amount is about that one.
        if second_target_here
            && p.peek("NumDmg")
                .and_then(|amount| self.svars.get(amount))
                .is_some_and(|def| def.trim() == "ParentTargeted$CardManaCost")
        {
            return self.deny("an amount of the first target dealt to a second".to_string());
        }
        let third_target_here = !had_third_target && chain.third_target.is_some();
        let chain_single_player = chain.target.as_deref().is_some_and(|t| {
            matches!(
                t,
                "TargetSpec::AnyPlayer"
                    | "TargetSpec::AnyOpponent"
                    | "TargetSpec::PlayerWhoAttackedThisTurn"
                    | "TargetSpec::ActiveOpponent"
            )
        }) && chain.target_exact.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && !chain.has_times_kicked_target()
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n <= 1);
        let chain_obj_target = chain
            .target
            .as_deref()
            .is_some_and(|t| t.starts_with("TargetSpec::Object("))
            && chain.target_exact.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && !chain.has_times_kicked_target()
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n <= 1);
        self.current_opponent_target = chain_single_player
            && chain.target.as_deref() == Some("TargetSpec::AnyOpponent")
            && !second_target_here
            && !had_second_target;
        self.current_single_player_rel = if chain_single_player {
            if second_target_here || had_second_target {
                Some("PlayerRel::FirstTargetPlayerOrController")
            } else {
                Some("PlayerRel::Chosen")
            }
        } else {
            None
        };
        let chain_spell_target = chain
            .target
            .as_deref()
            .is_some_and(|t| t.starts_with("TargetSpec::Spell("))
            && chain.target_exact.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n <= 1);
        self.current_object_target = chain_obj_target;
        self.current_spell_target = chain_spell_target;
        if api == "DealDamage"
            && self.prints_simultaneous_damage_to_controller()
            && let Some((effects, next)) =
                self.damage_pair(p.clone(), sub.as_deref(), chain, targets_here)
        {
            chain.effects.extend(effects);
            return self.chain_sub_ability(next, chain);
        }
        // The chosen-source shield is three lines in the reference and one
        // sentence on the card: its `SubAbility$` is part of the sentence,
        // not the next one, so this rule reads the rest of the chain itself.
        if api == "ChooseSource" {
            let saved_p = p.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            let effects = if let Some(effects) = self.prevent_from_chosen_source(p, sub.as_deref())
            {
                effects
            } else {
                let sub_has_targets = sub
                    .as_deref()
                    .and_then(|s| self.svars.get(s))
                    .is_some_and(|body| body.contains("ValidTgts$"));
                if !sub_has_targets {
                    return None;
                }
                let first_err = self.unclaimed.borrow().clone();
                *self.unclaimed.borrow_mut() = saved_unclaimed;
                self.body.statics.truncate(saved_statics_len);
                if let Some(effects) =
                    self.prevent_from_chosen_source_chained(saved_p, sub.as_deref(), chain)
                {
                    effects
                } else {
                    if first_err.is_some() {
                        *self.unclaimed.borrow_mut() = first_err;
                    }
                    return None;
                }
            };
            chain.effects.extend(effects);
            return Some(());
        }
        if api == "ChooseNumber" {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_effects_len = chain.effects.len();
            let saved_target = chain.target.clone();
            let saved_second = chain.second_target.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if self
                .try_choose_number_repeat_chain(&p, &mut sub, chain)
                .is_some()
            {
                return self.chain_sub_ability(sub, chain);
            }
            p.clone_from(&saved_p);
            sub.clone_from(&saved_sub);
            chain.effects.truncate(saved_effects_len);
            chain.target.clone_from(&saved_target);
            chain.second_target.clone_from(&saved_second);
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
            if self
                .wave16c_choose_number_chain(&mut p, &mut sub, targets_here, chain)
                .is_some()
            {
                return Some(());
            }
            p.clone_from(&saved_p);
            sub.clone_from(&saved_sub);
            chain.effects.truncate(saved_effects_len);
            chain.target.clone_from(&saved_target);
            chain.second_target.clone_from(&saved_second);
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
            if self
                .choices_choose_number_chain(&mut p, &mut sub, targets_here, chain)
                .is_some()
            {
                return self.chain_sub_ability(sub, chain);
            }
            p.clone_from(&saved_p);
            sub.clone_from(&saved_sub);
            chain.effects.truncate(saved_effects_len);
            chain.target.clone_from(&saved_target);
            chain.second_target.clone_from(&saved_second);
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
        }
        if api == "ChooseColor" {
            return self.choose_color_chain(p, sub.as_deref(), chain);
        }
        if api == "ChooseType" {
            return self.choose_type_chain(p, sub.as_deref(), chain);
        }
        if api == "ChoosePlayer" {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_effects_len = chain.effects.len();
            let saved_target = chain.target.clone();
            let saved_second = chain.second_target.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) = self.choose_player_effect(&mut p, sub.as_deref()) {
                chain.effects.extend(effects);
                return Some(());
            }
            p.clone_from(&saved_p);
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
            if let Some(effects) = self.choose_player_chain(&mut p, &mut sub, targets_here, chain) {
                chain.effects.extend(effects);
                return self.chain_sub_ability(sub, chain);
            }
            p.clone_from(&saved_p);
            sub.clone_from(&saved_sub);
            chain.effects.truncate(saved_effects_len);
            chain.target.clone_from(&saved_target);
            chain.second_target.clone_from(&saved_second);
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
            if let Some(effects) =
                self.wave16c_choose_player_chain(&mut p, &mut sub, targets_here, chain)
            {
                chain.effects.extend(effects);
                return self.chain_sub_ability(sub, chain);
            }
            p.clone_from(&saved_p);
            sub.clone_from(&saved_sub);
            chain.effects.truncate(saved_effects_len);
            chain.target.clone_from(&saved_target);
            chain.second_target.clone_from(&saved_second);
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
            if let Some(effects) =
                self.choices_choose_player_chain(&mut p, &mut sub, targets_here, chain)
            {
                chain.effects.extend(effects);
                return self.chain_sub_ability(sub, chain);
            }
            if saved_p.peek("RememberChosen") == Some("True") && saved_sub.is_some() {
                p.clone_from(&saved_p);
                sub.clone_from(&saved_sub);
                chain.effects.truncate(saved_effects_len);
                chain.target.clone_from(&saved_target);
                chain.second_target.clone_from(&saved_second);
                self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
                self.body.statics.truncate(saved_statics_len);
            } else {
                return None;
            }
        }
        if api == "GenericChoice" {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_effects_len = chain.effects.len();
            let saved_target = chain.target.clone();
            let saved_second = chain.second_target.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) =
                self.guess_named_card_effect(p, sub.as_deref(), chain.target.as_deref())
            {
                chain.effects.extend(effects);
                return Some(());
            }
            sub.clone_from(&saved_sub);
            chain.effects.truncate(saved_effects_len);
            chain.target.clone_from(&saved_target);
            chain.second_target.clone_from(&saved_second);
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
            if let Some(effects) = self.wave18b_try_generic_choice_chain(
                saved_p.clone(),
                &mut sub,
                targets_here,
                chain,
            ) {
                chain.effects.extend(effects);
                return self.chain_sub_ability(sub, chain);
            }
            sub.clone_from(&saved_sub);
            chain.effects.truncate(saved_effects_len);
            chain.target.clone_from(&saved_target);
            chain.second_target.clone_from(&saved_second);
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
            if let Some(effects) = self.wave30_top_try_generic_choice_change_text(
                saved_p.clone(),
                &mut sub,
                targets_here,
                chain,
            ) {
                chain.effects.extend(effects);
                return self.chain_sub_ability(sub, chain);
            }
            sub = saved_sub;
            chain.effects.truncate(saved_effects_len);
            chain.target = saved_target;
            chain.second_target = saved_second;
            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
            self.body.statics.truncate(saved_statics_len);
            let about = saved_p.clone();
            if let Some(effects) = self.choose_one_effect(saved_p.clone(), chain.target.as_deref())
            {
                chain.effects.extend(effects);
            } else if let Some(effects) =
                self.values_choose_about_target(about, chain.target.as_deref())
            {
                chain.effects.extend(effects);
            } else {
                *self.unclaimed.borrow_mut() = saved_unclaimed;
                self.body.statics.truncate(saved_statics_len);
                self.lane_effects2_faced_choice(&api, &saved_p, targets_here, chain)?;
            }
            return self.chain_sub_ability(sub, chain);
        }
        if api == "Charm" && p.has("ChoiceRestriction") {
            return self.deny("a restricted modal choice outside a modal trigger".to_string());
        }
        if api == "Bookkeeping"
            && let Some(effects) = self.wave18b_try_bookkeeping_chain(
                &p,
                &mut sub,
                chain.target.clone().as_deref(),
                chain,
            )
        {
            chain.effects.extend(effects);
            return self.chain_sub_ability(sub, chain);
        }
        if api == "Discard"
            && p.peek("RememberDiscarded") == Some("True")
            && sub.is_some()
            && let Some(effects) = self.wave18b_try_creeping_dread(&p, sub.as_deref())
        {
            chain.effects.extend(effects);
            return Some(());
        }
        if (api == "Discard" && p.has("RememberDiscarded")
            || api == "TargetOnly" && p.peek("RememberObjects") == Some("TargetedController"))
            && !second_target_here
            && let Some(()) = self.lane_effects2_spread_over_steps(&api, &p, sub.as_deref(), chain)
        {
            return Some(());
        }
        if api == "TargetOnly"
            && !second_target_here
            && sub.is_some()
            && let Some(effects) = self.wave18b_try_unforge(&p, targets_here, sub.as_deref(), chain)
        {
            chain.effects.extend(effects);
            return Some(());
        }
        if api == "TargetOnly"
            && !second_target_here
            && sub.is_some()
            && self.try_target_same_name_zone_all_chain(&mut p, targets_here, &mut sub, chain)
        {
            return self.chain_sub_ability(sub, chain);
        }
        if api == "TargetOnly"
            && !second_target_here
            && sub.is_some()
            && let Some(effects) =
                self.wave30_top_try_target_only_must_block(&p, targets_here, sub.as_deref(), chain)
        {
            chain.effects.extend(effects);
            return Some(());
        }
        if api == "Destroy"
            && !targets_here
            && !second_target_here
            && sub.is_some()
            && let Some(effects) =
                self.wave30_top_try_destroy_self_unless_then(&p, sub.as_deref(), chain)
        {
            chain.effects.extend(effects);
            return Some(());
        }
        if api == "Nothing"
            && (self.on_a_spell && spec.trim_start().starts_with("SP$")
                || spec.trim_start().starts_with("AB$") && self.trigger_mode.is_some())
            && !targets_here
            && chain.target.is_none()
            && chain.effects.is_empty()
            && sub.is_none()
            && p.exhausted()
        {
            chain.effects.push("Effect::Sequence(&[])".to_string());
            return Some(());
        }
        if api == "ChangeZone"
            && targets_here
            && !second_target_here
            && sub.is_some()
            && p.peek("Origin") == Some("Battlefield")
            && p.peek("Destination") == Some("Exile")
            && self.sub_is_api(sub.as_deref(), "ChangeZoneAll")
        {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if self.try_exile_and_purge_hand_same_name(&mut p, &mut sub, chain) {
                return self.chain_sub_ability(sub, chain);
            }
            p = saved_p;
            sub = saved_sub;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
        }
        if api == "DestroyAll"
            && p.peek("ValidCards") == Some("Permanent.!TriggeredCard+sharesNameWith TriggeredCard")
            && let Some(effects) = self.wave18b_try_eye_of_singularity_etb_other(&p, sub.as_deref())
        {
            chain.effects.extend(effects);
            return Some(());
        }
        if api == "PutCounter"
            && p.peek("RememberTargets") == Some("True")
            && self.sub_is_api(sub.as_deref(), "GenericChoice")
            && let Some(effects) = self.wave18b_try_put_counter_remember_targets_chain(
                &p,
                &mut sub,
                targets_here,
                chain,
            )
        {
            chain.effects.extend(effects);
            return self.chain_sub_ability(sub, chain);
        }
        if api == "RepeatEach"
            && chain.target.is_none()
            && !had_second_target
            && !p.has("SubAbility")
            && p.peek("RepeatPlayers") == Some("Player")
            && p.has("RepeatSubAbility")
            && let Some(effects) = self.wave29_top_pox_repeat_each(&mut p)
        {
            chain.effects.extend(effects);
            return Some(());
        }
        if api == "RepeatEach"
            && chain.target.is_none()
            && let Some(effect) = self.lane_mixed2_each_exiles_all_but(&p)
        {
            chain.effects.push(effect);
            return self.chain_sub_ability(sub, chain);
        }
        if api == "VillainousChoice" {
            self.lane_effects2_faced_choice(&api, &p, targets_here, chain)?;
            return self.chain_sub_ability(sub, chain);
        }
        if api == "RepeatEach" && p.has("RepeatOptionalForEachPlayer") {
            return self.lane_effects2_each_may(&p, sub.as_deref(), chain);
        }
        if api == "RepeatEach" {
            if let Some(effect) = self.values_auras_to_players(&p) {
                chain.effects.push(effect);
                return self.chain_sub_ability(sub, chain);
            }
            if let Some(effect) = self.for_each_captured(&p, chain) {
                chain.effects.push(effect);
                return self.chain_sub_ability(sub, chain);
            }
            if let Some((effects, next)) = self.earlier_strongest_sacrificed(&p, sub.as_deref()) {
                chain.effects.extend(effects);
                return self.chain_sub_ability(next, chain);
            }
            if let Some(effects) = self.choices_join_forces(&p, sub.as_deref(), chain) {
                chain.effects.extend(effects);
                return Some(());
            }
            if let Some(effects) = self.wave18b_try_eye_of_singularity_etb(&p, sub.as_deref()) {
                chain.effects.extend(effects);
                return Some(());
            }
            let saved_p = p.clone();
            let saved_effects_len = chain.effects.len();
            let saved_target = chain.target.clone();
            let saved_second = chain.second_target.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if self.repeat_each_chain(p, sub.as_deref(), chain).is_some() {
                return Some(());
            }
            let first_err = self.unclaimed.borrow().clone();
            chain.effects.truncate(saved_effects_len);
            chain.target = saved_target;
            chain.second_target = saved_second;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            if self
                .wave23a_repeat_each_object_chain(saved_p, sub.as_deref(), chain)
                .is_some()
            {
                return Some(());
            }
            if self.unclaimed.borrow().is_none() && first_err.is_some() {
                *self.unclaimed.borrow_mut() = first_err;
            }
            return None;
        }
        if api == "Repeat" {
            if let Some(effects) = self.choices_plague_of_vermin(&p, sub.as_deref()) {
                chain.effects.extend(effects);
                return Some(());
            }
            if let Some(effects) = self.wave18b_try_tainted_pact(&p, sub.as_deref()) {
                chain.effects.extend(effects);
                chain.moves_library = true;
                return Some(());
            }
            if let Some(eff) = self.try_mana_clash_chain(&p, sub.as_deref(), targets_here, chain) {
                chain.effects.push(eff);
                return Some(());
            }
            if let Some(effects) = self.try_fiery_gambit_repeat(&p, sub.as_deref(), chain) {
                chain.effects.extend(effects);
                return Some(());
            }
            return self.repeat_process_chain(p, sub.as_deref(), chain);
        }
        if api == "Draw"
            && p.peek("Upto") == Some("True")
            && p.has("RememberDrawn")
            && self.sub_is_api(sub.as_deref(), "RepeatEach")
        {
            return self.values_life_for_fewer_drawn_chain(&p, sub.as_deref(), chain);
        }
        if api == "StoreSVar"
            && let Some(acc_var) = self.join_forces_acc_var.clone()
            && p.take("SVar").as_deref() == Some(acc_var.trim())
            && p.take("Type").as_deref() == Some("Number")
            && p.take("Expression").as_deref() == Some("0")
            && p.exhausted()
        {
            return self.chain_sub_ability(sub, chain);
        }
        if api == "StoreSVar" && self.lane_mixed2_sets_switch(&p, "0") {
            return self.chain_sub_ability(sub, chain);
        }
        // An empty line between two abilities of the printed text.
        if api == "BlankLine" && p.exhausted() {
            return self.chain_sub_ability(sub, chain);
        }
        if api == "Vote" {
            return self.vote_chain(p, sub.as_deref(), chain);
        }
        if !second_target_here && api == "NameCard" && sub.is_some() {
            if self
                .wave29d_try_name_card_reveal_random(&p, sub.as_deref(), chain)
                .is_some()
            {
                return Some(());
            }
            let saved_target = chain.target.clone();
            let saved_effects_len = chain.effects.len();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if self
                .try_name_card_chain(&p, sub.as_deref(), targets_here, chain)
                .is_some()
            {
                return Some(());
            }
            chain.target = saved_target;
            chain.effects.truncate(saved_effects_len);
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
        }
        if !second_target_here
            && chain.effects.is_empty()
            && self.capture_scope.is_none()
            && self.trigger_mode.is_none()
            && api == "Token"
            && p.peek("RememberTokens") == Some("True")
            && self.sub_is_api(sub.as_deref(), "RepeatEach")
        {
            let saved_target = chain.target.clone();
            let saved_effects_len = chain.effects.len();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if self
                .wave26f_token_found_trigger_chain(spec, chain)
                .is_some()
            {
                return Some(());
            }
            chain.target = saved_target;
            chain.effects.truncate(saved_effects_len);
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
        }
        let is_choose_card_delayed_target_only = api == "ChooseCard"
            && targets_here
            && !second_target_here
            && !had_second_target
            && !p.has("Choices")
            && !p.has("ChoiceZone")
            && !p.has("DefinedCards")
            && !p.has("AtRandom")
            && !p.has("DifferentNames")
            && !p.has("WithDifferentPowers")
            && !p.has("WithTotalPower")
            && !p.has("EachBasicType")
            && !p.has("ChooseEach")
            && !p.has("ControlledByPlayer")
            && !p.has("MinAmount")
            && !p.has("Amount")
            && !p.has("TargetMin")
            && !p.has("TargetMax")
            && !p.has("RememberChosen")
            && !p.has("ImprintChosen")
            && !p.has("Secretly")
            && !p.has("StartingWith")
            && !p.has("Mandatory")
            && !p.has("Optional")
            && self.sub_is_api(sub.as_deref(), "DelayedTrigger");
        if !second_target_here
            && !is_choose_card_delayed_target_only
            && (matches!(api.as_str(), "ChooseCard" | "PeekAndReveal" | "Reveal")
                || (api == "RevealHand" && (p.has("RememberRevealed") || p.has("ImprintRevealed"))))
        {
            let target = local_kicked_target.or_else(|| {
                if had_second_target {
                    None
                } else {
                    Self::effect_target(chain)
                }
            });
            let targets_a_player =
                targets_here && target.as_deref() == Some("TargetSpec::Player(PlayerRel::Chosen)");
            if api == "RevealHand" {
                let saved_effects_len = chain.effects.len();
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                let saved_target = chain.target.clone();
                let saved_second = chain.second_target.clone();
                if let Some(()) = self.reveal_hand_remembered_chain(
                    &p,
                    sub.as_deref(),
                    target.as_deref(),
                    targets_a_player,
                    chain,
                ) {
                    return Some(());
                }
                chain.target = saved_target;
                chain.second_target = saved_second;
                chain.effects.truncate(saved_effects_len);
                *self.unclaimed.borrow_mut() = saved_unclaimed;
                self.body.statics.truncate(saved_statics_len);
                return self.deny("an unreadable `RevealHand` ability chain".to_string());
            }
            return match api.as_str() {
                "ChooseCard" if p.peek("WithDifferentPowers") == Some("True") => self
                    .wave17b_choose_distinct_powers_chain(
                        p,
                        sub.as_deref(),
                        target.as_deref(),
                        targets_a_player,
                        chain,
                    ),
                "ChooseCard"
                    if p.peek("Optional") == Some("True")
                        && p.peek("ChoiceZone") == Some("Hand") =>
                {
                    self.lane_effects2_put_by_kind(&p, sub.as_deref(), chain)
                }
                "ChooseCard" if p.has("AtRandom") || p.has("DifferentNames") => self
                    .wave27b_choose_card_chain(
                        p,
                        sub.as_deref(),
                        target.as_deref(),
                        targets_a_player,
                        chain,
                    ),
                "ChooseCard"
                    if p.peek("Mandatory") == Some("True")
                        && self.sub_is_api(sub.as_deref(), "Effect")
                        && self
                            .wave29d_choose_card_prevent_chain(p.clone(), sub.as_deref(), chain)
                            .is_some() =>
                {
                    Some(())
                }
                "ChooseCard"
                    if self.sub_is_api(sub.as_deref(), "Effect")
                        && self
                            .wave29_choose_card_prevent_next_from_source(
                                p.clone(),
                                sub.as_deref(),
                                chain,
                            )
                            .is_some() =>
                {
                    Some(())
                }
                "ChooseCard" if !p.has("Choices") => {
                    if let Some(()) = self.choose_card_target_alias_chain(
                        &p,
                        sub.as_deref(),
                        target.as_deref(),
                        targets_here,
                        chain,
                    ) {
                        return Some(());
                    }
                    self.choose_card_chain(
                        p,
                        sub.as_deref(),
                        target.as_deref(),
                        targets_a_player,
                        chain,
                    )
                }
                "ChooseCard" if p.peek("RememberChosen") == Some("True") => {
                    let saved_effects_len = chain.effects.len();
                    let saved_unclaimed = self.unclaimed.borrow().clone();
                    let saved_statics_len = self.body.statics.len();
                    if let Some(()) = self.choose_card_remember_chosen_chain(
                        &p,
                        sub.as_deref(),
                        target.as_deref(),
                        targets_a_player,
                        chain,
                    ) {
                        return Some(());
                    }
                    chain.effects.truncate(saved_effects_len);
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                    self.choose_card_chain(
                        p,
                        sub.as_deref(),
                        target.as_deref(),
                        targets_a_player,
                        chain,
                    )
                }
                "ChooseCard" => self.choose_card_chain(
                    p,
                    sub.as_deref(),
                    target.as_deref(),
                    targets_a_player,
                    chain,
                ),
                "PeekAndReveal" if self.sub_is_api(sub.as_deref(), "TwoPiles") => {
                    if let Some(()) =
                        self.newsets_look_and_separate(&p, sub.as_deref(), targets_here, chain)
                    {
                        return Some(());
                    }
                    self.peek_and_reveal_two_piles_chain(
                        p,
                        sub.as_deref(),
                        targets_here,
                        targets_a_player,
                        chain,
                    )
                }
                "PeekAndReveal" => {
                    let saved_effects_len = chain.effects.len();
                    let saved_unclaimed = self.unclaimed.borrow().clone();
                    let saved_statics_len = self.body.statics.len();
                    let saved_target = chain.target.clone();
                    if self
                        .values_each_reveals_chain(&p, sub.as_deref(), chain)
                        .or_else(|| self.values_reveal_to_draw_chain(&p, sub.as_deref(), chain))
                        .is_some()
                    {
                        return Some(());
                    }
                    chain.target.clone_from(&saved_target);
                    chain.effects.truncate(saved_effects_len);
                    self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
                    self.body.statics.truncate(saved_statics_len);
                    if let Some(()) = self.peek_capture_affected_chain(
                        &p,
                        sub.as_deref(),
                        target.as_deref(),
                        targets_a_player,
                        chain,
                    ) {
                        return Some(());
                    }
                    chain.target = saved_target;
                    chain.effects.truncate(saved_effects_len);
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                    self.peek_and_reveal_chain(
                        p,
                        sub.as_deref(),
                        target.as_deref(),
                        targets_a_player,
                        chain,
                    )
                }
                "Reveal" => self.reveal_from_hand_chain(
                    p,
                    sub.as_deref(),
                    target.as_deref(),
                    targets_a_player,
                    chain,
                ),
                _ => unreachable!(),
            };
        }
        // The remembered objects are the damage recipients, not this line's
        // original targets. Read their entire lifetime and consumer together;
        // accepting the flag alone would silently drop a rules clause.
        let tap_self_if_damaged_you = self.take_damage_to_you_tap_self(
            &api,
            &mut p,
            &mut sub,
            chain.effects.is_empty() && !second_target_here,
        )?;
        let prevent_damaged_regeneration = if tap_self_if_damaged_you {
            false
        } else {
            self.take_damage_recipient_regeneration(
                &api,
                &mut p,
                &mut sub,
                chain.effects.is_empty() && !second_target_here,
            )?
        };
        let target = local_kicked_target.or_else(|| {
            if had_second_target {
                None
            } else {
                Self::effect_target(chain)
            }
        });
        // "Put a charge counter on this artifact. If you do, it deals damage
        // to any target": the counter line comes first and names the source,
        // the target is declared by a later sub-ability and belongs to the
        // whole ability (CR 603.3d). `AddCounter` would read that target as
        // the counter's recipient, so the line reads as one that targets,
        // which makes the `PutCounter` arm name the source explicitly.
        self.counter_on_source = target.is_none()
            && api == "PutCounter"
            && matches!(p.peek("Defined"), None | Some("Self"))
            && self.later_line_targets(sub.as_deref());
        // Whether an absent `Defined$` on this line means a chosen player:
        // only where this line declared the player target itself.
        let targets_a_player =
            targets_here && target.as_deref() == Some("TargetSpec::Player(PlayerRel::Chosen)");
        // "Sacrifice it unless you pay {U}", "counter target spell unless
        // its controller pays {2}": the price is the line's and not its
        // effect's, so it is read here for every API and wraps whatever the
        // line turns out to say.
        let unless = match p.take("UnlessCost") {
            Some(cost) => Some(self.unless(&cost, &mut p, target.as_deref(), sub.is_some())?),
            None => None,
        };
        // Read, and so consumed, only for the lines whose choice is theirs.
        let reads_optional = api == "Counter"
            || (api == "RemoveCounter"
                && (p.peek("RememberRemoved") == Some("True")
                    || p.peek("RememberAmount") == Some("True")
                    || sub.is_none()));
        let optional = reads_optional.then(|| p.take("Optional")).flatten();
        let optional_counter = match optional.as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => {
                return self.deny(format!("`{api}` with `Optional$ {other}`"));
            }
        };
        // "If that creature would die this turn, exile it instead": a rider
        // on whatever the line does to its target, read for every API.
        let dying = if matches!(api.as_str(), "DealDamage" | "DamageAll")
            && p.peek("RememberDamaged") == Some("True")
            && !p.has("ReplaceDyingCondition")
            && matches!(p.peek("DamageSource"), None | Some("Self"))
            && matches!(
                p.peek("ReplaceDyingDefined"),
                Some("Remembered" | "Remembered.Creature")
            )
            && sub.is_some()
        {
            None
        } else {
            match p.take("ReplaceDyingDefined") {
                Some(defined) => Some(self.exile_if_dies(&defined, target.as_deref())?),
                None => None,
            }
        };
        let at_end = if api == "CopyPermanent"
            || api == "EndOfTurn"
            || Self::values_reads_end_step_itself(&api, &p, target.as_deref())
            || (api == "Token"
                && p.peek("TokenAttacking") == Some("True")
                && p.peek("AtEOT") == Some("Sacrifice"))
            || (api == "Token"
                && p.peek("RememberTokens") == Some("True")
                && p.peek("AtEOT") == Some("Exile")
                && !p.has("TokenAttacking")
                && matches!(p.peek("TokenOwner"), None | Some("You")))
            || (matches!(api.as_str(), "Animate" | "Pump")
                && p.peek("Defined") == Some("Remembered")
                && self.capture_scope.is_some())
            || self.wave29_zones_defers_at_eot(
                &api,
                &p,
                sub.as_deref(),
                chain.target_exact.is_none()
                    && chain.target_range.is_none()
                    && !chain.target_is_x
                    && !chain.target_up_to_x
                    && chain.target_constraint.is_none()
                    && chain.target_up_to.is_none_or(|n| n == 1),
                targets_here,
            ) {
            None
        } else {
            match p.take("AtEOT") {
                Some(what) => Some(self.at_next_end_step(&api, &what, target.as_deref())?),
                None => None,
            }
        };

        // A later target (for instance the defending creature to tap)
        // must not take the attacking creature's place in Filter::Reference.
        let refers_to_attacker = matches!(api.as_str(), "PutCounter" | "Pump")
            && matches!(
                p.peek("Defined"),
                Some("TriggeredAttackerLKICopy" | "TriggeredAttacker")
            )
            && self.later_line_targets(sub.as_deref());
        let mut wrap_in_second_target = false;
        let mut wave27c_multi_wrap: Option<super::wave27c::MultiTargetAction> = None;
        let effects = if !second_target_here
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && let Some(effects) =
                self.lane_effects_chain(&api, &mut p, &mut sub, target.as_deref(), targets_here)
        {
            effects
        } else if !second_target_here
            && chain.second_target.is_none()
            && api != "Branch"
            && let Some(split) = self
                .try_split_kicked_amount(
                    &api,
                    &mut p,
                    sub.is_some(),
                    target.as_deref(),
                    targets_here,
                    targets_a_player,
                )
                .ok()?
        {
            split
        } else if !second_target_here
            && api != "Branch"
            && !(api == "Dig"
                && p.has("RememberChanged")
                && self.sub_is_api(sub.as_deref(), "Effect"))
            && let Some(split) = self
                .try_split_bargained_or_prototyped_amount(
                    &api,
                    &mut p,
                    target.as_deref(),
                    targets_here,
                    targets_a_player,
                    chain,
                )
                .ok()?
        {
            split
        } else if !second_target_here && api == "Branch" {
            let single_target = chain.target_exact.is_none()
                && chain.target_range.is_none()
                && !chain.target_is_x
                && !chain.target_up_to_x
                && !chain.has_times_kicked_target()
                && chain.target_constraint.is_none()
                && chain.target_up_to.is_none_or(|n| n == 1);
            let Some(effects) =
                self.wave24a_branch_effect(&mut p, target.as_deref(), single_target, chain)
            else {
                if self.unclaimed.borrow().is_none() {
                    self.note("effect `Branch`".to_string());
                }
                return None;
            };
            effects
        } else if !second_target_here
            && api == "ChangeZone"
            && matches!(p.peek("Origin"), Some("Battlefield" | "Graveyard"))
            && p.peek("Destination") == Some("Exile")
            && self.sub_is_owner_exile_play_effect(sub.as_deref())
        {
            self.wave27d_owner_exile_with_permission(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_here,
            )?
        } else if !second_target_here
            && api == "ChangeZone"
            && matches!(p.peek("Origin"), Some("Battlefield" | "Graveyard"))
            && p.peek("Destination") == Some("Exile")
            && p.peek("RememberChanged") == Some("True")
            && self.sub_is_api(sub.as_deref(), "Effect")
        {
            self.exile_with_permission_effect(&mut p, &mut sub, target.as_deref(), targets_here)?
        } else if !second_target_here
            && api == "ChangeZone"
            && matches!(p.peek("Origin"), Some("Battlefield" | "Graveyard"))
            && p.peek("Destination") == Some("Exile")
            && p.peek("Imprint") == Some("True")
            && self.sub_is_api(sub.as_deref(), "Effect")
            && let Some(effects) = self.wave29a_imprint_exile_with_permission(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_here,
            )
        {
            effects
        } else if !second_target_here
            && api == "ChangeZone"
            && matches!(p.peek("Origin"), Some("Battlefield" | "Graveyard"))
            && p.peek("Destination") == Some("Exile")
            && !p.has("RememberChanged")
            && !p.has("Imprint")
            && self.sub_is_api(sub.as_deref(), "Effect")
            && let Some(effects) = self.wave28_effects_change_zone_exile_play(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_here,
            )
        {
            effects
        } else if !second_target_here
            && !targets_here
            && api == "ChangeZone"
            && self.is_etb_self_trigger
            && let Some(effects) = self.wave29a_champion_etb_chain(&mut p, &mut sub)
        {
            effects
        } else if !second_target_here
            && !targets_here
            && api == "ChangeZone"
            && !self.is_etb_self_trigger
            && self.trigger_is_self
            && p.peek("Defined") == Some("Remembered")
            && let Some(effects) = self.wave29a_champion_ltb_chain(&mut p, &mut sub)
        {
            effects
        } else if !second_target_here
            && !targets_here
            && api == "ChangeZone"
            && p.peek("Origin") == Some("Hand")
            && p.peek("Destination") == Some("Library")
            && p.peek("Shuffle") == Some("True")
            && p.peek("RememberChanged") == Some("True")
            && self.sub_is_api(sub.as_deref(), "DelayedTrigger")
            && let Some(effects) = self.wave29a_hand_shuffle_slowtrip_chain(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_here,
            )
        {
            effects
        } else if !second_target_here
            && api == "ChangeZone"
            && p.peek("Origin") == Some("Hand")
            && p.peek("Destination") == Some("Exile")
            && p.peek("RememberChanged") == Some("True")
            && self.sub_is_api(sub.as_deref(), "Effect")
        {
            {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_u = self.unclaimed.borrow().clone();
                let saved_s = self.body.statics.len();
                self.exile_chosen_from_hand_and_cast_effect(&mut p, &mut sub, targets_here)
                    .or_else(|| {
                        p = saved_p;
                        sub = saved_sub;
                        *self.unclaimed.borrow_mut() = saved_u;
                        self.body.statics.truncate(saved_s);
                        self.wave29_zones_hand_exile_remember_chains(
                            &api,
                            &mut p,
                            &mut sub,
                            target.as_deref(),
                            targets_here,
                        )
                    })?
            }
        } else if !second_target_here
            && api == "ChangeZone"
            && p.peek("Origin") == Some("Battlefield")
            && p.peek("Destination") == Some("Exile")
            && (p.has("RememberChanged") || p.has("RememberTargets"))
            && (self.sub_is_api(sub.as_deref(), "ChangeZone")
                || self.sub_is_api(sub.as_deref(), "DelayedTrigger"))
            && (targets_here
                || (self.sub_is_api(sub.as_deref(), "ChangeZone")
                    && (matches!(p.peek("Defined"), Some("Targeted" | "ParentTarget"))
                        || (target.is_none()
                            && p.peek("Defined")
                                .is_some_and(|d| self.is_event_object_defined(d))))))
        {
            let single_target = chain.target_exact.is_none()
                && chain.target_range.is_none()
                && !chain.target_is_x
                && !chain.target_up_to_x
                && !chain.has_times_kicked_target()
                && chain.target_constraint.is_none()
                && chain.target_up_to.is_none_or(|n| n == 1);
            if let Some(effs) = self.wave29b_blink_with_followup(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_here,
                single_target,
                chain,
            ) {
                effs
            } else {
                self.exile_until_end_effect(
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    targets_here,
                    single_target,
                )?
            }
        } else if api == "PutCounter" && p.peek("Support").is_some() {
            if chain.target.is_some()
                || targets_here
                || had_second_target
                || p.peek("Defined").is_some()
            {
                return self.deny("`Support$` beside an existing target or `Defined$`".to_string());
            }
            let support_raw = p.take("Support").unwrap_or_default();
            let support = support_raw.trim();
            if support == "X" {
                let x_paid_ok = self.has_x
                    || (self.is_etb_self_trigger && self.has_x_mana_cost && !self.in_delayed);
                if !(x_paid_ok && self.svars.get("X").map(String::as_str) == Some("Count$xPaid")) {
                    return self.deny("unreadable value in `PutCounter`".to_string());
                }
                chain.target_up_to_x = true;
            } else {
                let Some(n) = support.parse::<u8>().ok().filter(|&n| n > 0) else {
                    return self.deny("unreadable value in `PutCounter`".to_string());
                };
                chain.target_up_to = Some(n);
            }
            let spec = if self.on_a_spell {
                "TargetSpec::Object(&Filter::CREATURE)".to_string()
            } else {
                let name = self.body.filter_static(
                    "TARGET",
                    "Filter::And(&[Filter::CREATURE, Filter::Another])",
                );
                format!("TargetSpec::Object(&{name})")
            };
            chain.target = Some(spec);
            vec![
                "Effect::AddCounter { kind: CounterKind::P1P1, amount: Amount::Fixed(1) }"
                    .to_string(),
            ]
        } else if api == "Earthbend" {
            // "Earthbend 1, then earthbend 1": two lands are targeted, or one
            // twice (CR 601.2c).
            let again = chain.target.as_deref() == Some("TargetSpec::Object(&Filter::YOUR_LAND)")
                && chain
                    .effects
                    .last()
                    .is_some_and(|last| last.starts_with("Effect::Earthbend("))
                && !had_third_target;
            if chain.target.is_some() && !again
                || targets_here
                || had_second_target
                || p.has("Defined")
                || unless.is_some()
                || p.has("Condition")
                || p.has("ConditionPresent")
                || p.has("ConditionCheckSVar")
                || p.has("ConditionDefined")
            {
                return self.deny(
                    "`Earthbend` beside an existing target, `Defined$`, or condition".to_string(),
                );
            }
            let raw = p.take("Num")?;
            let bend = match raw.trim().parse::<u16>() {
                Ok(0) => return self.deny("unreadable value in `Earthbend`".to_string()),
                Ok(n) => format!("Effect::Earthbend({n})"),
                // "Where X is …", counted as the ability resolves.
                Err(_) => format!(
                    "Effect::EarthbendAmount({})",
                    self.amount_or_count_ext(&raw)?
                ),
            };
            let land = "TargetSpec::Object(&Filter::YOUR_LAND)".to_string();
            if again {
                chain.second_target = Some(land);
                vec![format!("Effect::WithSecondTarget(&[{bend}])")]
            } else {
                chain.target = Some(land);
                vec![bend]
            }
        } else if !second_target_here
            && api == "ChangeZone"
            && targets_here
            && p.peek("Origin") == Some("Battlefield")
            && p.peek("Destination") == Some("Exile")
            && (p.peek("RememberLKI") == Some("True") || p.peek("RememberChanged") == Some("True"))
            && self.sub_is_api(sub.as_deref(), "RepeatEach")
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && !self.has_linked_exile_reader()
        {
            self.exile_targets_create_tokens_effect(&mut p, &mut sub, target.as_deref())?
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && p.peek("Origin") == Some("Hand")
            && p.peek("Destination") == Some("Library")
            && p.peek("LibraryPosition") == Some("-1")
            && p.peek("RememberChanged") == Some("True")
            && sub.is_some()
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
        {
            self.hand_to_bottom_remembered_chain(&mut p, &mut sub, chain)?
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && p.peek("Origin") == Some("Library")
            && p.peek("Destination") == Some("Library")
            && p.peek("RememberChanged") == Some("True")
            && sub.is_some()
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && let Some(effects) = self.wave28a_conditional_search_dest_chain(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_here,
            )
        {
            effects
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && !self.on_a_spell
            && matches!(p.peek("Defined"), None | Some("Self"))
            && p.peek("Origin") == Some("Battlefield")
            && p.peek("Destination") == Some("Exile")
            && p.peek("RememberChanged") == Some("True")
            && self.sub_is_api(sub.as_deref(), "ChangeZone")
        {
            self.exile_self_return_as_face_effect(&mut p, &mut sub)?
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && p.peek("Origin") == Some("Library")
            && p.peek("Destination") == Some("Battlefield")
            && p.peek("RememberChanged") == Some("True")
            && self.sub_is_api(sub.as_deref(), "Untap")
        {
            self.search_library_then_untap_found(&mut p, &mut sub, target.as_deref())?
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && p.peek("Origin") == Some("Library")
            && p.peek("Destination") == Some("Library")
            && p.peek("RememberChanged") == Some("True")
            && p.peek("Reveal") == Some("True")
            && p.peek("Shuffle") == Some("False")
            && self.sub_is_api(sub.as_deref(), "ChangeZone")
        {
            {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_u = self.unclaimed.borrow().clone();
                let saved_s = self.body.statics.len();
                self.split_search_library_chain(&mut p, &mut sub, targets_here)
                    .or_else(|| {
                        p = saved_p;
                        sub = saved_sub;
                        *self.unclaimed.borrow_mut() = saved_u;
                        self.body.statics.truncate(saved_s);
                        self.wave29_zones_search_opponent_splits(
                            &api,
                            &mut p,
                            &mut sub,
                            targets_here,
                        )
                    })?
            }
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && p.peek("Origin") == Some("Library")
            && (p.peek("Shuffle") == Some("False") || p.peek("NoShuffle") == Some("True"))
            && !p.has("RememberChanged")
            && !p.has("RememberSearcher")
            && !p.has("Imprint")
            && matches!(p.peek("DefinedPlayer"), None | Some("You"))
            && sub.is_some()
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && !p.has("Condition")
            && !p.has("ConditionPresent")
            && !p.has("ConditionCheckSVar")
            && !p.has("ConditionDefined")
            && let Some(effs) = self.try_search_library_each_chain(&mut p, &mut sub)
        {
            effs
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && p.peek("Origin") == Some("Library")
            && (p.peek("Shuffle") == Some("False") || p.peek("NoShuffle") == Some("True"))
            && !p.has("RememberChanged")
            && !p.has("RememberSearcher")
            && !p.has("Imprint")
            && matches!(p.peek("DefinedPlayer"), None | Some("You"))
            && sub.is_some()
        {
            self.search_library_before_shuffle(
                &mut p,
                sub.as_deref(),
                target.as_deref(),
                targets_here,
            )?
        } else if !second_target_here
            && api == "ChangeZone"
            && targets_here
            && p.peek("Origin") == Some("Battlefield")
            && p.peek("Destination") == Some("Hand")
            && p.peek("RememberTargets") == Some("True")
            && sub.is_some()
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && let Some(effects) = self.remember_bounce_with_attached_auras_chain(
                &mut p,
                &mut sub,
                target.as_deref(),
                chain,
            )
        {
            effects
        } else if !second_target_here
            && api == "ChangeZone"
            && p.peek("Destination") == Some("Exile")
            && p.peek("RememberChanged") == Some("True")
            && self.sub_is_api(sub.as_deref(), "AlterAttribute")
        {
            {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_u = self.unclaimed.borrow().clone();
                let saved_s = self.body.statics.len();
                self.plot_remembered_effect(&mut p, &mut sub, target.as_deref(), targets_here)
                    .or_else(|| {
                        p = saved_p;
                        sub = saved_sub;
                        *self.unclaimed.borrow_mut() = saved_u;
                        self.body.statics.truncate(saved_s);
                        self.wave29_zones_plot_from_hand_chain(&api, &mut p, &mut sub, targets_here)
                    })?
            }
        } else if !second_target_here
            && api == "ChangeZone"
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Battlefield")
            && ((p.peek("RememberChanged") == Some("True")
                && (self.sub_is_api(sub.as_deref(), "PutCounter")
                    || self.sub_is_api(sub.as_deref(), "Animate")
                    || sub
                        .as_deref()
                        .and_then(|s| self.svars.get(s.trim()))
                        .and_then(|b| Params::parse(b))
                        .is_some_and(|(s_api, sp)| {
                            s_api == "Pump" && sp.peek("Duration") == Some("Permanent")
                        })))
                || (!p.has("RememberChanged")
                    && sub
                        .as_deref()
                        .and_then(|s| self.svars.get(s.trim()))
                        .and_then(|b| Params::parse(b))
                        .is_some_and(|(s_api, sp)| {
                            (s_api == "Pump" || s_api == "Animate" && sp.has("Replacements"))
                                && sp.peek("Defined") == Some("Targeted")
                                && sp.peek("Duration") == Some("Permanent")
                        })))
            // This specialized move-and-modify reader has no delayed zone move.
            // Let the general CaptureAffected reader handle AtEOT chains instead.
            && !p.has("AtEOT")
            && sub
                .as_deref()
                .and_then(|s| self.svars.get(s.trim()))
                .and_then(|b| Params::parse(b))
                .is_some_and(|(_, sp)| !sp.has("AtEOT"))
        {
            self.reanimate_remembered_modified(&mut p, &mut sub, target.as_deref(), targets_here)?
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && matches!(p.peek("Defined"), None | Some("Self"))
            && p.peek("Origin") == Some("Stack")
            && p.peek("Destination") == Some("Exile")
            && p.peek("RememberChanged") == Some("True")
            && self.sub_is_api(sub.as_deref(), "PutCounter")
        {
            self.exile_source_with_counters_effect(&mut p, &mut sub)?
        } else if !second_target_here
            && api == "Token"
            && p.peek("RememberTokens") == Some("True")
            && (self.sub_is_api(sub.as_deref(), "Attach")
                || self.sub_is_api(sub.as_deref(), "PutCounter"))
        {
            {
                let earlier = chain
                    .effects
                    .iter()
                    .any(|e| super::lane_values::makes_tokens(e));
                self.values_remembered_tokens(
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    targets_a_player,
                    earlier,
                )?
            }
        } else if !second_target_here
            && api == "Token"
            && p.peek("RememberTokens") == Some("True")
            && self.sub_is_api(sub.as_deref(), "Effect")
            && let Some(effects) = self.wave30_top_try_token_ltb_exile(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_a_player,
            )
        {
            effects
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && p.peek("Defined") == Some("TopOfLibrary")
            && p.peek("Origin") == Some("Library")
            && p.peek("Destination") == Some("Exile")
            && p.peek("ExileFaceDown") == Some("True")
            && p.has("RememberChanged")
            && self.sub_is_api(sub.as_deref(), "DelayedTrigger")
            && let Some(effects) = self.wave29a_necropotence_exile_top_chain(&mut p, &mut sub)
        {
            effects
        } else if !second_target_here
            && api == "ChangeZone"
            && !targets_here
            && p.peek("Defined") == Some("TopOfLibrary")
            && p.peek("Origin") == Some("Library")
            && p.peek("Destination") == Some("Exile")
            && p.has("RememberChanged")
            && self.sub_is_api(sub.as_deref(), "Effect")
        {
            self.exile_top_to_play_effect(&mut p, &mut sub)?
        } else if !second_target_here
            && !targets_here
            && api == "Animate"
            && self.sub_is_api(sub.as_deref(), "Attach")
            && (p.has("RevertCost")
                || p.has("RemoveThisAbility")
                || p.peek("Keywords")
                    .is_some_and(|k| k.starts_with("Enchant:")))
            && let Some(effects) = self.try_become_aura_chain(&mut p, &mut sub, chain)
        {
            effects
        } else if !second_target_here
            && api == "Attach"
            && p.peek("RememberAttached") == Some("True")
            && p.has("Choices")
            && let Some(effects) = self.try_attach_chosen_then_chain(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_here,
                chain,
            )
        {
            effects
        } else if !second_target_here
            && api == "Dig"
            && (p.peek("ChangeNum") == Some("All")
                || (p.peek("DigNum") == Some("1")
                    && matches!(p.peek("ChangeNum"), None | Some("1"))))
            && p.peek("DestinationZone") == Some("Exile")
            && p.has("RememberChanged")
            && self.sub_is_api(sub.as_deref(), "Effect")
        {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) = self.dig_exile_top_to_play_effect(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_here,
                targets_a_player,
            ) && !sub
                .as_deref()
                .and_then(|s| self.svars.get(s.trim()))
                .is_some_and(|b| b.contains("Remembered"))
            {
                effects
            } else {
                p = saved_p;
                sub = saved_sub;
                *self.unclaimed.borrow_mut() = saved_unclaimed;
                self.body.statics.truncate(saved_statics_len);
                self.wave27c_try_capture_affected_chain(
                    spec,
                    &api,
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target: chain.target_exact.is_none()
                            && chain.target_range.is_none()
                            && !chain.target_is_x
                            && !chain.target_up_to_x
                            && !chain.has_times_kicked_target()
                            && chain.target_constraint.is_none()
                            && chain.target_up_to.is_none_or(|n| n <= 1),
                        prior_target_used: !targets_here && !chain.effects.is_empty(),
                    },
                    chain,
                )?
            }
        } else if !second_target_here
            && api == "Dig"
            && p.peek("DestinationZone") == Some("Exile")
            && p.peek("ExileFaceDown") == Some("True")
            && p.peek("WithMayLook") == Some("True")
            && p.peek("RememberChanged") == Some("True")
            && matches!(p.peek("ChangeNum"), None | Some("1"))
        {
            self.dig_look_at_top_exile_face_down_effect(&mut p, &mut sub, targets_here)?
        } else if !second_target_here
            && api == "Dig"
            && p.peek("RememberChanged") == Some("True")
            && sub.is_some()
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && !(self.trigger_mode.is_some() && chain.effects.is_empty() && {
                let saved_s = self.body.statics.len();
                let saved_u = self.unclaimed.borrow().clone();
                let mut probe_c = Chain::default();
                let handled = self.wave24e_dig_trigger_chain(spec, &mut probe_c).is_some();
                self.body.statics.truncate(saved_s);
                *self.unclaimed.borrow_mut() = saved_u;
                handled
            })
            && let Some(effects) = self
                .wave29c_dig_remember_changed_chain(
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    targets_here,
                    targets_a_player,
                    chain,
                )
                .or_else(|| {
                    self.wave30c_dig_remember_changed_chain(
                        &mut p,
                        &mut sub,
                        target.as_deref(),
                        targets_here,
                        targets_a_player,
                    )
                })
        {
            effects
        } else if api == "TargetOnly"
            || (api == "ChooseCard"
                && targets_here
                && !second_target_here
                && !had_second_target
                && !p.has("Choices")
                && self.sub_is_api(sub.as_deref(), "DelayedTrigger"))
        {
            if third_target_here {
                p.take("IsCurse");
                if !p.exhausted() {
                    return None;
                }
                Vec::new()
            } else if second_target_here && !had_second_target {
                if unless.is_some() || dying.is_some() || at_end.is_some() || optional_counter {
                    return self.deny("`TargetOnly` modifier with `SubAbility$`".to_string());
                }
                p.take("IsCurse");
                if self.wave27c_is_chained_target_only_slot2(sub.as_deref())
                    || self.wave28_effects_is_chained_target_only_slot2(sub.as_deref())
                {
                    if !p.exhausted() {
                        if let Some(key) = p.first_key() {
                            self.note(format!("unclaimed parameter `TargetOnly.{key}`"));
                        }
                        return None;
                    }
                    Vec::new()
                } else if let Some(effs) =
                    self.wave30b_target_only_slot2_followup(&mut p, &mut sub, chain)
                {
                    effs
                } else {
                    if !p.exhausted() {
                        if let Some(key) = p.first_key() {
                            self.note(format!("unclaimed parameter `TargetOnly.{key}`"));
                        }
                        return None;
                    }
                    self.two_target_only_followup(&mut sub, chain)?
                }
            } else if !targets_here || second_target_here || had_second_target {
                return self.deny("`TargetOnly` without a single first target".to_string());
            } else {
                p.take("IsCurse");
                if chain.target.as_deref().is_some_and(|t| {
                    t.starts_with("TargetSpec::Spell(")
                        || t.starts_with("TargetSpec::AbilityOnStack(")
                        || t.starts_with("TargetSpec::SpellOrAbility(")
                }) {
                    p.take("TargetType");
                }
                let modifiers_clear =
                    unless.is_none() && dying.is_none() && at_end.is_none() && !optional_counter;
                if sub.is_some() && !modifiers_clear {
                    return self.deny("`TargetOnly` modifier with `SubAbility$`".to_string());
                }
                if let Some(effs) = self.try_target_only_group_followup(&mut p, &mut sub, chain) {
                    if !p.exhausted() {
                        if let Some(key) = p.first_key() {
                            self.note(format!("unclaimed parameter `TargetOnly.{key}`"));
                        }
                        return None;
                    }
                    effs
                } else if sub.is_some()
                    && p.peek("RememberObjects") == Some("Targeted")
                    && unless.is_none()
                    && dying.is_none()
                    && at_end.is_none()
                    && !optional_counter
                    && let Some(effs) = self
                        .target_only_bounce_with_attached_auras_chain(
                            &mut p,
                            &mut sub,
                            target.as_deref(),
                            chain,
                        )
                        .or_else(|| {
                            self.target_only_destroy_pump_blocked_by_chain(
                                &mut p,
                                &mut sub,
                                target.as_deref(),
                                chain,
                            )
                        })
                {
                    effs
                } else if sub.is_some() {
                    if p.peek("RememberTargets") == Some("True")
                        && self.wave30b_slot1_remember_targets_ok(sub.as_deref())
                    {
                        p.take("RememberTargets");
                    }
                    if !p.exhausted() {
                        if let Some(key) = p.first_key() {
                            self.note(format!("unclaimed parameter `TargetOnly.{key}`"));
                        }
                        return None;
                    }
                    Vec::new()
                } else {
                    vec![
                        "Effect::PumpTarget { power: Amount::Fixed(0), toughness: Amount::Fixed(0), keywords: KeywordSet::EMPTY, duration: Duration::UntilEndOfTurn }"
                            .to_string(),
                    ]
                }
            }
        } else if !second_target_here
            && api == "Sacrifice"
            && p.peek("RememberSacrificed") == Some("True")
            && self.sub_is_api(sub.as_deref(), "ImmediateTrigger")
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && let Some(effects) = self.wave29c_sacrifice_immediate_trigger_chain(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_a_player,
                chain,
            )
        {
            effects
        } else if !second_target_here
            && api == "Sacrifice"
            && p.peek("RememberSacrificed") == Some("True")
            && sub.is_some()
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && let Some(effects) = self
                .wave29c_each_opp_may_sac_or(&mut p, &mut sub)
                .or_else(|| self.wave29c_each_player_sac_or_cant(&mut p, &mut sub))
                .or_else(|| {
                    self.wave30c_sac_remember_sacrificed_chain(&mut p, &mut sub, targets_here)
                })
                .or_else(|| self.sac_remember_sacrificed_followup(&mut p, &mut sub, targets_here))
        {
            effects
        } else if !second_target_here
            && (api == "Sacrifice"
                || (api == "SacrificeAll"
                    && !targets_here
                    && !self.on_a_spell
                    && (p.peek("Defined") == Some("Self")
                        || (self.in_delayed
                            && matches!(
                                p.peek("Defined"),
                                Some("DelayTriggerRemembered" | "DelayTriggerRememberedLKI")
                            )))))
            && p.peek("RememberSacrificed") == Some("True")
            && sub.is_some()
            && !self.sub_is_api(sub.as_deref(), "ImmediateTrigger")
        {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) = self.sacrifice_remembered_effect(
                &api,
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_a_player,
                chain,
            ) {
                effects
            } else {
                p = saved_p;
                sub = saved_sub;
                *self.unclaimed.borrow_mut() = saved_unclaimed;
                self.body.statics.truncate(saved_statics_len);
                let Some(effects) = self.wave27c_try_capture_affected_chain(
                    spec,
                    &api,
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target: chain.target_exact.is_none()
                            && chain.target_range.is_none()
                            && !chain.target_is_x
                            && !chain.target_up_to_x
                            && !chain.has_times_kicked_target()
                            && chain.target_constraint.is_none()
                            && chain.target_up_to.is_none_or(|n| n <= 1),
                        prior_target_used: !targets_here && !chain.effects.is_empty(),
                    },
                    chain,
                ) else {
                    if self.unclaimed.borrow().is_none() {
                        self.note("a sacrifice naming `RememberSacrificed`".to_string());
                    }
                    return None;
                };
                effects
            }
        } else if !second_target_here
            && !targets_here
            && self.in_delayed
            && api == "ChangeZone"
            && matches!(
                p.peek("Defined"),
                Some("DelayTriggerRememberedLKI" | "DelayTriggerRemembered")
            )
            && matches!(p.peek("Origin"), Some("Exile" | "Exile,Command"))
            && p.peek("Destination") == Some("Battlefield")
        {
            self.wave29_effects_delayed_exile_return(&mut p, &mut sub)?
        } else if !second_target_here
            && api == "Phases"
            && (targets_here
                || (p.peek("Defined") == Some("Targeted")
                    && target
                        .as_deref()
                        .is_some_and(|t| t.starts_with("TargetSpec::Object("))))
            && !self.on_a_spell
            && p.peek("WontPhaseInNormal") == Some("True")
            && self.sub_is_api(sub.as_deref(), "Effect")
        {
            self.phase_out_until_source_leaves_effect(&mut p, &mut sub)?
        } else if !second_target_here && api == "FlipCoin" {
            self.flip_coin_effect(&mut p, &mut sub, chain)?
        } else if !second_target_here && api == "RollDice" {
            self.roll_dice_effect(&mut p, &mut sub, chain)?
        } else if !second_target_here && api == "Clash" {
            self.clash_effect(&mut p, targets_here, chain)?
        } else if !second_target_here && !targets_here && api == "EndOfTurn" {
            self.wave28d_end_of_turn_targeted_delayed(&mut p, target.as_deref(), chain)?
        } else if api == "DigUntil"
            && !second_target_here
            && p.peek("RememberRevealed") == Some("True")
            && !p.has("RememberFound")
            && !p.has("ImprintFound")
            && sub.is_some()
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
        {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_target = chain.target.clone();
            let saved_up_to = chain.target_up_to;
            let saved_exact = chain.target_exact;
            let saved_is_x = chain.target_is_x;
            let saved_up_to_x = chain.target_up_to_x;
            let saved_distinct_cmc = chain.target_distinct_mana_values;
            let saved_constraint = chain.target_constraint;
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) = self.goblin_charbelcher_effect(&mut p, &mut sub, chain) {
                effects
            } else {
                p = saved_p;
                sub = saved_sub;
                chain.target = saved_target;
                chain.target_up_to = saved_up_to;
                chain.target_exact = saved_exact;
                chain.target_is_x = saved_is_x;
                chain.target_up_to_x = saved_up_to_x;
                chain.target_distinct_mana_values = saved_distinct_cmc;
                chain.target_constraint = saved_constraint;
                *self.unclaimed.borrow_mut() = saved_unclaimed;
                self.body.statics.truncate(saved_statics_len);
                let Some(effects) = self.reveal_until_remembered_count_chain(
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    targets_a_player,
                    chain,
                ) else {
                    self.note("unreadable value in `DigUntil`".to_string());
                    return None;
                };
                effects
            }
        } else if api == "DigUntil"
            && !second_target_here
            && (p.peek("RememberFound") == Some("True") || p.peek("ImprintFound") == Some("True"))
            && sub.is_some()
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
        {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_target = chain.target.clone();
            let saved_up_to = chain.target_up_to;
            let saved_exact = chain.target_exact;
            let saved_is_x = chain.target_is_x;
            let saved_constraint = chain.target_constraint;
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) = self.reveal_until_then_chain(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_a_player,
                chain,
            ) {
                effects
            } else {
                p = saved_p;
                sub = saved_sub;
                chain.target = saved_target;
                chain.target_up_to = saved_up_to;
                chain.target_exact = saved_exact;
                chain.target_is_x = saved_is_x;
                chain.target_constraint = saved_constraint;
                *self.unclaimed.borrow_mut() = saved_unclaimed;
                self.body.statics.truncate(saved_statics_len);
                if self.sub_is_api(sub.as_deref(), "ImmediateTrigger") {
                    self.claim_followed_remember_flag(&api, &mut p, sub.as_deref());
                    let single_target = chain.target_exact.is_none()
                        && chain.target_range.is_none()
                        && !chain.target_is_x
                        && !chain.target_up_to_x
                        && !chain.has_times_kicked_target()
                        && chain.target_constraint.is_none()
                        && chain.target_up_to.is_none_or(|n| n == 1);
                    let prior_target_used = !targets_here && !chain.effects.is_empty();
                    let Some(effects) = self.effect_of_inner(
                        &api,
                        &mut p,
                        target.as_deref(),
                        LineFlags {
                            targets_here,
                            targets_a_player,
                            single_target,
                            prior_target_used,
                        },
                    ) else {
                        self.note("unreadable value in `DigUntil`".to_string());
                        return None;
                    };
                    effects
                } else {
                    self.note("unreadable value in `DigUntil`".to_string());
                    return None;
                }
            }
        } else if api == "DelayedTrigger"
            && !targets_here
            && self.capture_scope.is_some()
            && let Some(effects) = self.wave29a_capture_delayed_trigger(&mut p)
        {
            effects
        } else if !second_target_here
            && api == "Mill"
            && !(self.trigger_mode.is_some() && chain.effects.is_empty())
            && p.peek("RememberMilled") == Some("True")
            && self.sub_is_api(sub.as_deref(), "ImmediateTrigger")
            && unless.is_none()
            && dying.is_none()
            && at_end.is_none()
            && !optional_counter
            && let Some(effects) = self.wave29c_mill_immediate_trigger_chain(
                &mut p,
                &mut sub,
                target.as_deref(),
                targets_a_player,
            )
        {
            effects
        } else if api == "DelayedTrigger"
            && !targets_here
            && p.peek("RememberObjects") == Some("ParentTarget")
            && let Some(second) = Self::lane_effects_second_object(chain)
        {
            // "When the creature an opponent controls dies this turn": the
            // second of two targets, which the line before is about.
            let watched = self.delayed_trigger(&mut p, Some(&second), true, &Chain::default())?;
            vec![format!("Effect::WithSecondTarget(&[{watched}])")]
        } else if api == "DelayedTrigger" {
            vec![self.delayed_trigger(&mut p, target.as_deref(), targets_here, chain)?]
        } else if api == "DamageAll"
            && let Some(effects) = self.lane_effects2_army_damage(&mut p)
        {
            effects
        } else if api == "ImmediateTrigger"
            && let Some(effects) = self.lane_effects2_when_you_do(&mut p, target.as_deref(), chain)
        {
            effects
        } else if api == "ImmediateTrigger" {
            vec![self.immediate_trigger(&mut p, target.as_deref(), chain, starts_whenever)?]
        } else if api == "Effect"
            && !second_target_here
            && (p.peek("Triggers").is_some()
                || (p.peek("Duration") == Some("Permanent")
                    && p.peek("Name")
                        .is_some_and(|n| n.trim_start().starts_with("Emblem"))))
        {
            let snapshot = p.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) = self.effect_triggers_api(&mut p, target.as_deref(), chain) {
                effects
            } else {
                p.clone_from(&snapshot);
                self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
                self.body.statics.truncate(saved_statics_len);
                let single_target = chain.target_exact.is_none()
                    && chain.target_range.is_none()
                    && !chain.target_is_x
                    && !chain.target_up_to_x
                    && !chain.has_times_kicked_target()
                    && chain.target_constraint.is_none()
                    && chain.target_up_to.is_none_or(|n| n == 1);
                let prior_target_used = !targets_here && !chain.effects.is_empty();
                let Some(effects) = self.effect_of_inner(
                    &api,
                    &mut p,
                    target.as_deref(),
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target,
                        prior_target_used,
                    },
                ) else {
                    self.note("unreadable value in `Effect`".to_string());
                    return None;
                };
                effects
            }
        } else {
            let single_target = chain.target_exact.is_none()
                && chain.target_range.is_none()
                && !chain.target_is_x
                && !chain.target_up_to_x
                && !chain.has_times_kicked_target()
                && chain.target_constraint.is_none()
                && chain.target_up_to.is_none_or(|n| n == 1);
            let prior_target_used =
                !targets_here && (!chain.effects.is_empty() || self.capture_scope.is_some());
            let try_midnight_ritual = !second_target_here
                && api == "ChangeZone"
                && targets_here
                && chain.target_is_x
                && p.peek("Origin") == Some("Graveyard")
                && p.peek("Destination") == Some("Exile")
                && !p.has("RememberChanged")
                && self.sub_is_api(sub.as_deref(), "Token")
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter;
            let try_cz_if_moved = !second_target_here
                && api == "ChangeZone"
                && ((p.peek("Origin") == Some("Battlefield")
                    && matches!(p.peek("Destination"), Some("Hand" | "Exile")))
                    || (p.peek("Origin") == Some("Graveyard")
                        && p.peek("Destination") == Some("Exile")))
                && p.peek("RememberChanged") == Some("True")
                && !self.sub_is_api(sub.as_deref(), "Effect")
                && !self.sub_is_api(sub.as_deref(), "ChangeZone")
                && !self.sub_is_api(sub.as_deref(), "DelayedTrigger")
                && !self.sub_is_api(sub.as_deref(), "ImmediateTrigger")
                && sub
                    .as_deref()
                    .and_then(|s| self.svars.get(s))
                    .is_some_and(|b| {
                        Params::parse(b).is_some_and(|(_, sp)| {
                            (sp.peek("ConditionDefined") == Some("Remembered")
                                && sp.peek("ConditionPresent").is_some())
                                || (p.peek("Origin") == Some("Graveyard")
                                    && sp
                                        .peek("ConditionCheckSVar")
                                        .and_then(|v| self.svars.get(v.trim()))
                                        .is_some_and(|expr| expr.trim() == "Remembered$Amount"))
                        })
                    });
            let try_mill_take_one = api == "Mill"
                && !targets_here
                && matches!(p.peek("Defined"), None | Some("You"))
                && p.peek("RememberMilled") == Some("True")
                && self.sub_is_api(sub.as_deref(), "ChangeZone");
            let mut special_effects: Option<Vec<String>> = None;
            if try_midnight_ritual {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                if let Some(effects) =
                    self.midnight_ritual_exile_tokens_effect(&mut p, &mut sub, target.as_deref())
                {
                    special_effects = Some(effects);
                } else {
                    p = saved_p;
                    sub = saved_sub;
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                }
            }
            if special_effects.is_none() && try_cz_if_moved {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                if let Some(effects) = self.change_zone_then_if_moved(
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    targets_here,
                    single_target,
                ) {
                    special_effects = Some(effects);
                } else {
                    p = saved_p;
                    sub = saved_sub;
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                }
            }
            if special_effects.is_none() && try_mill_take_one {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                if let Some(effects) = self.mill_may_take_one_effect(&mut p, &mut sub) {
                    special_effects = Some(effects);
                } else {
                    p = saved_p;
                    sub = saved_sub;
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                }
            }
            if special_effects.is_none()
                && api == "Counter"
                && !second_target_here
                && sub.is_some()
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) =
                    self.counter_to_exile_play_chain(&mut p, &mut sub, target.as_deref())
            {
                special_effects = Some(effects);
            }
            if special_effects.is_none()
                && !second_target_here
                && api == "Counter"
                && p.peek("ConditionSVarCompare") == Some("EQ0")
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) =
                    self.values_counter_by_kind(&mut p, &mut sub, target.as_deref())
            {
                special_effects = Some(effects);
            }
            if special_effects.is_none()
                && !second_target_here
                && api == "Counter"
                && p.peek("Destination") == Some("Exile")
                && p.peek("RememberCountered") == Some("True")
                && sub.is_some()
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) =
                    self.wave28_effects_counter_exile_play(&mut p, &mut sub, target.as_deref())
            {
                special_effects = Some(effects);
            }
            if special_effects.is_none()
                && !second_target_here
                && api == "Counter"
                && p.peek("Destination").is_none()
                && p.peek("RememberCountered") == Some("True")
                && sub.is_some()
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) = self.wave28_effects_counter_source_loses_abilities(
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                )
            {
                special_effects = Some(effects);
            }
            if special_effects.is_none()
                && api == "Counter"
                && sub.is_none()
                && (p.peek("RememberCountered") == Some("True")
                    || p.peek("RememberCounteredSA") == Some("True")
                    || p.peek("RememberCounteredCMC") == Some("True"))
            {
                return None;
            }
            if special_effects.is_none()
                && !second_target_here
                && ((api == "RemoveCounter"
                    && (p.peek("RememberRemoved") == Some("True")
                        || p.peek("RememberAmount") == Some("True")))
                    || (api == "MoveCounter"
                        && (p.peek("RememberPut") == Some("True")
                            || p.peek("RememberAmount") == Some("True")))
                    || self.values_counts_for_later(&api, &p, sub.as_deref()))
                && sub.is_some()
                && !self.sub_is_api(sub.as_deref(), "ImmediateTrigger")
                && !self.sub_is_api(sub.as_deref(), "DelayedTrigger")
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && !p.has("Condition")
                && !p.has("ConditionPresent")
                && !p.has("ConditionCheckSVar")
                && !p.has("ConditionDefined")
            {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_target = chain.target.clone();
                let saved_up_to = chain.target_up_to;
                let saved_exact = chain.target_exact;
                let saved_is_x = chain.target_is_x;
                let saved_up_to_x = chain.target_up_to_x;
                let saved_constraint = chain.target_constraint;
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                let flags = LineFlags {
                    targets_here,
                    targets_a_player,
                    single_target: chain.target_exact.is_none()
                        && chain.target_range.is_none()
                        && !chain.target_is_x
                        && chain.target_constraint.is_none()
                        && chain.target_up_to.is_none_or(|n| n == 1),
                    prior_target_used: !targets_here && !chain.effects.is_empty(),
                };
                let exact_two = chain.target_exact == Some(2);
                let rem_effs = if api == "RemoveCounter" {
                    self.remove_counter_remembered_chain(
                        &mut p,
                        &mut sub,
                        target.as_deref(),
                        targets_here,
                        chain,
                    )
                    .or_else(|| {
                        p = saved_p.clone();
                        sub.clone_from(&saved_sub);
                        chain.target.clone_from(&saved_target);
                        chain.target_up_to = saved_up_to;
                        chain.target_exact = saved_exact;
                        chain.target_is_x = saved_is_x;
                        chain.target_up_to_x = saved_up_to_x;
                        chain.target_constraint = saved_constraint;
                        (*self.unclaimed.borrow_mut()).clone_from(&saved_unclaimed);
                        self.body.statics.truncate(saved_statics_len);
                        self.counter_remembered_amount_chain(
                            &api,
                            &mut p,
                            &mut sub,
                            target.as_deref(),
                            flags,
                            false,
                            exact_two,
                            chain,
                        )
                    })
                } else {
                    self.counter_remembered_amount_chain(
                        &api,
                        &mut p,
                        &mut sub,
                        target.as_deref(),
                        flags,
                        false,
                        exact_two,
                        chain,
                    )
                };
                if let Some(effects) = rem_effs {
                    special_effects = Some(effects);
                } else {
                    p = saved_p;
                    sub = saved_sub;
                    chain.target = saved_target;
                    chain.target_up_to = saved_up_to;
                    chain.target_exact = saved_exact;
                    chain.target_is_x = saved_is_x;
                    chain.target_up_to_x = saved_up_to_x;
                    chain.target_constraint = saved_constraint;
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                }
            }
            let try_remember_this_way = special_effects.is_none()
                && !second_target_here
                && sub.is_some()
                && !self.sub_is_api(sub.as_deref(), "ImmediateTrigger")
                && !self.sub_is_api(sub.as_deref(), "DelayedTrigger")
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && !p.has("Condition")
                && !p.has("ConditionPresent")
                && !p.has("ConditionCheckSVar")
                && !p.has("ConditionDefined")
                && ((matches!(api.as_str(), "Destroy" | "DestroyAll")
                    && p.peek("RememberDestroyed") == Some("True"))
                    || (api == "Mill" && p.peek("RememberMilled") == Some("True"))
                    || (api == "Discard" && p.peek("RememberDiscarded") == Some("True"))
                    || (matches!(api.as_str(), "ChangeZone" | "ChangeZoneAll")
                        && p.peek("RememberChanged") == Some("True"))
                    || (api == "GainControl" && p.peek("RememberControlled") == Some("True"))
                    || (api == "Dig"
                        && p.peek("ChangeNum") == Some("All")
                        && p.peek("DestinationZone") == Some("Exile")
                        && p.peek("RememberChanged") == Some("True")
                        && !self.sub_is_api(sub.as_deref(), "Effect"))
                    || (api == "Dig"
                        && !targets_here
                        && p.peek("ChangeNum") == Some("All")
                        && p.peek("Reveal") == Some("True")
                        && p.peek("DestinationZone") == Some("Hand")
                        && p.peek("ChangeValid") == Some("Card")
                        && matches!(p.peek("Defined"), None | Some("You"))
                        && p.peek("RememberChanged") == Some("True")));
            let remembered_effects = if let Some(effects) = special_effects {
                Some(effects)
            } else if try_remember_this_way {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_target = chain.target.clone();
                let saved_up_to = chain.target_up_to;
                let saved_exact = chain.target_exact;
                let saved_is_x = chain.target_is_x;
                let saved_up_to_x = chain.target_up_to_x;
                let saved_distinct_cmc = chain.target_distinct_mana_values;
                let saved_constraint = chain.target_constraint;
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                if let Some(effects) = self.remembered_this_way_chain(
                    &api,
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target,
                        prior_target_used,
                    },
                    chain,
                ) && !sub
                    .as_deref()
                    .and_then(|s| self.svars.get(s.trim()))
                    .is_some_and(|b| b.contains("Remembered"))
                {
                    Some(effects)
                } else {
                    p = saved_p;
                    sub = saved_sub;
                    chain.target = saved_target;
                    chain.target_up_to = saved_up_to;
                    chain.target_exact = saved_exact;
                    chain.target_is_x = saved_is_x;
                    chain.target_up_to_x = saved_up_to_x;
                    chain.target_distinct_mana_values = saved_distinct_cmc;
                    chain.target_constraint = saved_constraint;
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                    None
                }
            } else {
                None
            };
            let remembered_effects = if let Some(effects) = remembered_effects {
                Some(effects)
            } else if !second_target_here
                && api == "RemoveCounter"
                && (p.peek("RememberRemoved") == Some("True")
                    || p.peek("RememberAmount") == Some("True"))
                && sub.is_some()
                && !self.sub_is_api(sub.as_deref(), "ImmediateTrigger")
                && !self.sub_is_api(sub.as_deref(), "DelayedTrigger")
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !p.has("Condition")
                && !p.has("ConditionPresent")
                && !p.has("ConditionCheckSVar")
                && !p.has("ConditionDefined")
            {
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                if let Some(effects) = self.wave29_remove_counter_remembered_chain(
                    &mut p,
                    &mut sub,
                    optional_counter,
                    target.as_deref(),
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target,
                        prior_target_used,
                    },
                    chain,
                ) {
                    Some(effects)
                } else {
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                    None
                }
            } else {
                None
            };
            let remembered_effects = if let Some(effects) = remembered_effects {
                Some(effects)
            } else if !second_target_here
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && !p.has("Condition")
                && !p.has("ConditionPresent")
                && !p.has("ConditionCheckSVar")
                && !p.has("ConditionDefined")
                && ((api == "Mill" && p.peek("RememberMilled") == Some("True"))
                    || (matches!(api.as_str(), "ChangeZone" | "ChangeZoneAll")
                        && p.peek("RememberChanged") == Some("True"))
                    || (api == "ChangeZone"
                        && p.peek("NoShuffle") == Some("True")
                        && p.peek("RememberSearcher") == Some("True")))
            {
                let saved_p = p.clone();
                let saved_sub = sub.clone();
                let saved_target = chain.target.clone();
                let saved_up_to = chain.target_up_to;
                let saved_exact = chain.target_exact;
                let saved_is_x = chain.target_is_x;
                let saved_up_to_x = chain.target_up_to_x;
                let saved_distinct_cmc = chain.target_distinct_mana_values;
                let saved_constraint = chain.target_constraint;
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                if let Some(effects) = self.wave24a_remembered_chain(
                    &api,
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target,
                        prior_target_used,
                    },
                    chain,
                ) && !sub
                    .as_deref()
                    .and_then(|s| self.svars.get(s.trim()))
                    .is_some_and(|b| b.contains("Remembered"))
                {
                    Some(effects)
                } else {
                    p = saved_p;
                    sub = saved_sub;
                    chain.target = saved_target;
                    chain.target_up_to = saved_up_to;
                    chain.target_exact = saved_exact;
                    chain.target_is_x = saved_is_x;
                    chain.target_up_to_x = saved_up_to_x;
                    chain.target_distinct_mana_values = saved_distinct_cmc;
                    chain.target_constraint = saved_constraint;
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                    None
                }
            } else {
                None
            };
            let remembered_effects = remembered_effects.or_else(|| {
                if second_target_here
                    || third_target_here
                    || sub.is_none()
                    || unless.is_some()
                    || dying.is_some()
                    || at_end.is_some()
                    || optional_counter
                {
                    return None;
                }
                if api == "Discard"
                    && let Some(effs) =
                        self.wave28d_blightning_discard_pair(&mut p, &mut sub, target.as_deref())
                {
                    return Some(effs);
                }
                if api == "Attach"
                    && !self.on_a_spell
                    && !targets_here
                    && p.peek("Object") == Some("Self")
                    && p.has("Choices")
                    && let Some(effs) = self.wave28d_attach_move_self_chain(&mut p, &mut sub)
                {
                    return Some(effs);
                }
                if api == "ChangeZone"
                    && !self.on_a_spell
                    && targets_here
                    && single_target
                    && p.peek("Origin") == Some("Graveyard")
                    && p.peek("Destination") == Some("Battlefield")
                    && self.sub_is_api(sub.as_deref(), "Attach")
                    && let Some(effs) =
                        self.wave28d_reanimate_and_attach_self(&mut p, &mut sub, target.as_deref())
                {
                    return Some(effs);
                }
                let allow_capture_delayed = sub
                    .as_deref()
                    .and_then(|s| self.svars.get(s.trim()))
                    .and_then(|b| Params::parse(b))
                    .is_some_and(|(d_api, mut dp)| {
                        dp.drop_prose();
                        d_api == "DelayedTrigger"
                            && (self.wave29a_is_capture_delayed_trigger(&dp)
                                || Self::zones_waits_for_the_end(&dp))
                    });
                if (self.sub_is_api(sub.as_deref(), "ImmediateTrigger")
                    && !matches!(api.as_str(), "Amass" | "Attach"))
                    || (self.sub_is_api(sub.as_deref(), "DelayedTrigger") && !allow_capture_delayed)
                {
                    return None;
                }
                let line_flags = LineFlags {
                    targets_here,
                    targets_a_player,
                    single_target,
                    prior_target_used,
                };
                if api == "Mill"
                    && p.peek("Imprint") == Some("True")
                    && let Some(effs) = self.wave28d_mill_imprint_capture(
                        &api,
                        &mut p,
                        &mut sub,
                        target.as_deref(),
                        line_flags,
                        chain,
                    )
                {
                    return Some(effs);
                }
                self.wave29_zones_reanimate_haste_at_eot(
                    &api,
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    targets_here,
                    single_target,
                )
                .or_else(|| {
                    self.wave27c_try_capture_affected_chain(
                        spec,
                        &api,
                        &mut p,
                        &mut sub,
                        target.as_deref(),
                        line_flags,
                        chain,
                    )
                })
                .or_else(|| {
                    self.wave29_zones_remembered_chain(
                        &api,
                        &mut p,
                        &mut sub,
                        target.as_deref(),
                        targets_here,
                        single_target,
                        line_flags,
                        chain,
                    )
                })
            });
            if let Some(effects) = remembered_effects {
                effects
            } else if let Some((effects, wrap)) = self.wave27c_multi_target_step(
                &api,
                &mut p,
                &mut sub,
                chain,
                third_target_here,
                had_second_target,
                targets_here,
            ) {
                wave27c_multi_wrap = wrap;
                effects
            } else if !second_target_here
                && !third_target_here
                && let Some(effects) = self.wave27c_remembered_step(
                    &api,
                    &mut p,
                    target.as_deref(),
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target,
                        prior_target_used,
                    },
                )
            {
                effects
            } else if !second_target_here
                && !third_target_here
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) = self.wave28b_chain_step(
                    &api,
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    targets_here,
                    targets_a_player,
                    single_target,
                )
            {
                effects
            } else if !second_target_here
                && !third_target_here
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) = self.hand_draw_second_target_step(
                    &api,
                    &mut p,
                    sub.as_ref(),
                    chain,
                    had_second_target,
                    targets_here,
                )
            {
                effects
            } else if !second_target_here
                && !third_target_here
                && api == "DealDamage"
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) =
                    self.wave30b_surtland_flinger_deal_damage(&mut p, &mut sub, target.as_deref())
            {
                effects
            } else if !second_target_here
                && !third_target_here
                && had_second_target
                && !had_third_target
                && !targets_here
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) = self.values_about_second_target(&api, &mut p, chain)
            {
                effects
            } else if !second_target_here
                && !third_target_here
                && had_second_target
                && !had_third_target
                && !targets_here
                && api == "Effect"
                && p.peek("RememberObjects") == Some("Targeted")
                && matches!(
                    chain.target.as_deref(),
                    Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
                )
                && chain
                    .second_target
                    .as_deref()
                    .is_some_and(|t| t.starts_with("TargetSpec::Object("))
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(second_spec) = chain.second_target.clone()
                && let Some(inner) = self.effect_of_inner(
                    &api,
                    &mut p,
                    Some(&second_spec),
                    LineFlags {
                        targets_here: false,
                        targets_a_player: false,
                        single_target: chain.second_target_up_to.is_none_or(|n| n <= 1)
                            && chain.second_target_range.is_none(),
                        prior_target_used: true,
                    },
                )
            {
                vec![format!("Effect::WithSecondTarget(&[{}])", inner.join(", "))]
            } else if !second_target_here
                && !third_target_here
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && !optional_counter
                && let Some(effects) = self.wave29_top_special_chain(
                    &api,
                    &mut p,
                    chain,
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target,
                        prior_target_used,
                    },
                    had_second_target,
                )
            {
                effects
            } else if !second_target_here
                && !third_target_here
                && unless.is_none()
                && dying.is_none()
                && at_end.is_none()
                && let Some(effects) = self.when_you_do_chain(
                    &api,
                    &mut p,
                    &mut sub,
                    target.as_deref(),
                    LineFlags {
                        targets_here,
                        targets_a_player,
                        single_target,
                        prior_target_used,
                    },
                    chain,
                )
            {
                effects
            } else {
                self.values_claim_counted(&api, &mut p, sub.as_deref());
                self.claim_followed_remember_flag(&api, &mut p, sub.as_deref());
                if matches!(api.as_str(), "CopyPermanent" | "Token") {
                    self.wave28d_claim_unused_remember_tokens(&mut p, sub.is_some());
                }
                let Some(effects) = (if second_target_here {
                    let second_single = chain.second_target_up_to.is_none_or(|n| n <= 1)
                        && chain.second_target_range.is_none()
                        && !chain.second_target_is_x;
                    let no_line_riders = unless.is_none()
                        && dying.is_none()
                        && at_end.is_none()
                        && !optional_counter
                        && !p.has("Condition")
                        && !p.has("ConditionPresent")
                        && !p.has("ConditionCheckSVar")
                        && !p.has("ConditionDefined");
                    let second_is_obj = target
                        .as_deref()
                        .is_some_and(|t| t.starts_with("TargetSpec::Object("));
                    match api.as_str() {
                        "Pump"
                            if second_single
                                && no_line_riders
                                && second_is_obj
                                && ["NumAtt", "NumDef"].iter().all(|key| {
                                    p.peek(key).is_none_or(|value| value.parse::<i16>().is_ok())
                                }) =>
                        {
                            let mut probe = p.clone();
                            let saved_unclaimed = self.unclaimed.borrow().clone();
                            let saved_statics_len = self.body.statics.len();
                            if let Some(effs) = self.pump_effect(
                                &mut probe,
                                target.as_deref().expect("second target"),
                                true,
                            ) && probe.exhausted()
                            {
                                p = probe;
                                Some(effs)
                            } else {
                                *self.unclaimed.borrow_mut() = saved_unclaimed;
                                self.body.statics.truncate(saved_statics_len);
                                wrap_in_second_target = true;
                                self.effect_of_inner(
                                    &api,
                                    &mut p,
                                    target.as_deref(),
                                    LineFlags {
                                        targets_here: true,
                                        targets_a_player,
                                        single_target: second_single,
                                        prior_target_used: false,
                                    },
                                )
                            }
                        }
                        "Fight"
                            if p.has("ExcessSVar")
                                && unless.is_none()
                                && dying.is_none()
                                && at_end.is_none()
                                && !optional_counter =>
                        {
                            self.wave24a_fight_excess_damage_chain(&mut p, &mut sub, chain)
                        }
                        "Fight" => {
                            let same_line_pair = chain.second_target_constraint
                                == Some("TargetConstraint::DistinctFromPriorTargetGroups")
                                && (chain.target == chain.second_target
                                    || Self::lane_related_takes_rivals(&mut p))
                                && p.peek("Defined").is_none();
                            self.fight_effect(&mut p, true, same_line_pair)
                        }
                        "DealDamage"
                            if p.peek("DamageSource") == Some("ParentTarget")
                                && p.has("ExcessSVar")
                                && unless.is_none()
                                && dying.is_none()
                                && at_end.is_none()
                                && !optional_counter =>
                        {
                            self.wave24a_bite_excess_damage_chain(&mut p, &mut sub, chain)
                        }
                        "DealDamage" if p.has(super::lane_values::BITES_FIRST) => {
                            p.take(super::lane_values::BITES_FIRST);
                            (second_single && no_line_riders).then(|| {
                                vec![
                                    "Effect::DamageEqualToPower { dealer: TargetSlot::Second, to: TargetSlot::First }"
                                        .to_string(),
                                ]
                            })
                        }
                        "DealDamage" if p.peek("DamageSource") == Some("ParentTarget") => {
                            let mut probe = p.clone();
                            if second_single
                                && (second_is_obj
                                    || target.as_deref()
                                        == Some("TargetSpec::CreatureOrPlaneswalker"))
                                && let Some(effs) = self.bite_effect(&mut probe)
                            {
                                p = probe;
                                Some(effs)
                            } else {
                                self.wave29b_bite_effect(&mut p, target.as_deref())
                            }
                        }
                        "EachDamage" => self
                            .wave29b_each_damage_effect(&mut p, target.as_deref())
                            .or_else(|| {
                                self.wave28_effects_each_damage_valid_effect(
                                    &mut p,
                                    target.as_deref(),
                                )
                            }),
                        "Effect"
                            if p.peek("RememberObjects") == Some("ParentTarget & Targeted") =>
                        {
                            self.wave28_effects_must_attack_second_target(&mut p, chain)
                        }
                        "MoveCounter"
                            if (p.peek("RememberPut") == Some("True")
                                || p.peek("RememberAmount") == Some("True"))
                                && sub.is_some()
                                && no_line_riders
                                && !p.has("Condition")
                                && !p.has("ConditionPresent")
                                && !p.has("ConditionCheckSVar")
                                && !p.has("ConditionDefined") =>
                        {
                            self.counter_remembered_amount_chain(
                                "MoveCounter",
                                &mut p,
                                &mut sub,
                                target.as_deref(),
                                LineFlags {
                                    targets_here: true,
                                    targets_a_player: false,
                                    single_target: second_single,
                                    prior_target_used: true,
                                },
                                true,
                                false,
                                chain,
                            )
                        }
                        "MoveCounter" => {
                            self.move_counter_effect(&mut p, target.as_deref(), true, true, false)
                        }
                        "Tap"
                            if second_single
                                && no_line_riders
                                && second_is_obj
                                && matches!(p.peek("Defined"), None | Some("Targeted")) =>
                        {
                            p.take("Defined");
                            let mut out =
                                vec!["Effect::TapTargetSlot(TargetSlot::Second)".to_string()];
                            if let Some(second_spec) = target.as_deref()
                                && let Some(sup) = self
                                    .wave28d_take_slot2_parent_suppress_untap(&mut sub, second_spec)
                            {
                                out.push(sup);
                            } else if let Some(put) =
                                self.wave29b_take_slot2_parent_put_counter(&mut sub)
                            {
                                out.push(put);
                            }
                            Some(out)
                        }
                        "Untap"
                            if second_single
                                && no_line_riders
                                && second_is_obj
                                && matches!(p.peek("Defined"), None | Some("Targeted")) =>
                        {
                            p.take("Defined");
                            Some(vec![
                                "Effect::UntapTargetSlot(TargetSlot::Second)".to_string(),
                            ])
                        }
                        "Clone" => self.become_copy_effect(&mut p, target.as_deref(), true, true),
                        "ExchangeControl" => {
                            let same_line_pair = !had_first_target
                                && chain.second_target_constraint
                                    == Some("TargetConstraint::DistinctFromPriorTargetGroups")
                                && chain.target == chain.second_target
                                && p.peek("Defined").is_none();
                            if same_line_pair
                                || p.take("Defined").as_deref() == Some("ParentTarget")
                            {
                                Self::lane_related_may_exchange(&mut p)
                                    .map(|exchange| vec![exchange])
                            } else {
                                None
                            }
                        }
                        "Destroy"
                            if second_single
                                && no_line_riders
                                && second_is_obj
                                && matches!(p.peek("Defined"), None | Some("Targeted"))
                                && matches!(p.peek("NoRegen"), None | Some("True"))
                                && p.entries.iter().all(|(k, _)| {
                                    matches!(k.as_str(), "Defined" | "NoRegen" | "IsCurse")
                                }) =>
                        {
                            p.take("Defined");
                            p.take("IsCurse");
                            match p.take("NoRegen").as_deref() {
                                None => Some(vec![
                                    "Effect::DestroyTargetSlots { targets: &[TargetSlot::Second], no_regen: false }"
                                        .to_string(),
                                ]),
                                Some("True") => Some(vec![
                                    "Effect::DestroyTargetSlots { targets: &[TargetSlot::Second], no_regen: true }"
                                        .to_string(),
                                ]),
                                Some(_) => None,
                            }
                        }
                        "Attach" if p.peek("RememberAttached") == Some("True") => {
                            p.take("RememberAttached");
                            self.wave26c_attach_slot_second_target(
                                &mut p,
                                chain,
                                target.as_deref()?,
                            )
                            .and_then(|attached| {
                                self.lane_effects2_attached_to_second(&attached, &mut sub, chain)
                            })
                        }
                        "Attach" => self.wave26c_attach_slot_second_target(
                            &mut p,
                            chain,
                            target.as_deref()?,
                        ),
                        "ChangeZone" if p.peek("ThisDefinedAndTgts") == Some("ParentTarget") => {
                            self.wave29b_two_slot_blink_effect(&mut p, &mut sub, chain)
                        }
                        "ChangeZone"
                            if target.as_deref().is_some_and(|t| {
                                t.starts_with("TargetSpec::CardInFirstTargetsGraveyard(")
                            }) =>
                        {
                            if let Some(effs) = self.wave30b_first_target_gy_remembered_exile(
                                &mut p,
                                &mut sub,
                                target.as_deref()?,
                                chain,
                            ) {
                                Some(effs)
                            } else if p.peek("Shuffle") == Some("True") {
                                Self::wave29a_first_target_graveyard_shuffle_into_library(
                                    &mut p,
                                    target.as_deref()?,
                                    chain,
                                )
                            } else {
                                wrap_in_second_target = true;
                                Self::wave26c_first_target_graveyard_change_zone(
                                    &mut p,
                                    target.as_deref()?,
                                )
                            }
                        }
                        _ => {
                            wrap_in_second_target = true;
                            let raw = self.wave27c_slot2_or_slot3_effect(
                                &api,
                                &mut p,
                                target.as_deref(),
                                targets_a_player,
                                second_single,
                                true,
                            );
                            if api == "GainControl"
                                && !second_single
                                && target.is_some()
                                && !targets_a_player
                            {
                                raw.and_then(Self::rewrite_multi_target_gain_control)
                            } else {
                                raw
                            }
                        }
                    }
                } else if api == "Fight" {
                    if targets_here
                        && target
                            .as_deref()
                            .is_some_and(|t| t.starts_with("TargetSpec::Object("))
                        && chain.target_exact.is_none()
                        && chain.target_range.is_none()
                        && !chain.target_is_x
                        && !chain.target_up_to_x
                        && !chain.has_times_kicked_target()
                        && chain.target_constraint.is_none()
                        && chain.target_up_to.is_none_or(|n| n == 1)
                    {
                        self.fight_effect(&mut p, false, false)
                    } else {
                        None
                    }
                } else if api == "ChangeZone"
                    && !self.on_a_spell
                    && targets_here
                    && chain.target_constraint == Some("TargetConstraint::OnePerPlayer")
                    && p.peek("Origin") == Some("Battlefield")
                    && p.peek("Destination") == Some("Exile")
                    && p.peek("Duration") == Some("UntilHostLeavesPlay")
                    && matches!(p.peek("Defined"), None | Some("Targeted"))
                    && !p.has("ThisDefinedAndTgts")
                    && let Some(target_spec) = target
                        .as_deref()
                        .filter(|t| t.starts_with("TargetSpec::Object("))
                {
                    p.take("Origin");
                    p.take("Destination");
                    p.take("Duration");
                    p.take("Defined");
                    p.take("IsCurse");
                    Some(vec![format!(
                        "Effect::exile_until({target_spec}, ExileUntil::SourceLeavesBattlefield)"
                    )])
                } else if api == "SwitchBlock" {
                    let exact_two_same = chain.target_exact == Some(2)
                        && chain.target_constraint == Some("TargetConstraint::SameController");
                    self.switch_block_effect(
                        &mut p,
                        target.as_deref(),
                        targets_here,
                        exact_two_same,
                    )
                } else {
                    let is_multi_target = chain.target_exact.is_some()
                        || chain.target_range.is_some()
                        || chain.target_is_x
                        || chain.target_up_to_x
                        || chain.has_times_kicked_target()
                        || chain.target_constraint.is_some()
                        || chain.target_up_to.is_some_and(|n| n > 1);
                    let single_target = !is_multi_target;
                    let prior_target_used = !targets_here
                        && (!chain.effects.is_empty() || self.capture_scope.is_some());
                    let saved_single_obj = std::mem::replace(
                        &mut self.single_object_target,
                        single_target
                            && target
                                .as_deref()
                                .is_some_and(|t| t.starts_with("TargetSpec::Object(")),
                    );
                    let next_self_shuffle = self.sub_is_unconditional_self_shuffle(sub.as_deref());
                    let saved_self_shuffle =
                        std::mem::replace(&mut self.next_sub_is_self_shuffle, next_self_shuffle);
                    let raw = self.effect_of_inner(
                        &api,
                        &mut p,
                        target.as_deref(),
                        LineFlags {
                            targets_here,
                            targets_a_player,
                            single_target,
                            prior_target_used,
                        },
                    );
                    self.next_sub_is_self_shuffle = saved_self_shuffle;
                    self.single_object_target = saved_single_obj;
                    if api == "GainControl"
                        && is_multi_target
                        && target.is_some()
                        && !targets_a_player
                    {
                        raw.and_then(Self::rewrite_multi_target_gain_control)
                    } else {
                        raw
                    }
                }) else {
                    // An API with no rule at all is a different report than a rule
                    // that met a value it cannot say — the first is a missing
                    // effect, the second is a missing case in one that exists.
                    if is_supported_api(&api) {
                        self.note(format!("unreadable value in `{api}`"));
                    } else {
                        self.note(format!("effect `{api}`"));
                    }
                    return None;
                };
                effects
            }
        };
        // The condition on "if ..., you may discard" or "counter ... unless"
        // gates the offer itself, just as a condition on a remembered card
        // gates both its price and the zone change.
        let condition_outside_unless = unless.is_some()
            && ((matches!(api.as_str(), "Draw" | "Discard" | "Counter")
                && p.has("ConditionPresent"))
                || (self.capture_scope.is_some()
                    && api == "ChangeZoneAll"
                    && matches!(
                        p.peek("ConditionDefined"),
                        Some("Remembered" | "RememberedLKI")
                    ))
                || (matches!(
                    p.peek("ConditionDefined"),
                    Some("TriggeredCardLKICopy" | "TriggeredCard")
                ) && (p.has("ConditionPresent") || p.has("ConditionNotPresent"))));
        // "You may return up to one target" allows a second refusal
        // when the spell resolves, after the target was named.
        let effects = if api == "ChangeZone" && second_target_here
            && self.rule_sentence().is_some_and(|s| s.contains("you may return up to one target creature card from your graveyard to your hand"))
        {
            vec![format!("Effect::IfTargetMatches {{ filter: &Filter::InZone(ZoneRef::Graveyard), \
                then: &[Effect::MayDo {{ effects: &[{}] }}] }}", effects.join(", "))]
        } else {
            effects
        };
        Self::wave29_top_claim_benign_line_flags(&api, &mut p);
        let saved_cond_single_obj = std::mem::replace(
            &mut self.single_object_target,
            chain.target_exact.is_none()
                && chain.target_range.is_none()
                && !chain.target_is_x
                && !chain.target_up_to_x
                && chain.target_constraint.is_none()
                && chain.target_up_to.is_none_or(|n| n <= 1)
                && target
                    .as_deref()
                    .is_some_and(|t| t.starts_with("TargetSpec::Object(")),
        );
        let wrapped_res = if condition_outside_unless {
            Some(effects)
        } else {
            self.wrap_line_condition(&api, &mut p, &mut sub, target.as_deref(), effects)
        };
        self.single_object_target = saved_cond_single_obj;
        let mut effects = wrapped_res?;
        if prevent_damaged_regeneration {
            effects.push("Effect::DamagedThisWayCantBeRegenerated".to_string());
        }
        if let Some(dying_eff) = dying {
            if second_target_here && !wrap_in_second_target {
                effects.push(format!("Effect::WithSecondTarget(&[{dying_eff}])"));
            } else {
                effects.push(dying_eff);
            }
        }
        effects.extend(at_end);
        let mut effects = match unless {
            Some(unless) => vec![self.unless_wrap(unless, effects, &mut sub, chain)?],
            None => effects,
        };
        if tap_self_if_damaged_you {
            effects.push(
                "Effect::IfCondition { condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::DamageDealtToYou), 1), then: &[Effect::TapSelf], otherwise: &[] }"
                    .to_string(),
            );
        }
        let effects = if condition_outside_unless {
            self.wrap_line_condition(&api, &mut p, &mut sub, target.as_deref(), effects)?
        } else {
            effects
        };
        let effects = if optional_counter {
            vec![format!(
                "Effect::MayDo {{ effects: &[{}] }}",
                effects.join(", ")
            )]
        } else {
            effects
        };
        let effects = if refers_to_attacker && !effects.is_empty() {
            vec![format!(
                "Effect::WithEventObject(&[{}])",
                effects.join(", ")
            )]
        } else if wrap_in_second_target && !effects.is_empty() {
            vec![format!(
                "Effect::WithSecondTarget(&[{}])",
                effects.join(", ")
            )]
        } else if let Some(action) = wave27c_multi_wrap
            && !effects.is_empty()
        {
            match action {
                super::wave27c::MultiTargetAction::ThirdTarget => {
                    vec![format!(
                        "Effect::WithThirdTarget(&[{}])",
                        effects.join(", ")
                    )]
                }
                super::wave27c::MultiTargetAction::AllTargets => {
                    vec![format!("Effect::WithAllTargets(&[{}])", effects.join(", "))]
                }
            }
        } else {
            effects
        };
        let pay_before_followup = api == "ChooseNumber"
            && sub.is_some()
            && effects
                .iter()
                .any(|e| e.contains("pay_cost: Some(VariablePayKind::"));
        if pay_before_followup
            && !matches!(&effects[..], [choice] if choice.starts_with("Effect::ChooseNumberEx {")
                && choice.ends_with("then: &[] }"))
        {
            return self.deny("a wrapped variable payment with a follow-up".to_string());
        }
        if api != "RemoveCounter" {
            self.chain_prev_removed_counters = false;
        }
        let effects = if second_target_here && api == "DealDamage" {
            self.lane_filter_one_damage_event(chain, sub.as_deref(), effects)?
        } else {
            effects
        };
        let choice_index = chain.effects.len();
        let saved_imp = self.wave30a_allow_clear_imprinted;
        Self::push_effects_merging_kicked(&mut chain.effects, effects);
        let sub_ok = self.chain_sub_ability(sub, chain);
        self.wave30a_allow_clear_imprinted = saved_imp;
        sub_ok?;
        if chain.second_target.is_some() {
            for effect in &mut chain.effects {
                if effect == "Effect::TapTarget" {
                    *effect = "Effect::TapTargetSlot(TargetSlot::First)".to_string();
                } else if effect == "Effect::UntapTarget" {
                    *effect = "Effect::UntapTargetSlot(TargetSlot::First)".to_string();
                }
            }
        }
        if pay_before_followup {
            // Only the selected and successfully paid number enables the
            // follow-up. The reader above still sees its target declarations
            // and the chosen-number producer in the enclosing chain.
            let followup = chain.effects.drain(choice_index + 1..).collect::<Vec<_>>();
            let choice = &mut chain.effects[choice_index];
            choice.truncate(choice.len() - "then: &[] }".len());
            choice.push_str("then: &[");
            choice.push_str(&followup.join(", "));
            choice.push_str("] }");
        }
        Some(())
    }

    /// Whether a line further down the `SubAbility$` chain declares a target.
    pub(super) fn later_line_targets(&self, first: Option<&str>) -> bool {
        let mut seen = 0;
        let mut next = first.map(str::to_string);
        while let Some(name) = next.take() {
            seen += 1;
            let Some(body) = self.svars.get(&name) else {
                return false;
            };
            if seen > 16 {
                return false;
            }
            let Some((api, mut p)) = Params::parse(body) else {
                return false;
            };
            // Earthbend supplies its land target without a ValidTgts field.
            if api == "Earthbend" || p.has("ValidTgts") {
                return true;
            }
            next = p.take("SubAbility");
        }
        false
    }

    pub(super) fn chain_sub_ability(
        &mut self,
        sub: Option<String>,
        chain: &mut Chain,
    ) -> Option<()> {
        let Some(name) = sub else {
            return Some(());
        };
        let Some(body) = self.svars.get(&name).cloned() else {
            return self.deny(format!("`SubAbility$ {name}` names no SVar"));
        };
        self.chain(&body, chain)
    }

    /// Read the reference's remembered-object encoding of one simultaneous
    /// tap/untap sweep. The first line remembers exactly the tapped matches;
    /// the second taps their untapped complement. The technical cleanup has
    /// no rules effect because the DSL captures both sets in one snapshot.
    fn toggle_tap_all_effect(&self, line: &Params) -> Option<String> {
        let mut p = line.clone();
        let first = p.take("ValidCards")?;
        let base = first.strip_suffix(".tapped")?;
        if base.is_empty() || p.take("RememberUntapped").as_deref() != Some("True") {
            return None;
        }
        let sub = p.take("SubAbility")?;
        if !p.exhausted() {
            return None;
        }
        let body = self.svars.get(sub.trim())?;
        let (api, mut sp) = Params::parse(body)?;
        if api != "TapAll" {
            return None;
        }
        sp.drop_prose();
        let complement = sp.take("ValidCards")?;
        if complement != format!("{base}.untapped+!IsRemembered") {
            return None;
        }
        let cleanup = sp.take("SubAbility")?;
        if !sp.exhausted() {
            return None;
        }
        let cleanup_body = self.svars.get(cleanup.trim())?;
        let (cleanup_api, mut cp) = Params::parse(cleanup_body)?;
        cp.drop_prose();
        if cleanup_api != "Cleanup"
            || cp.take("ClearRemembered").as_deref() != Some("True")
            || !cp.exhausted()
        {
            return None;
        }
        let filter = self.filter_expr(base)?;
        Some(format!("Effect::ToggleTapAll {{ filter: &{filter} }}"))
    }

    /// Read a targeted player's battlefield objects separated by the resolving
    /// spell's controller, with the targeted player choosing the pile to
    /// destroy (`CR 700.3`). `EventObject` is singular inside each iteration,
    /// so the chosen pile needs an explicit per-object loop rather than one
    /// `Destroy` that would affect only its first object.
    fn targeted_battlefield_two_piles_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if !targets_here
            || target != Some("TargetSpec::Player(PlayerRel::Chosen)")
            || p.take("Separator").as_deref() != Some("You")
            || p.take("Zone").as_deref() != Some("Battlefield")
        {
            return None;
        }
        let valid = p.take("ValidCards")?;
        let chosen = p.take("ChosenPile")?;
        if !p.exhausted() {
            return None;
        }

        let body = self.svars.get(chosen.trim())?.clone();
        let (api, mut sp) = Params::parse(&body)?;
        sp.drop_prose();
        if api != "Destroy" || sp.take("Defined").as_deref() != Some("Remembered") {
            return None;
        }
        let no_regen = match sp.take("NoRegen").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if !sp.exhausted() {
            return None;
        }

        let base = self.filter_expr(&valid)?;
        let filter = format!("Filter::And(&[{base}, Filter::ControlledBy(PlayerRel::Chosen)])");
        let filter = self.body.filter_static("TWO_PILES", &filter);
        let destroy = if no_regen {
            "Effect::destroy_no_regen(TargetSpec::EventObject)"
        } else {
            "Effect::destroy(TargetSpec::EventObject)"
        };
        Some(vec![format!(
            "Effect::SeparateIntoTwoPiles {{ \
             separator: PlayerRel::You, \
             pile_chooser: PlayerRel::Chosen, \
             zone: ZoneSel::Battlefield, \
             filter: &{filter}, \
             only_found: false, \
             chosen_pile: &[Effect::RepeatEachObject {{ \
             zone: ZoneSel::Battlefield, \
             filter: &Filter::Any, \
             only_found: true, \
             then: &[{destroy}] \
             }}], \
             unchosen_pile: &[] \
             }}"
        )])
    }

    // The requirement and the effect name the target differently when it
    // is a player: the wizard resolves `AnyPlayer`/`AnyOpponent` into the
    // spell's chosen player, and the effect then reads it back as
    // `PlayerRel::Chosen`. Handing the *requirement* to the effect
    // instead is how a burn spell ends up dealing damage to nothing at
    // all: `DealDamage` looks for an object target and finds none.
    pub(super) fn effect_target_of(spec: &str) -> String {
        match spec {
            "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent" => {
                "TargetSpec::Player(PlayerRel::Chosen)".to_string()
            }
            other => other.to_string(),
        }
    }

    pub(super) fn effect_target(chain: &Chain) -> Option<String> {
        chain
            .second_target
            .as_deref()
            .or(chain.target.as_deref())
            .map(Self::effect_target_of)
    }

    fn wrap_discarded_artifact_condition(
        p: &mut Params,
        effects: &[String],
    ) -> Option<Vec<String>> {
        p.claim_label("ConditionDescription", "ConditionPresent");
        if !p.exhausted() {
            return None;
        }
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::DiscardedMatching(&Filter::ARTIFACT)), 1), then: &[{}], otherwise: &[] }}",
            effects.join(", ")
        )])
    }

    /// "If an artifact card was discarded this way, untap …", read from three
    /// exact clauses. All three are peeked before any is taken: a line that
    /// differs in one keeps the others, for the general reading to read or
    /// refuse, and does not lose its condition to the comparison.
    fn is_discarded_artifact_untap(api: &str, p: &Params) -> bool {
        api == "Untap"
            && p.peek("ConditionDefined") == Some("Remembered")
            && p.peek("ConditionPresent") == Some("Card.Artifact")
            && p.peek("ConditionCompare") == Some("EQ1")
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn wrap_line_condition(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        effects: Vec<String>,
    ) -> Option<Vec<String>> {
        if api == "Pump"
            && p.peek("ConditionPresent") == Some("Card.HasCounters")
            && p.peek("ConditionCompare") == Some("GE1")
            && self
                .rule_sentence()
                .is_some_and(|s| s.contains("if it has a counter on it"))
        {
            p.take("ConditionPresent");
            p.take("ConditionCompare");
            if !p.exhausted() {
                return None;
            }
            return Some(vec![format!(
                "Effect::IfTargetMatches {{ filter: &Filter::HasAnyCounter, then: &[{}] }}",
                effects.join(", ")
            )]);
        }
        if Self::is_discarded_artifact_untap(api, p) {
            for key in ["ConditionDefined", "ConditionPresent", "ConditionCompare"] {
                p.take(key);
            }
            return Self::wrap_discarded_artifact_condition(p, &effects);
        }
        if p.exhausted() {
            return Some(effects);
        }
        if let Some(wrapped) = self.wrap_kicked_condition(api, p, target, &effects).ok()? {
            return Some(wrapped);
        }
        if let Some(wrapped) = self.wrap_optional_cost_condition(api, p, &effects).ok()? {
            return Some(wrapped);
        }
        if self.given_away == Some(super::lane_effects::Given::Equipped)
            && p.peek("ConditionDefined") == Some("Remembered")
        {
            self.given_away = None;
            for key in ["ConditionDefined", "ConditionPresent", "ConditionCompare"] {
                p.take(key);
            }
            return p.exhausted().then_some(effects);
        }
        if let Some(cond) = self.lane_effects_line_condition(p, target) {
            return Some(vec![format!(
                "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                effects.join(", ")
            )]);
        }
        if let Some(wrapped) = self.wave27c_wrap_remembered_condition(p, &effects) {
            return Some(wrapped);
        }
        if let Some(wrapped) = self.wave28a_wrap_remembered_svar_condition(p, &effects) {
            return Some(wrapped);
        }
        if let Some(cond) = self.take_life_total_line_condition(p) {
            return Some(vec![format!(
                "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                effects.join(", ")
            )]);
        }
        if !p.has("ConditionPresent") {
            if let Some(cond_raw) = p.peek("Condition")
                && let Some(cond) = Self::named_condition(cond_raw)
                    .or_else(|| Self::wave7_named_condition(cond_raw))
                    .or_else(|| Self::wave21c_named_condition(cond_raw))
            {
                p.take("Condition");
                p.take("ConditionDescription");
                if !p.exhausted() {
                    if let Some(key) = p.first_key() {
                        self.note(format!("unclaimed parameter `{api}.{key}`"));
                    }
                    return None;
                }
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                    effects.join(", ")
                )]);
            }
            if (self.on_a_spell || self.is_etb_self_trigger)
                && let Some(spent_raw) = p.peek("ConditionManaSpent").map(str::to_string)
            {
                let mut counts: Vec<(&'static str, u32)> = Vec::new();
                let mut all_colors = true;
                for tok in spent_raw.split_whitespace() {
                    if let Some(color) = super::mana_color_const(tok) {
                        if let Some((_, n)) = counts.iter_mut().find(|(c, _)| *c == color) {
                            *n += 1;
                        } else {
                            counts.push((color, 1));
                        }
                    } else {
                        all_colors = false;
                        break;
                    }
                }
                if all_colors && !counts.is_empty() {
                    p.take("ConditionManaSpent");
                    p.take("ConditionDescription");
                    if !p.exhausted() {
                        if let Some(key) = p.first_key() {
                            self.note(format!("unclaimed parameter `{api}.{key}`"));
                        }
                        return None;
                    }
                    let cond = if counts.len() == 1 {
                        let (color, n) = counts[0];
                        format!(
                            "Condition::AmountAtLeast(Amount::ManaColorSpentToCast({color}), {n})"
                        )
                    } else {
                        let parts: Vec<String> = counts
                            .into_iter()
                            .map(|(color, n)| {
                                format!(
                                    "Condition::AmountAtLeast(Amount::ManaColorSpentToCast({color}), {n})"
                                )
                            })
                            .collect();
                        format!("Condition::All(&[{}])", parts.join(", "))
                    };
                    return Some(vec![format!(
                        "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                        effects.join(", ")
                    )]);
                }
            }
            if let (Some(var), Some(cmp), Some(sub_name)) = (
                p.peek("ConditionCheckSVar").map(str::to_string),
                p.peek("ConditionSVarCompare").map(str::to_string),
                sub.clone(),
            ) && matches!(cmp.trim(), "LE6" | "LT7")
                && self.svars.get(var.trim()).map(|s| s.trim())
                    == Some("Count$ValidGraveyard Card.YouOwn")
            {
                p.take("ConditionCheckSVar");
                p.take("ConditionSVarCompare");
                p.take("ConditionDescription");
                if !p.exhausted() {
                    if let Some(key) = p.first_key() {
                        self.note(format!("unclaimed parameter `{api}.{key}`"));
                    }
                    return None;
                }
                let sub_body = self.svars.get(sub_name.trim())?.clone();
                let (sub_api, mut sp) = Params::parse(&sub_body)?;
                sp.drop_prose();
                if sp.has("SubAbility") || sp.has("ValidTgts") {
                    return None;
                }
                let sub_threshold = if sp.peek("Condition") == Some("Threshold") {
                    sp.take("Condition");
                    true
                } else if sp.peek("ConditionCheckSVar").map(str::trim) == Some(var.trim())
                    && sp.peek("ConditionSVarCompare").map(str::trim) == Some("GE7")
                {
                    sp.take("ConditionCheckSVar");
                    sp.take("ConditionSVarCompare");
                    true
                } else {
                    false
                };
                if !sub_threshold {
                    return None;
                }
                sp.take("ConditionDescription");
                let then_effects = self.effect_of(&sub_api, &mut sp, target, false, false)?;
                if !sp.exhausted() || then_effects.is_empty() {
                    return None;
                }
                *sub = None;
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: Condition::GraveyardCountAtLeast(7), then: &[{}], otherwise: &[{}] }}",
                    then_effects.join(", "),
                    effects.join(", ")
                )]);
            }
            if let Some(wrapped) = self.wave28b_check_svar_wrap(api, p, &effects) {
                return Some(wrapped);
            }
            if let Some(wrapped) = self.wave29b_check_svar_wrap(api, p, &effects) {
                return Some(wrapped);
            }
            if let Some(var) = p.peek("ConditionCheckSVar").map(str::to_string) {
                let cmp = p
                    .peek("ConditionSVarCompare")
                    .map_or_else(|| "GE1".to_string(), str::to_string);
                if let Some(cond) = self
                    .svar_condition(&var, &cmp)
                    .or_else(|| self.extra_svar_condition_clause(&var, &cmp))
                    .or_else(|| self.wave7_svar_condition(&var, &cmp))
                    .or_else(|| self.wave11_amount_compare_condition(&var, &cmp, true))
                    .or_else(|| self.wave28_dice_svar_condition(&var, &cmp))
                    .or_else(|| self.wave28b_inline_svar_condition(&var, &cmp))
                {
                    p.take("ConditionCheckSVar");
                    p.take("ConditionSVarCompare");
                    p.take("ConditionDescription");
                    if !p.exhausted() {
                        if let Some(key) = p.first_key() {
                            self.note(format!("unclaimed parameter `{api}.{key}`"));
                        }
                        return None;
                    }
                    return Some(vec![format!(
                        "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                        effects.join(", ")
                    )]);
                }
            }
            if let Some(wrapped) = self.wave29_top_wrap_line_condition(api, p, target, &effects) {
                return Some(wrapped);
            }
            if self.in_secret_remembered_player
                && p.peek("ConditionPlayerDefined") == Some("Remembered")
                && p.peek("ConditionPlayerContains") == Some("You")
            {
                p.take("ConditionPlayerDefined");
                p.take("ConditionPlayerContains");
                p.take("ConditionDescription");
                if !p.exhausted() {
                    if let Some(key) = p.first_key() {
                        self.note(format!("unclaimed parameter `{api}.{key}`"));
                    }
                    return None;
                }
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: Condition::YouAreRememberedPlayer, then: &[{}], otherwise: &[] }}",
                    effects.join(", ")
                )]);
            }
            if p.has("ConditionNotPresent")
                && let Some(cond) = self.wave11_object_matches_condition(p, target, true)
            {
                p.take("ConditionDescription");
                if !p.exhausted() {
                    if let Some(key) = p.first_key() {
                        self.note(format!("unclaimed parameter `{api}.{key}`"));
                    }
                    return None;
                }
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                    effects.join(", ")
                )]);
            }
            if p.has("ConditionPhases")
                && let Some(cond) = Self::take_main_phase_condition(p)
            {
                p.take("ConditionDescription");
                if !p.exhausted() {
                    if let Some(key) = p.first_key() {
                        self.note(format!("unclaimed parameter `{api}.{key}`"));
                    }
                    return None;
                }
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                    effects.join(", ")
                )]);
            }
            if let Some(key) = p.first_key() {
                self.note(format!("unclaimed parameter `{api}.{key}`"));
            }
            return None;
        }
        self.lane_filter_respell_condition(p, target);
        p.claim_label("ConditionDescription", "ConditionPresent");
        if let Some(cmp) = p.take("ConditionCompare") {
            if p.has("PresentCompare") {
                return self.deny("both `ConditionCompare$` and `PresentCompare$`".to_string());
            }
            p.entries.push(("PresentCompare".to_string(), cmp));
        }
        if self.on_a_spell
            && p.peek("ConditionDefined") == Some("Self")
            && p.peek("ConditionPresent") == Some("Card.wasCastFromGraveyard")
            && matches!(p.peek("PresentCompare"), None | Some("EQ1" | "GE1"))
            && !p.has("PresentPlayer")
            && !p.has("PresentZone")
            && !p.has("ConditionZone")
        {
            p.take("ConditionDefined");
            p.take("ConditionPresent");
            p.take("PresentCompare");
            if !p.exhausted() {
                if let Some(key) = p.first_key() {
                    self.note(format!("unclaimed parameter `{api}.{key}`"));
                }
                return None;
            }
            return Some(vec![format!(
                "Effect::IfCastFromGraveyard {{ effects: &[{}] }}",
                effects.join(", ")
            )]);
        }
        if !p.has("PresentZone")
            && p.peek("ConditionZone").is_some_and(|z| z != "Stack")
            && let Some(cz) = p.take("ConditionZone")
        {
            p.entries.push(("PresentZone".to_string(), cz));
        }
        let cond = if matches!(
            p.peek("ConditionPresent"),
            Some(
                "Card.Self+PromisedGift"
                    | "Card.PromisedGift"
                    | "Card.!PromisedGift"
                    | "Card.Self+!PromisedGift"
            )
        ) && matches!(p.peek("ConditionDefined"), None | Some("Self"))
            && matches!(p.peek("ConditionZone"), None | Some("Stack"))
            && !p.has("PresentPlayer")
            && !p.has("PresentZone")
        {
            let valid = p.take("ConditionPresent").expect("checked above");
            p.take("ConditionDefined");
            p.take("ConditionZone");
            let cmp = p.take("PresentCompare");
            let positive_present = !valid.contains('!');
            let positive = match cmp.as_deref() {
                None | Some("GE1" | "EQ1" | "GT0") => positive_present,
                Some("EQ0" | "LT1") => !positive_present,
                Some(other) => {
                    return self.deny(format!("promised-gift condition compared `{other}`"));
                }
            };
            if positive {
                "Condition::GiftWasPromised".to_string()
            } else {
                "Condition::Not(&Condition::GiftWasPromised)".to_string()
            }
        } else if matches!(
            p.peek("ConditionPresent"),
            Some(
                "Card.Self+CastSa Spell.Warp"
                    | "Card.CastSa Spell.Warp"
                    | "Card.!CastSa Spell.Warp"
                    | "Card.Self+!CastSa Spell.Warp"
            )
        ) && matches!(p.peek("ConditionDefined"), None | Some("Self"))
            && matches!(p.peek("ConditionZone"), None | Some("Stack"))
            && !p.has("PresentPlayer")
            && !p.has("PresentZone")
        {
            let valid = p.take("ConditionPresent").expect("checked above");
            p.take("ConditionDefined");
            p.take("ConditionZone");
            let cmp = p.take("PresentCompare");
            let positive_present = !valid.contains('!');
            let positive = match cmp.as_deref() {
                None | Some("GE1" | "EQ1" | "GT0") => positive_present,
                Some("EQ0" | "LT1") => !positive_present,
                Some(other) => {
                    return self.deny(format!("warp condition compared `{other}`"));
                }
            };
            if positive {
                "Condition::WarpCostPaid".to_string()
            } else {
                "Condition::Not(&Condition::WarpCostPaid)".to_string()
            }
        } else if matches!(
            p.peek("ConditionPresent"),
            Some(
                "Card.Self+CastSa Spell.Mayhem"
                    | "Card.CastSa Spell.Mayhem"
                    | "Card.!CastSa Spell.Mayhem"
                    | "Card.Self+!CastSa Spell.Mayhem"
            )
        ) && matches!(p.peek("ConditionDefined"), None | Some("Self"))
            && matches!(p.peek("ConditionZone"), None | Some("Stack"))
            && !p.has("PresentPlayer")
            && !p.has("PresentZone")
        {
            let valid = p.take("ConditionPresent").expect("checked above");
            p.take("ConditionDefined");
            p.take("ConditionZone");
            let cmp = match (p.take("PresentCompare"), p.take("ConditionCompare")) {
                (Some(_), Some(_)) => {
                    return self.deny("conflicting mayhem condition comparators".to_string());
                }
                (a, b) => a.or(b),
            };
            let positive_present = !valid.contains('!');
            let positive = match cmp.as_deref() {
                None | Some("GE1" | "EQ1" | "GT0") => positive_present,
                Some("EQ0" | "LT1") => !positive_present,
                Some(other) => {
                    return self.deny(format!("mayhem condition compared `{other}`"));
                }
            };
            if positive {
                "Condition::MayhemCostPaid".to_string()
            } else {
                "Condition::Not(&Condition::MayhemCostPaid)".to_string()
            }
        } else if matches!(p.peek("ConditionDefined"), None | Some("Self"))
            && !p.has("PresentPlayer")
            && !p.has("PresentZone")
            && matches!(
                p.peek("ConditionPresent"),
                Some(
                    "Card.Self+IsMonstrous"
                        | "Card.IsMonstrous"
                        | "Card.Self+!IsMonstrous"
                        | "Card.!IsMonstrous"
                        | "Card.Self+monstrous"
                        | "Card.monstrous"
                        | "Card.Self+!monstrous"
                        | "Card.!monstrous"
                        | "Card.Self+IsSuspected"
                        | "Card.IsSuspected"
                        | "Card.Self+!IsSuspected"
                        | "Card.!IsSuspected"
                        | "Card.Self+suspected"
                        | "Card.suspected"
                        | "Card.Self+!suspected"
                        | "Card.!suspected"
                        | "Card.Self+IsSolved"
                        | "Card.IsSolved"
                        | "Card.Self+!IsSolved"
                        | "Card.!IsSolved"
                        | "Card.Self+solved"
                        | "Card.solved"
                        | "Card.Self+!solved"
                        | "Card.!solved"
                )
            )
        {
            let valid = p.take("ConditionPresent").expect("checked above");
            p.take("ConditionDefined");
            let cmp = p.take("PresentCompare");
            let lower = valid.to_ascii_lowercase();
            let base = if lower.contains("monstrous") {
                "Condition::IsMonstrous"
            } else if lower.contains("solved") {
                "Condition::IsSolved"
            } else {
                "Condition::IsSuspected"
            };
            let positive_present = !valid.contains('!');
            let positive = match cmp.as_deref() {
                None | Some("GE1" | "EQ1" | "GT0") => positive_present,
                Some("EQ0" | "LT1") => !positive_present,
                Some(other) => {
                    return self.deny(format!("monstrous/suspected condition compared `{other}`"));
                }
            };
            if positive {
                base.to_string()
            } else {
                format!("Condition::Not(&{base})")
            }
        } else if p.peek("ConditionDefined") == Some("Self")
            && !p.has("PresentPlayer")
            && !p.has("PresentZone")
            && matches!(
                p.peek("ConditionPresent"),
                Some("Card.bargained" | "Card.!bargained" | "Card.prototyped" | "Card.!prototyped")
            )
        {
            let valid = p.take("ConditionPresent").expect("checked above");
            p.take("ConditionDefined");
            let cmp = p.take("PresentCompare");
            let (base, positive_present) = match valid.as_str() {
                "Card.bargained" => ("Condition::Bargained", true),
                "Card.!bargained" => ("Condition::Bargained", false),
                "Card.prototyped" => ("Condition::Prototyped", true),
                _ => ("Condition::Prototyped", false),
            };
            let positive = match cmp.as_deref() {
                None | Some("GE1" | "EQ1" | "GT0") => positive_present,
                Some("EQ0" | "LT1") => !positive_present,
                Some(other) => {
                    return self.deny(format!("bargained/prototyped condition compared `{other}`"));
                }
            };
            if positive {
                base.to_string()
            } else {
                format!("Condition::Not(&{base})")
            }
        } else if matches!(p.peek("ConditionDefined"), None | Some("Self"))
            && !p.has("PresentPlayer")
            && !p.has("PresentZone")
            && matches!(
                p.peek("ConditionPresent"),
                Some(
                    "Card.wasCastByYou"
                        | "Card.Self+wasCastByYou"
                        | "Card.wasCastByYou+Self"
                        | "Card.!wasCastByYou"
                        | "Card.Self+!wasCastByYou"
                        | "Card.wasCast"
                        | "Card.Self+wasCast"
                        | "Card.wasCast+Self"
                        | "Card.!wasCast"
                        | "Card.Self+!wasCast"
                )
            )
            && (p
                .peek("ConditionPresent")
                .is_some_and(|v| v.contains("wasCastByYou"))
                || (self.on_a_spell && p.has("ConditionPhases"))
                || self.oracle.to_ascii_lowercase().contains("if you cast"))
        {
            let valid = p.take("ConditionPresent").expect("checked above");
            p.take("ConditionDefined");
            let cmp = p.take("PresentCompare");
            let positive_present = !valid.contains('!');
            let positive = match cmp.as_deref() {
                None | Some("GE1" | "EQ1" | "GT0") => positive_present,
                Some("EQ0" | "LT1") => !positive_present,
                Some(other) => {
                    return self.deny(format!("wasCast condition compared `{other}`"));
                }
            };
            let cast_cond = if positive {
                "Condition::SourceWasCastByYou".to_string()
            } else {
                "Condition::Not(&Condition::SourceWasCastByYou)".to_string()
            };
            if p.has("ConditionPhases") {
                let mut clauses = vec![cast_cond];
                Self::push_main_phase_clauses(p, &mut clauses)?;
                format!("Condition::All(&[{}])", clauses.join(", "))
            } else {
                cast_cond
            }
        } else if let Some(paid) = self.lane_filter_paid_condition(p) {
            paid
        } else if let super::wave17a::SelfCastCond::Matched(cast_cond) =
            self.wave17a_self_cast_condition(p)
        {
            cast_cond?
        } else if let Some(obj_cond) = self.wave11_object_matches_condition(p, target, false) {
            obj_cond
        } else {
            let valid = p.take("ConditionPresent").expect("checked above");
            if !p.has("ConditionDefined")
                && !p.has("PresentPlayer")
                && matches!(p.peek("PresentZone"), None | Some("Battlefield"))
                && Self::is_your_commander_present(&valid)
            {
                let cmp = p.take("PresentCompare");
                p.take("PresentZone");
                match cmp.as_deref() {
                    None | Some("GE1") => "Condition::ControlYourCommander".to_string(),
                    Some("EQ0") => "Condition::Not(&Condition::ControlYourCommander)".to_string(),
                    Some(other) => {
                        return self.deny(format!("commander presence compared `{other}`"));
                    }
                }
            } else if !p.has("ConditionDefined")
                && !p.has("PresentPlayer")
                && matches!(p.peek("PresentZone"), None | Some("Battlefield"))
                && matches!(
                    valid.as_str(),
                    "Creature.YouCtrl+modified"
                        | "Creature.modified+YouCtrl"
                        | "Card.YouCtrl+modified"
                        | "Card.modified+YouCtrl"
                        | "Creature.YouCtrl+isModified"
                        | "Creature.isModified+YouCtrl"
                )
            {
                let cmp = p.take("PresentCompare");
                p.take("PresentZone");
                match cmp.as_deref() {
                    None | Some("GE1" | "GT0") => {
                        "Condition::ControlCount(&Filter::YOUR_MODIFIED_CREATURE, 1)".to_string()
                    }
                    Some("EQ0" | "LT1") => {
                        "Condition::Not(&Condition::ControlCount(&Filter::YOUR_MODIFIED_CREATURE, 1))"
                            .to_string()
                    }
                    Some(other) => {
                        p.entries.push(("PresentCompare".to_string(), other.to_string()));
                        self.present_clause(p, &valid)?
                    }
                }
            } else if let Some(worn) = self.lane_faults_wears_something(p, &valid) {
                worn
            } else {
                self.present_clause(p, &valid)?
            }
        };
        let cond = self.wave28b_combine_present_and_svar_cond(p, cond)?;
        if !p.exhausted() {
            if let Some(key) = p.first_key() {
                self.note(format!("unclaimed parameter `{api}.{key}`"));
            }
            return None;
        }
        Some(vec![format!(
            "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
            effects.join(", ")
        )])
    }

    fn take_main_phase_condition(p: &mut Params) -> Option<String> {
        let mut clauses = Vec::new();
        Self::push_main_phase_clauses(p, &mut clauses)?;
        Some(format!("Condition::All(&[{}])", clauses.join(", ")))
    }

    pub(super) fn push_main_phase_clauses(p: &mut Params, clauses: &mut Vec<String>) -> Option<()> {
        let phases = p.take("ConditionPhases")?;
        let normalized: Vec<&str> = phases
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        match p.take("ConditionPlayerTurn").as_deref() {
            None => {}
            Some("True") => clauses.push("Condition::YourTurn".to_string()),
            Some(_) => return None,
        }
        match normalized.as_slice() {
            ["Main1", "Main2"] | ["Main2", "Main1"] => {
                clauses.push("Condition::Not(&Condition::BeforeStep(StepKind::FirstMain))".into());
                clauses.push("Condition::BeforeStep(StepKind::End)".into());
                clauses.push("Condition::Not(&Condition::DuringCombat)".into());
            }
            ["Main1"] => {
                clauses.push("Condition::Not(&Condition::BeforeStep(StepKind::FirstMain))".into());
                clauses.push("Condition::BeforeStep(StepKind::CombatBegin)".into());
            }
            ["Main2"] => {
                clauses.push("Condition::Not(&Condition::BeforeStep(StepKind::CombatEnd))".into());
                clauses.push("Condition::BeforeStep(StepKind::End)".into());
                clauses.push("Condition::Not(&Condition::DuringCombat)".into());
            }
            _ => return None,
        }
        Some(())
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn resolve_target_spec(
        &mut self,
        api: &str,
        p: &mut Params,
        valid: &str,
        chain: &Chain,
        graveyard_description: Option<&str>,
    ) -> Option<String> {
        // A card in a graveyard is a different kind of target from a
        // permanent (CR 115.1 names both, and they are chosen from
        // different zones), so the zone the line moves *from* decides
        // the spec before the valid-string is read.
        let change_zone_targets_player = api == "ChangeZone"
            && p.peek("Origin") == Some("Graveyard")
            && matches!(valid, "Player" | "Opponent" | "Player.Opponent")
            && p.peek("Hidden") == Some("True")
            && (p.has("DefinedPlayer") || Self::wave30d_targeted_graveyard_player_choice(p));
        let spec = if (api == "ChangeZone"
            && p.peek("Origin") == Some("Graveyard")
            && !change_zone_targets_player)
            || (matches!(
                api,
                "Clone" | "CopyPermanent" | "TargetOnly" | "Play" | "Branch" | "Assimilate"
            ) && p.peek("TgtZone") == Some("Graveyard"))
            || (api == "Pump"
                && p.peek("TgtZone") == Some("Graveyard")
                && p.peek("PumpZone") == Some("Graveyard")
                && p.peek("KW")
                    .is_some_and(|kw| Self::wave16b_graveyard_grant_modifier(kw, false).is_some()))
        {
            match p.take("TgtZone").as_deref() {
                None | Some("Graveyard") => {}
                Some(zone) => return self.deny(format!("a target in `TgtZone$ {zone}`")),
            }
            let defined_ctrl = p.take("TargetsWithDefinedController");
            self.graveyard_target(valid, defined_ctrl.as_deref(), graveyard_description)
        } else {
            // "Target spell or permanent" (the Laces): the stack is a
            // zone a target may be chosen in only where the line says
            // so. The battlefield alone is what every target already
            // is.
            match p.take("TgtZone").as_deref() {
                None | Some("Battlefield") => {
                    if api == "Counter"
                        && valid == "Card.OppCtrl"
                        && p.peek("TargetType") == Some("Spell,Activated,Triggered")
                        && p.peek("TargetValidTargeting")
                            == Some("Land.YouCtrl+inRealZoneBattlefield")
                    {
                        p.take("TargetValidTargeting");
                        let name = self.body.filter_static(
                            "TARGET",
                            "Filter::And(&[Filter::ControlledByOpponent, Filter::TargetsYouControl(&Filter::LAND)])",
                        );
                        Some(format!("TargetSpec::SpellOrAbility(&{name})"))
                    } else if api == "Counter" && p.has("TargetValidTargeting") {
                        self.wave29d_counter_target_valid_targeting(valid, p)
                    } else if api == "Counter" {
                        self.counter_or_stack_target(valid, p.peek("TargetType"), true)
                    } else if api == "CopySpellAbility"
                        && !p.has("TargetType")
                        && !p.has("Defined")
                        && let Some(spell) = self.lane_filter_copied_spell(valid)
                    {
                        p.entries
                            .push(("TargetType".to_string(), "Spell".to_string()));
                        Some(spell)
                    } else if matches!(api, "CopySpellAbility" | "ControlSpell") {
                        self.counter_or_stack_target(valid, p.peek("TargetType"), false)
                    } else if api == "ChangeTargets" {
                        self.change_targets_target(valid, p.peek("TargetType"))
                    } else if api == "ExchangeControl"
                        && chain.target.is_some()
                        && p.peek("TargetsWithSharedCardType") == Some("ParentTarget")
                        && p.has("TargetsWithSharedTypes")
                        && p.peek("TargetUnique") == Some("True")
                    {
                        self.exchange_shared_type_target(valid, p)
                    } else if Self::lane_related_partner_words(p, chain).is_some() {
                        self.lane_related_partner(valid, p, chain)
                    } else if chain.target.is_some()
                        && let Some(spec) = self.lane_filter_second_target(api, valid, p, chain)
                    {
                        Some(spec)
                    } else if chain.target.is_some()
                        && (chain.target_unique
                            || matches!(api, "Fight" | "DealDamage" | "Clone" | "Tap" | "Untap"))
                        && p.peek("TargetUnique") == Some("True")
                        && api != "Counter"
                    {
                        // Reference names the immediately preceding target.
                        // Leave the third group's uniqueness for the slot
                        // reader so it also excludes the first group.
                        if chain.second_target.is_none() {
                            p.take("TargetUnique");
                        }
                        let expr = self.filter_expr(valid)?;
                        let another =
                            format!("Filter::And(&[{expr}, Filter::Not(&Filter::Reference)])");
                        let name = self.body.filter_static("TARGET", &another);
                        Some(format!("TargetSpec::Object(&{name})"))
                    } else if p.peek("TargetsWithDefinedController")
                        == Some("TriggeredDefendingPlayer")
                        && matches!(
                            self.trigger_mode.as_deref(),
                            Some("Attacks" | "AttackerBlocked" | "AttackerUnblocked")
                        )
                    {
                        p.take("TargetsWithDefinedController");
                        let expr = self.filter_expr(valid)?;
                        let full = if expr == "Filter::Any" {
                            "Filter::ControlledByDefendingPlayer".to_string()
                        } else {
                            format!("Filter::And(&[{expr}, Filter::ControlledByDefendingPlayer])")
                        };
                        let name = self.body.filter_static("TARGET", &full);
                        Some(format!("TargetSpec::Object(&{name})"))
                    } else if p.has("TargetsWithDefinedController") {
                        self.wave29_top_defined_controller_target(valid, p)
                    } else if p.has("EachExistingCounter")
                        && let Some(spec) = self.mixed_player_object_target(valid)
                    {
                        Some(spec)
                    } else {
                        self.target_spec(valid, api)
                    }
                }
                Some("Stack") => {
                    if api == "Counter" && p.has("TargetValidTargeting") {
                        self.wave29d_counter_target_valid_targeting(valid, p)
                    } else {
                        self.counter_or_stack_target(valid, p.peek("TargetType"), true)
                    }
                }
                Some("Stack,Battlefield" | "Battlefield,Stack") => {
                    if api == "ChangeZone"
                        && valid.contains("inZoneStack")
                        && !valid.split(',').any(|a| a.trim() == "Card.inZoneStack")
                    {
                        return self.deny(format!("restricted stack/battlefield target `{valid}`"));
                    }
                    self.spell_or_permanent_target(valid)
                }
                Some("Battlefield,Graveyard" | "Graveyard,Battlefield")
                    if matches!(api, "Clone" | "CopyPermanent") =>
                {
                    self.lane_effects_permanent_or_graveyard_card(valid)
                }
                Some("Battlefield,Exile") => self.permanent_or_suspended_target(valid),
                Some(zone) => return self.deny(format!("a target in `TgtZone$ {zone}`")),
            }
        };
        let Some(spec) = spec else {
            return self.deny(format!("target `{valid}`"));
        };
        Some(spec)
    }

    pub(super) fn counter_or_stack_target(
        &mut self,
        valid: &str,
        target_type: Option<&str>,
        allow_bare_spell: bool,
    ) -> Option<String> {
        if let Some(target) = target_type.and_then(|kinds| self.stack_target_of_kinds(valid, kinds))
        {
            return Some(target);
        }
        let any_source = matches!(valid, "Card" | "Card,Emblem" | "Emblem,Card");
        let Some(raw) = target_type else {
            return if allow_bare_spell {
                self.target_spec(valid, "Counter")
            } else {
                None
            };
        };
        // `Spell`, `Activated`, `Triggered`, each optionally qualified by one
        // shared controller atom (`Spell.YouDontCtrl,Activated.YouDontCtrl`).
        let (mut spell, mut activated, mut triggered) = (false, false, false);
        let mut qualifier: Option<Option<&str>> = None;
        for part in raw.split(',').map(str::trim) {
            let (kind, qual) = match part.split_once('.') {
                Some((k, q)) => (k, Some(q)),
                None => (part, None),
            };
            let seen = match kind {
                "Spell" => &mut spell,
                "Activated" => &mut activated,
                "Triggered" => &mut triggered,
                _ => return None,
            };
            if *seen || qualifier.is_some_and(|q| q != qual) {
                return None;
            }
            *seen = true;
            qualifier = Some(qual);
        }
        let qualifier = qualifier.flatten();
        let ctrl = match qualifier {
            None => None,
            Some("YouCtrl") => Some("&Filter::ControlledByYou".to_string()),
            Some("OppCtrl") => Some("&Filter::ControlledByOpponent".to_string()),
            // "You don't control" is not "an opponent controls" (CR 102.3):
            // keep the negation the card prints.
            Some("YouDontCtrl") => {
                let expr = self.filter_expr("Card.YouDontCtrl")?;
                Some(format!("&{}", self.body.filter_static("TARGET", &expr)))
            }
            Some(_) => return None,
        };
        match (spell, activated, triggered) {
            (true, false, false) => match ctrl {
                None => self.target_spec(valid, "Counter"),
                Some(c) if any_source => Some(format!("TargetSpec::Spell({c})")),
                Some(_) => None,
            },
            (false, true, false) if ctrl.is_none() => self.activated_ability_target(valid),
            (false, true, true) if any_source => Some(format!(
                "TargetSpec::AbilityOnStack({})",
                ctrl.as_deref().unwrap_or("&Filter::Any")
            )),
            (true, true, true) if any_source => Some(format!(
                "TargetSpec::SpellOrAbility({})",
                ctrl.as_deref().unwrap_or("&Filter::Any")
            )),
            (false, _, _) => self.lane_mixed2_ability_target(valid, ctrl, activated, triggered),
            _ => None,
        }
    }

    /// Register a fresh target declaration without merging independent instances.
    #[allow(clippy::too_many_lines)]
    pub(super) fn chain_target(
        &mut self,
        api: &str,
        p: &mut Params,
        valid: &str,
        chain: &mut Chain,
        graveyard_description: Option<&str>,
    ) -> Option<()> {
        let has_target_unique = p.peek("TargetUnique").is_some();
        // A target is chosen before resolution, even if its effect follows
        // an instruction that chooses a number during resolution.
        let saved = std::mem::take(&mut self.has_resolution_chosen_number);
        let spec = self.resolve_target_spec(api, p, valid, chain, graveyard_description);
        self.has_resolution_chosen_number = saved;
        let mut spec = spec?;
        if chain.target.is_some() {
            // A fresh ValidTgts declares another target instance even
            // when its restriction is identical. Never alias it to the
            // earlier list.
            if self.wave27c_chain_extra_target(api, p, valid, &spec, chain)?
                || self.wave28_effects_chain_extra_target(api, p, valid, &spec, chain)
            {
                return Some(());
            }
            if chain.second_target.is_some() {
                return self.deny("unsupported independent target in one chain".to_string());
            }
            let is_obj_spec = spec.starts_with("TargetSpec::Object(");
            let single_object_first = chain
                .target
                .as_deref()
                .is_some_and(|t| t.starts_with("TargetSpec::Object("))
                && chain.target_up_to.is_none()
                && chain.target_exact.is_none()
                && !chain.target_is_x
                && !chain.target_up_to_x
                && !chain.has_times_kicked_target()
                && chain.target_constraint.is_none();
            let no_riders = |p: &Params| {
                ["UnlessCost", "ReplaceDyingDefined", "AtEOT"]
                    .iter()
                    .all(|key| p.peek(key).is_none())
            };
            let allowed = match api {
                "Pump" => {
                    is_obj_spec
                        && !self.later_line_targets(p.peek("SubAbility"))
                        && p.peek("Defined").is_none_or(|v| v == "Targeted")
                        && no_riders(p)
                        && ["NumAtt", "NumDef"]
                            .iter()
                            .all(|key| p.peek(key).is_none_or(|value| value.parse::<i16>().is_ok()))
                }
                "Fight" => {
                    let fight_first_ok = single_object_first
                        || (chain
                            .target
                            .as_deref()
                            .is_some_and(|t| t.starts_with("TargetSpec::Object("))
                            && chain.target_exact.is_none()
                            && chain.target_range.is_none()
                            && !chain.target_is_x
                            && !chain.target_up_to_x
                            && chain.target_constraint.is_none()
                            && chain.target_up_to == Some(1));
                    is_obj_spec
                        && fight_first_ok
                        && p.peek("Defined") == Some("ParentTarget")
                        && (no_riders(p)
                            || (p.peek("UnlessCost").is_none()
                                && p.peek("AtEOT").is_none()
                                && p.peek("ReplaceDyingDefined") == Some("ThisTargetedCard")))
                }
                "DealDamage" if p.has(super::lane_values::BITES_FIRST) => {
                    is_obj_spec && single_object_first
                }
                "DealDamage" if p.peek("DamageSource") == Some("ParentTarget") => {
                    ((is_obj_spec || spec == "TargetSpec::CreatureOrPlaneswalker")
                        && single_object_first
                        && p.peek("Defined").is_none()
                        && no_riders(p))
                        || Self::wave29b_second_target_bite_allowed(p, single_object_first)
                }
                "MoveCounter" => {
                    is_obj_spec
                        && single_object_first
                        && p.peek("Source") == Some("ParentTarget")
                        && (!has_target_unique || p.peek("TargetUnique") == Some("True"))
                        && no_riders(p)
                }
                "TargetOnly" => {
                    chain.effects.is_empty()
                        && !has_target_unique
                        && no_riders(p)
                        && self.can_two_target_only(p.peek("SubAbility"), chain, &spec)
                }
                "Tap" | "Untap" => {
                    is_obj_spec
                        && !self.later_line_targets(p.peek("SubAbility"))
                        && p.peek("Defined").is_none_or(|v| v == "Targeted")
                        && no_riders(p)
                }
                "Clone" => {
                    let clone_first_ok = chain
                        .target
                        .as_deref()
                        .is_some_and(|t| t.starts_with("TargetSpec::Object("))
                        && chain.target_exact.is_none()
                        && chain.target_range.is_none()
                        && !chain.target_is_x
                        && chain.target_constraint.is_none()
                        && chain.target_up_to.is_none_or(|n| n == 1);
                    is_obj_spec
                        && no_riders(p)
                        && (clone_first_ok && p.peek("CloneTarget") == Some("ParentTarget")
                            || chain.effects.is_empty()
                                && chain.target_up_to.is_none()
                                && chain.target_exact.is_none()
                                && chain.target_range.is_none()
                                && !chain.target_is_x
                                && chain.target_constraint.is_none()
                                && Self::values_second_becomes_first(
                                    p.peek("CloneTarget"),
                                    p.peek("Defined"),
                                    chain.target.as_deref(),
                                    p.peek("Duration") == Some("UntilYourNextTurn"),
                                )
                                .is_some())
                }
                "ExchangeControl" => {
                    is_obj_spec
                        && single_object_first
                        && chain.effects.is_empty()
                        && p.peek("Defined") == Some("ParentTarget")
                        && !p.has("TargetUnique")
                        && no_riders(p)
                }
                "Destroy" => {
                    is_obj_spec
                        && !chain.effects.is_empty()
                        && chain.effects.iter().all(|e| {
                            e.starts_with("Effect::destroy")
                                || e == "Effect::TapTarget"
                                || e == "Effect::UntapTarget"
                                || e.starts_with("Effect::AddCounter")
                                || e.starts_with("Effect::DealDamage")
                                || e.starts_with("Effect::bounce(")
                                || e.starts_with("Effect::exile(")
                        })
                        && !self.later_line_targets(p.peek("SubAbility"))
                        && p.peek("Defined").is_none_or(|v| v == "Targeted")
                        && no_riders(p)
                }
                "Attach" => {
                    is_obj_spec
                        && !self.later_line_targets(p.peek("SubAbility"))
                        && no_riders(p)
                        && ((chain
                            .target
                            .as_deref()
                            .is_some_and(|t| t.starts_with("TargetSpec::Object("))
                            && Self::prior_chain_preserves_first_target_on_battlefield(chain)
                            && ((p.peek("Object") == Some("ParentTarget")
                                && p.peek("Defined").is_none())
                                || (single_object_first
                                    && p.peek("Defined") == Some("ParentTarget")
                                    && p.peek("Object") == Some("Targeted"))))
                            || (!self.on_a_spell
                                && matches!(p.peek("Object"), None | Some("Self"))
                                && p.peek("Defined").is_none()))
                }
                _ => false,
            } || self.wave26c_general_second_target_allowed(api, p, chain, &spec)
                || self.wave28_effects_second_target_allowed(api, p, chain, &spec);
            if !allowed {
                return self.deny("unsupported independent target in one chain".to_string());
            }
            let allow_multi = Self::wave26c_second_target_multi_ok(api, p);
            let bounds = self.wave28a_parse_target_bounds(
                api,
                p,
                valid,
                &spec,
                super::wave28a::BoundsPolicy {
                    allow_multi,
                    allow_up_to_one: true,
                    allow_exact_num: allow_multi
                        && !matches!(
                            spec.as_str(),
                            "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent"
                        ),
                    x: super::wave28a::XBoundsPolicy::None,
                },
            );
            chain.second_target_up_to = bounds.up_to;
            chain.second_target_range = bounds.range.or_else(|| bounds.exact.map(|n| (n, n)));
            if let Some((most, counted)) = self.counted_target_bounds(
                p,
                &spec,
                super::target_count::CountPolicy {
                    many: allow_multi,
                    up_to_one: true,
                },
            ) {
                chain.second_target_up_to = Some(most);
                chain.second_target_constraint = Some(counted);
            }
            if (matches!(api, "MoveCounter" | "EachDamage") || spec == "TargetSpec::AnyTarget")
                && p.peek("TargetUnique") == Some("True")
                && chain.second_target_constraint.is_none()
            {
                p.take("TargetUnique");
                chain.second_target_constraint =
                    Some("TargetConstraint::DistinctFromPriorTargetGroups");
            }
            chain.second_target = Some(spec);
        } else {
            let sub_has_valid_tgts = p
                .peek("SubAbility")
                .and_then(|sub| self.svars.get(sub.trim()))
                .and_then(|body| Params::parse(body))
                .is_some_and(|(_, child)| {
                    child.has("ValidTgts") && child.peek("TargetUnique") == Some("True")
                });
            let mut single_slot_target_unique = false;
            if p.peek("TargetUnique") == Some("True") && sub_has_valid_tgts {
                p.take("TargetUnique");
                chain.target_unique = true;
            } else if api == "TargetOnly" && p.peek("TargetUnique") == Some("True") {
                single_slot_target_unique = true;
            }
            if !self.try_kicked_target_count(api, p, valid, &spec, chain)? {
                let target_only_multi_safe = api == "TargetOnly"
                    && p.peek("SubAbility").is_none_or(|sub_name| {
                        self.svars
                            .get(sub_name.trim())
                            .and_then(|body| Params::parse(body))
                            .is_some_and(|(sub_api, sp)| {
                                matches!(
                                    sub_api.as_str(),
                                    "Destroy"
                                        | "Tap"
                                        | "Untap"
                                        | "Pump"
                                        | "PutCounter"
                                        | "Detain"
                                        | "Goad"
                                        | "Phases"
                                        | "Animate"
                                ) || (sub_api == "DelayedTrigger"
                                    && matches!(
                                        sp.peek("RememberObjects"),
                                        Some("Targeted" | "ParentTarget" | "TargetedCard")
                                    ))
                                    || (sub_api == "DealDamage"
                                        && !sp.has("DividedAsYouChoose")
                                        && sp.peek("DamageSource").is_none())
                                    || (sub_api == "Attach"
                                        && sp.peek("Object") == Some("ParentTarget"))
                                    || (sub_api == "ChangeZone"
                                        && (matches!(
                                            (sp.peek("Origin"), sp.peek("Destination")),
                                            (
                                                Some("Battlefield" | "Graveyard" | "Stack"),
                                                Some("Hand" | "Exile")
                                            ) | (Some("Graveyard"), Some("Battlefield"))
                                        ) || (sp.peek("Origin") == Some("Graveyard")
                                            && sp.peek("Destination") == Some("Library")
                                            && !sp.has("Shuffle")
                                            && matches!(
                                                sp.peek("LibraryPosition"),
                                                None | Some("0" | "-1")
                                            ))
                                            || (matches!(
                                                sp.peek("Origin"),
                                                Some("Battlefield" | "Graveyard")
                                            ) && sp.peek("Destination") == Some("Library")
                                                && sp.peek("Shuffle") == Some("True"))))
                                    || (sub_api == "EachDamage"
                                        && sp.peek("DefinedDamagers") == Some("ParentTarget")
                                        && sp.has("ValidTgts")
                                        && sp.peek("NumDmg").is_some()
                                        && ["UnlessCost", "ReplaceDyingDefined", "AtEOT"]
                                            .iter()
                                            .all(|k| sp.peek(k).is_none()))
                                    || Self::can_target_only_group_followup(&sub_api, &sp)
                                    || self.wave30b_target_only_multi_safe(&sub_api, &sp)
                            })
                    });
                let multi_target_ok = matches!(
                    api,
                    "Destroy"
                        | "Tap"
                        | "Untap"
                        | "Pump"
                        | "PutCounter"
                        | "CopyPermanent"
                        | "Phases"
                        | "Goad"
                        | "Detain"
                        | "Animate"
                        | "SwitchBlock"
                        | "BecomesBlocked"
                        | "Assimilate"
                        | "ChangeCombatants"
                        | "Airbend"
                ) || api == "MultiplyCounter"
                    || Self::lane_targets_counters_several(api, p)
                    || (api == "Protection"
                        && !p.has("Choices")
                        && p.peek("Gains") != Some("Choice"))
                    || (api == "MoveCounter"
                        && p.peek("TargetMin") == Some("2")
                        && p.peek("TargetMax") == Some("2"))
                    || target_only_multi_safe
                    || (api == "GainControl"
                        && p.peek("NewController").is_none_or(|v| v == "You")
                        && !p.has("Defined")
                        && !p.has("AllValid"))
                    || (api == "DealDamage"
                        && !p.has("DividedAsYouChoose")
                        && p.peek("DamageSource").is_none())
                    || (api == "SetState"
                        && matches!(
                            p.peek("Mode"),
                            Some("TurnFaceUp" | "TurnFaceDown" | "Transform" | "Flip")
                        ))
                    || (api == "Attach"
                        && !p.has("Choices")
                        && !p.has("Move")
                        && p.peek("Object") == Some("Targeted")
                        && p.peek("Defined")
                            .is_some_and(|d| d == "Self" || self.is_event_object_defined(d))
                        && p.peek("Optional").is_none_or(|o| o == "False"))
                    || (api == "Effect" && p.peek("RememberObjects") == Some("Targeted"))
                    || (api == "RepeatEach" && p.peek("DefinedCards") == Some("Targeted"))
                    || (api == "ChangeZone"
                        && (matches!(
                            (p.peek("Origin"), p.peek("Destination")),
                            (
                                Some(
                                    "Battlefield"
                                        | "Graveyard"
                                        | "Stack"
                                        | "Battlefield,Stack"
                                        | "Stack,Battlefield"
                                ),
                                Some("Hand" | "Exile")
                            ) | (Some("Graveyard"), Some("Battlefield"))
                        ) || (matches!(p.peek("Origin"), Some("Battlefield" | "Graveyard"))
                            && p.peek("Destination") == Some("Library")
                            && p.peek("Shuffle") == Some("True"))
                            || (p.peek("Origin") == Some("Battlefield")
                                && p.peek("Destination") == Some("Library")
                                && !p.has("DestinationAlternative")
                                && p.peek("LibraryPosition")
                                    .is_none_or(|pos| pos == "-1" || !pos.starts_with('-')))
                            || (p.peek("Origin") == Some("Graveyard")
                                && p.peek("Destination") == Some("Library")
                                && !p.has("Shuffle")
                                && matches!(p.peek("LibraryPosition"), None | Some("0" | "-1")))));
                let up_to_one_ok = multi_target_ok
                    || matches!(
                        api,
                        "Fight"
                            | "Attach"
                            | "MustBlock"
                            | "Effect"
                            | "Connive"
                            | "Explore"
                            | "SetLife"
                            | "TargetOnly"
                            | "GainControl"
                            | "Counter"
                            | "LoseLife"
                            | "GainLife"
                            | "Draw"
                            | "Mill"
                            | "Discard"
                            | "RemoveCounter"
                            | "MoveCounter"
                            | "Regenerate"
                            | "PreventDamage"
                            | "Play"
                            | "Branch"
                            | "Clone"
                    )
                    || (api == "AlterAttribute" && p.peek("Attributes") == Some("Suspected"))
                    || (api == "DealDamage" && !p.has("DividedAsYouChoose"))
                    || (api == "Token" && (p.has("AttachedTo") || p.has("AttachedToPlayer")))
                    || (api == "DelayedTrigger"
                        && p.peek("RememberObjects").is_some_and(|r| {
                            matches!(r, "Targeted" | "ParentTarget" | "TargetedCard")
                        }))
                    || (api == "ChangeZoneAll"
                        && p.peek("Origin") == Some("Graveyard")
                        && p.peek("ChangeType") == Some("Card")
                        && (p.peek("Destination") == Some("Exile")
                            || (p.peek("Destination") == Some("Library")
                                && p.peek("LibraryPosition") == Some("-1")
                                && p.peek("RandomOrder") == Some("True")
                                && !p.has("Shuffle"))))
                    || (api == "ChangeZone"
                        && matches!(
                            (p.peek("Origin"), p.peek("Destination")),
                            (
                                Some(
                                    "Battlefield"
                                        | "Graveyard"
                                        | "Stack"
                                        | "Battlefield,Stack"
                                        | "Stack,Battlefield"
                                ),
                                Some("Library")
                            ) | (
                                Some("Exile"),
                                Some("Battlefield" | "Hand" | "Graveyard" | "Library")
                            ) | (Some("Battlefield"), Some("Graveyard"))
                        ));
                if multi_target_ok
                    && p.peek("TargetsForEachPlayer") == Some("True")
                    && p.peek("TargetMin") == Some("0")
                    && spec.starts_with("TargetSpec::Object(")
                    && p.peek("TargetMax")
                        .map(|v| self.svars.get(v.trim()).map_or(v.trim(), |s| s.trim()))
                        == Some("PlayerCountOpponents$Amount")
                    && let Some(stripped) = Self::strip_opp_ctrl_from_valid(valid)
                {
                    let expr = self.filter_expr(&stripped)?;
                    let filter_name = self.body.filter_static("TARGET", &expr);
                    p.take("TargetsForEachPlayer");
                    p.take("TargetMin");
                    p.take("TargetMax");
                    spec = format!("TargetSpec::ObjectOfEachOpponent(&{filter_name})");
                    // A missing candidate skips that opponent. It does not
                    // make the other opponents' targets optional (CR 603.3d).
                    if self.rule_sentence().is_some_and(|text| {
                        text.contains("for each opponent, destroy target ")
                            || text.contains("for each opponent, goad target ")
                    }) {
                        chain.target_range = Some((1, u8::MAX));
                    } else {
                        chain.target_up_to = Some(u8::MAX);
                    }
                } else if (multi_target_ok
                    && p.peek("TargetsForEachPlayer") == Some("True")
                    && self.try_one_per_player_target(p, valid, &mut spec, chain)?)
                    || self.lane_related_targets(api, p, (valid, &spec), multi_target_ok, chain)?
                {
                } else if api == "ExchangeControl"
                    && chain.effects.is_empty()
                    && chain.third_target.is_none()
                    && p.peek("TargetMin") == Some("2")
                    && p.peek("TargetMax") == Some("2")
                    && !p.has("SubAbility")
                    && matches!(p.peek("TargetUnique"), None | Some("True"))
                {
                    if self
                        .body
                        .abilities
                        .iter()
                        .any(|ability| ability.starts_with("AbilityDef::splice"))
                    {
                        return self.deny("a spliced exchange with two targets".to_string());
                    }
                    if p.peek("TargetUnique") == Some("True") {
                        p.take("TargetUnique");
                    }
                    if Self::two_distinct_object_targets(p, &spec, chain) {
                        return Some(());
                    }
                    return None;
                } else if api == "Fight" && Self::two_distinct_object_targets(p, &spec, chain) {
                    self.lane_related_rivals(valid, p, chain)?;
                    return Some(());
                } else if self.several_target_players(p, &spec, chain) {
                } else {
                    let allow_x = (self.has_x
                        || (self.is_etb_self_trigger && self.has_x_mana_cost && !self.in_delayed))
                        && multi_target_ok;
                    let allow_up_to_x = allow_x
                        || (self.has_x
                            && (api == "PutCounter"
                                || (api == "RepeatEach"
                                    && p.peek("DefinedCards") == Some("Targeted"))
                                || (api == "ChangeZone"
                                    && p.peek("Origin") == Some("Graveyard")
                                    && matches!(p.peek("Destination"), Some("Hand" | "Exile")))));
                    let bounds = self.wave28a_parse_target_bounds(
                        api,
                        p,
                        valid,
                        &spec,
                        super::wave28a::BoundsPolicy {
                            allow_multi: multi_target_ok,
                            allow_up_to_one: up_to_one_ok,
                            allow_exact_num: multi_target_ok
                                || (self.on_a_spell
                                    && api == "DealDamage"
                                    && p.peek("DamageSource").is_none()),
                            x: super::wave28a::XBoundsPolicy::from_flags(allow_x, allow_up_to_x),
                        },
                    );
                    chain.target_is_x = bounds.is_x;
                    chain.target_up_to_x = bounds.up_to_x;
                    chain.target_up_to = bounds.up_to;
                    chain.target_exact = bounds.exact;
                    chain.target_range = bounds.range;
                    if let Some((most, counted)) = self.counted_target_bounds(
                        p,
                        &spec,
                        super::target_count::CountPolicy {
                            many: multi_target_ok,
                            up_to_one: up_to_one_ok,
                        },
                    ) {
                        chain.target_up_to = Some(most);
                        chain.target_constraint = Some(counted);
                    }
                }
                if single_slot_target_unique
                    && target_only_multi_safe
                    && (chain.target_up_to.is_some_and(|m| m > 1)
                        || chain.target_exact.is_some_and(|n| n > 1)
                        || chain.target_range.is_some()
                        || chain.target_is_x)
                {
                    p.take("TargetUnique");
                }
            }
            match p.take("TargetsWithSameController").as_deref() {
                None | Some("False") => {
                    let multi = chain.target_up_to.is_some_and(|m| m > 1)
                        || chain.target_exact.is_some_and(|n| n > 1)
                        || chain.target_range.is_some()
                        || chain.target_is_x
                        || chain.target_up_to_x;
                    if chain.target_constraint.is_none()
                        && multi
                        && spec.starts_with("TargetSpec::CardInGraveyard(")
                        && (spec.contains("PlayerRel::Opponent")
                            || spec.contains("PlayerRel::EachOpponent"))
                        && self
                            .oracle
                            .to_ascii_lowercase()
                            .contains("an opponent's graveyard")
                    {
                        chain.target_constraint = Some("TargetConstraint::SameController");
                    }
                }
                Some("True") => {
                    if chain.target_constraint.is_some() {
                        return self.deny(
                            "conflicting `TargetsWithSameController$` and `TargetsForEachPlayer$`"
                                .to_string(),
                        );
                    }
                    let multi = chain.target_up_to.is_some_and(|m| m > 1)
                        || chain.target_exact.is_some_and(|n| n > 1)
                        || chain.target_range.is_some()
                        || chain.target_is_x
                        || chain.target_up_to_x
                        || chain.has_times_kicked_target();
                    // Reuse `apply_same_controller_target_req`'s exact object-only
                    // and multi-target validation.
                    self.apply_same_controller_target_req("TargetReq", &spec, multi)?;
                    chain.target_constraint = Some("TargetConstraint::SameController");
                }
                Some(other) => {
                    return self.deny(format!("`TargetsWithSameController$ {other}`"));
                }
            }
            match p.take("TargetsWithDifferentCMC").as_deref() {
                None | Some("False") => {}
                Some("True") => {
                    let multi = chain.target_up_to.is_some_and(|m| m > 1)
                        || chain.target_exact.is_some_and(|n| n > 1)
                        || chain.target_range.is_some()
                        || chain.target_is_x
                        || chain.target_up_to_x
                        || chain.has_times_kicked_target();
                    let is_card_or_obj = spec.starts_with("TargetSpec::Object(")
                        || spec.starts_with("TargetSpec::CardInGraveyard(");
                    if !is_card_or_obj || !multi {
                        return self.deny(
                            "`TargetsWithDifferentCMC$` outside multi-object targets".to_string(),
                        );
                    }
                    chain.target_distinct_mana_values = true;
                }
                Some(other) => {
                    return self.deny(format!("`TargetsWithDifferentCMC$ {other}`"));
                }
            }
            self.lane_effects2_total_limit(p, &spec, chain)?;
            chain.target = Some(spec);
        }
        Some(())
    }

    /// The "unless" of a line: `UnlessCost$` with the keys that qualify it.
    ///
    /// **The payer.** `UnlessPayer$ You` is the source's controller. Absent,
    /// the reference asks the controller of the line's target (its default
    /// is `TargetedController`), which is Mana Leak's "unless its controller
    /// pays" — so an absent payer is read only on a line that targets a
    /// spell or a permanent, and refused on one that targets nothing, where
    /// that default names nobody. On a cast trigger `TriggeredActivator` is
    /// the caster and `TriggeredCardController` the spell's controller, read
    /// as `Defined$` reads them (Rhystic Study, Mystic Remora). Every other
    /// payer is refused by name: `Player` is every player at once, a price
    /// no one question can put.
    ///
    /// **The subs.** Without `UnlessResolveSubs$` the rest of the chain runs
    /// either way, which is what wrapping this line alone gives. With it the
    /// rest runs on one answer only (Power Sink's "if that player doesn't,
    /// they tap all lands…"), a shape this does not read yet.
    pub(super) fn unless(
        &mut self,
        cost: &str,
        p: &mut Params,
        target: Option<&str>,
        has_sub: bool,
    ) -> Option<Unless> {
        let switched = match p.take("UnlessSwitched").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`UnlessSwitched$ {other}`")),
        };
        let has_line_condition = p.has("Condition")
            || p.has("ConditionPresent")
            || p.has("ConditionCheckSVar")
            || p.has("ConditionDefined");
        let (resolve_subs, opposite_subs) = match p.take("UnlessResolveSubs").as_deref() {
            None => (false, false),
            Some("WhenNotPaid") if has_sub && !switched => (true, false),
            Some("WhenPaid") if has_sub && switched => (true, false),
            Some("WhenPaid") if has_sub && !switched && !has_line_condition => (false, true),
            Some("WhenNotPaid") if has_sub && switched && !has_line_condition => (false, true),
            Some(subs) => return self.deny(format!("`UnlessResolveSubs$ {subs}`")),
        };
        let payer = p.take("UnlessPayer");
        let targets_a_controlled_object = target.is_some_and(|t| {
            t.starts_with("TargetSpec::Spell(")
                || t.starts_with("TargetSpec::Object(")
                || t.starts_with("TargetSpec::SpellOrAbility(")
                || t.starts_with("TargetSpec::AbilityOnStack(")
        });
        let targets_a_player = target
            .is_some_and(|t| t == "TargetSpec::AnyPlayer" || t.starts_with("TargetSpec::Player("));
        let payer = self.unless_payer(
            payer.as_deref(),
            targets_a_controlled_object,
            targets_a_player,
            switched,
        )?;
        let raw_cost = cost.trim();
        if matches!(payer, "ANY_PLAYER" | "ANY_OPPONENT") {
            return Some(Unless {
                payer,
                price: Price::Part(raw_cost.to_string()),
                switched,
                resolve_subs,
                opposite_subs,
            });
        }
        let price = if payer == "PlayerRel::You"
            && let Some(n_str) = raw_cost
                .strip_prefix("PayEnergy<")
                .and_then(|s| s.strip_suffix('>'))
            && let Ok(n) = n_str.trim().parse::<u16>()
            && (1..=20).contains(&n)
        {
            Price::Part(format!("__PAY_ENERGY__:{n}"))
        } else if payer == "PlayerRel::You"
            && switched
            && (raw_cost == "Discard<1/Random>"
                || (raw_cost.starts_with("Discard<1/Random/")
                    && raw_cost.find('>') == Some(raw_cost.len() - 1)))
        {
            Price::Part("__DISCARD_RANDOM_1__".to_string())
        } else if payer == "PlayerRel::You"
            && switched
            && let Some(draw_expr) = self.draw_cost_effect(raw_cost)
        {
            Price::Part(format!("__DRAW__:{draw_expr}"))
        } else if let Some(n) = Self::wave30_top_parse_mill_unless(payer, switched, raw_cost) {
            Price::Part(format!("__MILL__:{n}"))
        } else if p.has("UnlessColor") {
            self.wave29_modal_mana_unless_color_price(raw_cost, p)?
        } else {
            self.values_price_of_unless(raw_cost, payer)?
        };
        if payer == "ANY_PLAYER" {
            let valid_any_player = match &price {
                Price::Printed(_) => true,
                Price::Generic(mana) => mana
                    .strip_prefix("Amount::Fixed(")
                    .and_then(|s| s.strip_suffix(')'))
                    .and_then(|s| s.parse::<u32>().ok())
                    .is_some(),
                Price::Part(part) => part
                    .strip_prefix("PayLife(")
                    .and_then(|s| s.strip_suffix(')'))
                    .and_then(|s| s.parse::<u32>().ok())
                    .is_some(),
                Price::RepeatedMana { .. } | Price::Together(_) | Price::ItsManaCost => false,
            };
            if !valid_any_player {
                return self.deny("an unless-cost paid by `Player`".to_string());
            }
        }
        Some(Unless {
            payer,
            price,
            switched,
            resolve_subs,
            opposite_subs,
        })
    }

    fn unless_payer(
        &self,
        payer: Option<&str>,
        targets_a_controlled_object: bool,
        targets_a_player: bool,
        _switched: bool,
    ) -> Option<&'static str> {
        let trigger = self.trigger_mode.as_deref();
        match payer {
            Some("You") => Some("PlayerRel::You"),
            Some("EnchantedController") => Some("PlayerRel::ControllerOfAttached"),
            None | Some("TargetedController" | "ThisTargetedController")
                if targets_a_controlled_object =>
            {
                Some("PlayerRel::ControllerOfTarget")
            }
            Some("Targeted") if targets_a_player => Some("PlayerRel::Chosen"),
            Some(who @ ("TriggeredActivator" | "TriggeredCardController"))
                if matches!(trigger, Some("SpellCast" | "SpellCastOrCopy")) =>
            {
                self.player_rel(Some(who))
            }
            Some("TriggeredCardController") if trigger == Some("Drawn") => {
                self.player_rel(Some("TriggeredCardController"))
            }
            Some("TriggeredCardController" | "TriggeredCardLKIController")
                if trigger == Some("ChangesZone") =>
            {
                Some("PlayerRel::ControllerOfEvent")
            }
            Some("TriggeredTargetController") if trigger == Some("DamageDone") => {
                self.player_rel(Some("TriggeredTargetController"))
            }
            Some("TriggeredSourceController")
                if trigger == Some("DamageDone") && self.damage_trigger_binds_single_source =>
            {
                Some("PlayerRel::ControllerOfEvent")
            }
            Some("TriggeredTarget")
                if trigger == Some("DamageDone")
                    && self.player_rel(Some("TriggeredTarget"))
                        == Some("PlayerRel::DamagedPlayer") =>
            {
                Some("PlayerRel::DamagedPlayer")
            }
            Some("TriggeredDefendingPlayer" | "DefendingPlayer")
                if matches!(trigger, Some("Attacks" | "AttackerBlocked")) =>
            {
                self.player_rel(Some("TriggeredDefendingPlayer"))
            }
            Some("TriggeredAttackerController") if trigger == Some("Attacks") => {
                Some("PlayerRel::ControllerOfEvent")
            }
            Some("TriggeredPlayer") if trigger == Some("Phase") => Some("PlayerRel::ActivePlayer"),
            Some(who) if self.wave11_trigger_player_rel(who).is_some() => {
                self.wave11_trigger_player_rel(who)
            }
            Some("TriggeredSourceSAController") if trigger == Some("BecomesTarget") => {
                Some("PlayerRel::EventPlayer")
            }
            Some("Player") => Some("ANY_PLAYER"),
            Some("Opponent" | "Player.Opponent") => Some("ANY_OPPONENT"),
            other => self.deny(format!(
                "an unless-cost paid by `{}`",
                other.unwrap_or("TargetedController")
            )),
        }
    }

    /// An `UnlessCost$` value as a [`Price`].
    ///
    /// Read by [`Tx::cost_pieces`], the reader an activation cost goes
    /// through, and then held to what the "unless" effects can carry. Plain
    /// generic mana stays an [`Amount`] (`PlayerMayPayOr`); anything with a
    /// colour in it is printed exactly (`PlayerMayPayManaOr`), where it used
    /// to be refused — a `{U}` charged as `{1}` is a card anyone could keep
    /// with a Mountain. One part the player pays by naming an object is
    /// `PlayerMayPayCostOr` (or `PlayerMayPayCostThen` when switched); a
    /// switched `PayLife<N>` is `PlayerMayPayLifeThen`.
    pub(super) fn unless_price(&mut self, raw: &str) -> Option<Price> {
        // "Unless its controller pays {X}" (Power Sink): the X announced
        // for the source, and only where the card says that is what X is.
        if matches!(raw, "X" | "Y" | "Z")
            || (self.has_resolution_chosen_number
                && self
                    .svars
                    .get(raw)
                    .is_some_and(|v| v.trim() == "Count$ChosenNumber"))
        {
            if let Some(x) = self.amount_or_count_ext(raw) {
                return Some(Price::Generic(x));
            }
            if let Some((cond, a, b)) = self.bargained_or_prototyped_pair(raw)
                && let (Ok(a_num), Ok(b_num)) = (a.parse::<u32>(), b.parse::<u32>())
            {
                return Some(Price::Generic(format!(
                    "Amount::IfCondition {{ condition: &{cond}, then: &Amount::Fixed({a_num}), otherwise: &Amount::Fixed({b_num}) }}"
                )));
            }
            return self.deny(format!("an unless-cost of `{raw}`"));
        }
        if self.lane_is_twice_x(raw) {
            return Some(Price::Generic("Amount::DoubleX".to_string()));
        }
        if raw == "DefinedCost_Self" {
            return Some(Price::ItsManaCost);
        }
        // A number the script counts under a name of its own (Draco's {10}
        // less {2} for each basic land type).
        if raw.len() > 1
            && raw.bytes().all(|b| b.is_ascii_alphabetic())
            && self
                .svars
                .get(raw)
                .is_some_and(|v| v.starts_with("Number$") || v.starts_with("Count$"))
            && let Some(counted) = self.amount_or_count_ext(raw)
        {
            return Some(Price::Generic(counted));
        }
        if raw.starts_with("Waterbend<")
            && let Some(price) = self.wave18b_try_waterbend_unless_price(raw)
        {
            return Some(price);
        }
        if raw.starts_with("Behold<") {
            return Some(Price::Part(self.parse_behold_cost_token(raw)?));
        }
        if let Some(inner) = raw.strip_prefix("RevealOrChoose<") {
            let as_behold = format!("Behold<{inner}");
            return Some(Price::Part(self.parse_behold_cost_token(&as_behold)?));
        }
        if !self.on_a_spell
            && (raw == "Sac<1/CARDNAME>"
                || (raw.starts_with("Sac<1/CARDNAME/") && raw.find('>') == Some(raw.len() - 1)))
        {
            return Some(Price::Part("Sacrifice(&Filter::This)".to_string()));
        }
        if let Some(price) = self
            .lane_faults_price_of_a_counter(raw)
            .or_else(|| self.lane_faults_price_with_draws(raw))
            .or_else(|| self.lane_faults_price_with_this_spell(raw))
        {
            return price;
        }
        let (mana, parts) = self.cost_pieces(raw)?;
        if mana.is_empty()
            && let Some(together) = super::lane_faults::Together::of_parts(&parts)
        {
            return Some(Price::Together(together));
        }
        match (mana.as_str(), parts.as_slice()) {
            (m, []) if !m.is_empty() => Some(match generic_mana(m) {
                Some(n) => Price::Generic(format!("Amount::Fixed({n})")),
                None => Price::Printed(m.to_string()),
            }),
            ("", [one]) if asks_for_an_object(one) => Some(Price::Part(one.clone())),
            ("", [one])
                if (one.starts_with("PayLife(") && one.ends_with(')'))
                    || (one.starts_with("DealDamageToYou(") && one.ends_with(')'))
                    || one == "Forage"
                    || one.starts_with("SacrificeX(")
                    || one.starts_with("TapX(")
                    || one.starts_with("DiscardX(")
                    || one.starts_with("ExileFromGraveyardX(") =>
            {
                Some(Price::Part(one.clone()))
            }
            (m, many) => super::lane_faults::Together::of_all(m, many)
                .filter(|_| !many.is_empty())
                .map(Price::Together)
                .or_else(|| self.deny(format!("an unless-cost of `{raw}`"))),
        }
    }

    pub(super) fn append_unless_subs(
        &mut self,
        sub: &mut Option<String>,
        chain: &mut Chain,
        effects: &mut Vec<String>,
    ) -> Option<()> {
        let name = sub.take()?;
        let Some(body) = self.svars.get(&name).cloned() else {
            return self.deny(format!("`SubAbility$ {name}` names no SVar"));
        };
        let mut sub_chain = Chain {
            target: chain.target.clone(),
            target_constraint: chain.target_constraint,
            second_target: chain.second_target.clone(),
            ..Chain::default()
        };
        self.chain(&body, &mut sub_chain)?;
        if sub_chain.target != chain.target
            || sub_chain.target_constraint != chain.target_constraint
            || sub_chain.second_target != chain.second_target
        {
            return self.deny("`UnlessResolveSubs$ WhenNotPaid` with a new target".to_string());
        }
        chain.could_add_mana |= sub_chain.could_add_mana;
        chain.moves_library |= sub_chain.moves_library;
        effects.extend(sub_chain.effects);
        Some(())
    }

    /// The line's effects behind its price. A tax runs them on a refusal and
    /// takes them as one effect (a `Sequence` when there are several); a
    /// switched price runs them on a payment and takes the list.
    #[allow(clippy::too_many_lines)]
    pub(super) fn unless_wrap(
        &mut self,
        unless: Unless,
        mut effects: Vec<String>,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<String> {
        if unless.opposite_subs {
            return self.wave29_modal_mana_unless_then_else(unless, &effects, sub, chain);
        }
        let Unless {
            payer,
            price,
            switched,
            resolve_subs,
            opposite_subs: _,
        } = unless;
        if resolve_subs {
            self.append_unless_subs(sub, chain, &mut effects)?;
        }
        let one = match effects.as_slice() {
            [] => return self.deny("an unless-cost on a line with no effect".to_string()),
            [one] => one.clone(),
            many => format!("Effect::Sequence(&[{}])", many.join(", ")),
        };
        if let Price::Part(part) = &price
            && part.starts_with(super::lane_values::UNLESS_MARK)
        {
            return self.values_unless_wrap(part, payer, switched, &one);
        }
        let list = effects.join(", ");
        if payer == "ANY_OPPONENT" {
            let Price::Part(raw_cost) = price else {
                return self.deny("an unless-cost paid by `Opponent`".to_string());
            };
            return self
                .lane_effects_any_opponent_unless(&raw_cost, &list, switched)
                .or_else(|| self.deny("an unless-cost paid by `Opponent`".to_string()));
        }
        if payer == "ANY_PLAYER" {
            let Price::Part(raw_cost) = price else {
                return self.deny("an unless-cost paid by `Player`".to_string());
            };
            return self
                .wave18c_any_player_unless(&raw_cost, &list, switched)
                .or_else(|| self.deny("an unless-cost paid by `Player`".to_string()));
        }
        Some(match (price, switched) {
            (Price::Generic(mana), false) => format!(
                "Effect::PlayerMayPayOr {{ player: {payer}, mana: {mana}, effect: &{one} }}"
            ),
            (Price::Generic(mana), true) => format!(
                "Effect::PlayerMayPayThen {{ player: {payer}, mana: {mana}, effects: &[{list}] }}"
            ),
            (Price::Printed(cost), false) => format!(
                "Effect::PlayerMayPayManaOr {{ player: {payer}, cost: mana!(\"{cost}\"), \
                 effect: &{one} }}"
            ),
            (Price::Printed(cost), true) => format!(
                "Effect::PlayerMayPayManaThen {{ player: {payer}, cost: mana!(\"{cost}\"), \
                 effects: &[{list}] }}"
            ),
            (Price::RepeatedMana { each, times }, false) => format!(
                "Effect::PlayerMayPayManaEachThenElse {{ player: {payer}, each: mana!(\"{each}\"), \
                 times: {times}, paid: &[], unpaid: &[{list}] }}"
            ),
            (Price::RepeatedMana { each, times }, true) => format!(
                "Effect::PlayerMayPayManaEachThenElse {{ player: {payer}, each: mana!(\"{each}\"), \
                 times: {times}, paid: &[{list}], unpaid: &[] }}"
            ),
            (Price::Together(price), false) => price.effect(payer, "", &list),
            (Price::ItsManaCost, false) => {
                format!("Effect::PlayerMayPayItsManaCostOr {{ player: {payer}, effect: &{one} }}")
            }
            (Price::ItsManaCost, true) => {
                return self.deny("an offer to pay the source's own mana cost".to_string());
            }
            (Price::Together(price), true) => price.effect(payer, &list, ""),
            (Price::Part(part), false) => {
                if let Some(n) = part.strip_prefix("__PAY_ENERGY__:") {
                    format!("Effect::MayPayEnergyOr {{ amount: {n}, effect: &{one} }}")
                } else if let Some(n) = part.strip_prefix("__MILL__:") {
                    format!(
                        "Effect::PlayerMayMillOr {{ player: {payer}, count: {n}, effect: &{one} }}"
                    )
                } else if let Some(mana) = part.strip_prefix("__WATERBEND__:") {
                    format!(
                        "Effect::PlayerMayWaterbendOr {{ player: {payer}, mana: {mana}, effect: &{one} }}"
                    )
                } else if let Some(n) = part
                    .strip_prefix("PayLife(")
                    .and_then(|s| s.strip_suffix(')'))
                {
                    format!(
                        "Effect::PlayerMayPayLifeOr {{ player: {payer}, life: Amount::Fixed({n}), \
                         effect: &{one} }}"
                    )
                } else {
                    format!(
                        "Effect::PlayerMayPayCostOr {{ player: {payer}, cost: &CostPart::{part}, \
                         effect: &{one} }}"
                    )
                }
            }
            (Price::Part(part), true) => {
                if let Some(draw_expr) = part.strip_prefix("__DRAW__:") {
                    format!("Effect::MayDo {{ effects: &[{draw_expr}, {list}] }}")
                } else if let Some(n) = part.strip_prefix("__PAY_ENERGY__:") {
                    format!(
                        "Effect::IfCondition {{ condition: Condition::AmountAtLeast(\
                         Amount::CountersOnYou(CounterKind::Energy), {n}), \
                         then: &[Effect::MayDo {{ effects: &[Effect::ChooseNumberEx {{ \
                         chooser: PlayerRel::You, min: Amount::Fixed({n}), max: Amount::Fixed({n}), \
                         prompt: NumberChoiceKind::EnergyPayment, \
                         pay_cost: Some(VariablePayKind::Energy), then: &[{list}] }}] }}], \
                         otherwise: &[] }}"
                    )
                } else if part == "__DISCARD_RANDOM_1__" {
                    format!(
                        "Effect::IfCondition {{ condition: Condition::AmountAtLeast(\
                         Amount::HandSize(PlayerRel::You), 1), \
                         then: &[Effect::MayDo {{ effects: &[Effect::DiscardRandom {{ \
                         who: PlayerRel::You, count: Amount::Fixed(1) }}, {list}] }}], \
                         otherwise: &[] }}"
                    )
                } else if let Some(n) = part
                    .strip_prefix("PayLife(")
                    .and_then(|s| s.strip_suffix(')'))
                {
                    format!(
                        "Effect::PlayerMayPayLifeThen {{ player: {payer}, life: Amount::Fixed({n}), \
                         effects: &[{list}] }}"
                    )
                } else if let Some(filter) = part
                    .strip_prefix("Sacrifice(")
                    .and_then(|s| s.strip_suffix(')'))
                    && payer == "PlayerRel::You"
                    && {
                        let lower = self.oracle.to_ascii_lowercase();
                        !lower.is_empty()
                            && !lower.contains("may sacrifice")
                            && lower.contains("if you do")
                    }
                {
                    format!(
                        "Effect::SacrificeAndIf {{ filter: {filter}, check: &Filter::Any, \
                         effect: &{one} }}"
                    )
                } else {
                    format!(
                        "Effect::PlayerMayPayCostThen {{ player: {payer}, cost: &CostPart::{part}, \
                         effect: &{one} }}"
                    )
                }
            }
        })
    }

    /// One effect API as the `Effect` expressions it stands for.
    ///
    /// Every parameter a rule reads is *taken* from `p`; the caller then
    /// refuses the card if anything is left, which is what stops an ignored
    /// `NoRegen$ True` from generating a card that does the wrong thing.
    // One arm per reference API, and the reasons a reading is what it is
    // live beside the arm that makes it.
    pub(super) fn effect_of(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        targets_a_player: bool,
    ) -> Option<Vec<String>> {
        self.effect_of_inner(
            api,
            p,
            target,
            LineFlags {
                targets_here,
                targets_a_player,
                single_target: false,
                prior_target_used: false,
            },
        )
    }

    pub(super) fn effect_of_followup(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        self.effect_of_inner(
            api,
            p,
            target,
            LineFlags {
                targets_here: false,
                targets_a_player: false,
                single_target: false,
                prior_target_used: true,
            },
        )
    }

    pub(super) fn effect_of_with_prior(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        self.effect_of_inner(api, p, target, flags)
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn effect_of_rules(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        let LineFlags {
            targets_here,
            targets_a_player,
            single_target,
            prior_target_used,
        } = flags;
        // What the effects below aim at when they take a target. `target` is
        // `None` when the chain declared none at all, which is a different
        // question — `Animate` needs to know, because `Filter::This` binds
        // to the first target if there is one and to the source if not.
        let aimed = target.unwrap_or("TargetSpec::AnyPlayer");
        Some(match api {
            "TwoPiles" => {
                let mut probe = p.clone();
                if let Some(effs) =
                    self.targeted_battlefield_two_piles_effect(&mut probe, target, targets_here)
                {
                    *p = probe;
                    effs
                } else if let Some(effs) = self.wave29_zones_two_piles(p, target, targets_here) {
                    effs
                } else if let Some(effs) = self.newsets_separate_top(p, target) {
                    effs
                } else {
                    self.wave30_top_two_piles_effect(p, target, targets_here)?
                }
            }
            "Recruit" => {
                Self::wave30_top_recruit_effect(p, target, targets_here, prior_target_used)?
            }
            "Balance" => self.wave30_top_balance_effect(p, target, targets_here)?,
            "ChangeText" => {
                Self::wave30_top_change_text_effect(p, target, targets_here, single_target)?
            }
            "ExchangeLife" => {
                Self::wave30_top_exchange_life_effect(p, target, targets_here, single_target)
                    .or_else(|| Self::lane_targets_life_exchange(p, target, targets_here))?
            }
            "Nothing" => {
                Self::wave30_top_nothing_effect(p, target, targets_here, prior_target_used)?
            }
            "Amass" => self.amass_effect(p, target, targets_a_player)?,
            "EndTurn" => Self::lane_effects_end_turn(p, targets_here)?,
            "EndCombatPhase" => Self::lane_effects_end_combat_phase(p, targets_here)?,
            "GainControlVariant" => self.lane_effects_to_owners(p, targets_here)?,
            "Assimilate" => Self::lane_effects_assimilate(p, target, targets_here)?,
            "ChangeCombatants" => self.lane_effects_reselect(p, target, targets_here)?,
            "Airbend" => self.lane_effects_airbend(p, target, targets_here)?,
            "ControlSpell" => Self::lane_effects_control_spell(p, target, targets_here)?,
            "ExchangeLifeVariant" => {
                self.lane_effects_exchange_life(p, target, targets_a_player)?
            }
            // Your own choice is `values_add_or_remove_counter`'s.
            "AddOrRemoveCounter" if p.has("DefinedPlayer") || p.has("Optional") => {
                self.lane_effects_put_or_remove(p, flags)?
            }
            "Empower" => self.wave17b_empower_effect(p, target, targets_a_player)?,
            "Incubate" => self.incubate_effect(p, target, targets_a_player)?,
            "MultiplyCounter" => self.multiply_counter_effect(
                p,
                target,
                targets_here,
                single_target,
                prior_target_used,
            )?,
            "ChangeTargets" => {
                self.change_targets_effect(p, target, targets_here, single_target)?
            }
            "Monstrosity" => self.monstrosity_effect(p, target)?,
            "Suspect" => self.suspect_api_effect(p, target, targets_here)?,
            "Radiation" => self.radiation_effect(p, target, targets_a_player)?,
            "ExchangeControl" => {
                Self::lane_related_exchange(p, target, targets_here, single_target).or_else(
                    || self.exchange_control_single_effect(p, target, targets_here, single_target),
                )?
            }
            "SkipPhase" => self.skip_phase_effect(p, target, targets_a_player)?,
            "LosesGame" => {
                let defined = p.take("Defined");
                if defined.as_deref() == Some("You") {
                    if targets_here || targets_a_player {
                        return None;
                    }
                    vec!["Effect::LoseGame".to_string()]
                } else {
                    let who =
                        self.wave11_player_of_line(defined.as_deref(), target, targets_a_player)?;
                    if who == "PlayerRel::You" {
                        return None;
                    }
                    vec![Self::lane_effects_as_player(
                        who,
                        "Amount::Fixed(1)",
                        "Effect::LoseGame",
                    )?]
                }
            }
            "MoveCounter" => {
                let exact_two = !self.single_object_target
                    && target.is_some_and(|t| t.starts_with("TargetSpec::Object("));
                self.move_counter_effect(p, target, targets_here, false, exact_two)?
            }
            "AlterAttribute" => {
                self.alter_attribute_effect(p, target, targets_here, single_target)?
            }
            "Unattach" => self.unattach_effect(p, target, targets_here, single_target)?,
            "BecomeMonarch" => self.become_monarch_effect(p, target, targets_a_player)?,
            "RingTemptsYou" => {
                if targets_here
                    || (target.is_some() && !prior_target_used)
                    || !matches!(p.take("Defined").as_deref(), None | Some("You"))
                {
                    return None;
                }
                vec!["Effect::RingTemptsYou".to_string()]
            }
            "Venture" => {
                if targets_here
                    || (target.is_some() && !prior_target_used)
                    || !matches!(p.take("Defined").as_deref(), None | Some("You"))
                {
                    return None;
                }
                match p.take("Dungeon").as_deref() {
                    None => vec!["Effect::VentureIntoTheDungeon".to_string()],
                    Some("Undercity") => vec!["Effect::VentureIntoUndercity".to_string()],
                    Some(_) => return None,
                }
            }
            "TakeInitiative" => {
                if targets_here && !targets_a_player {
                    return None;
                }
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                if !Self::is_single_player_rel(who) {
                    return None;
                }
                vec![format!("Effect::TakeInitiative({who})")]
            }
            "Detain" => self.detain_effect(p, target, targets_here, prior_target_used)?,
            "Mobilize" => {
                if targets_here
                    || (target.is_some() && !prior_target_used)
                    || !matches!(p.take("Defined").as_deref(), None | Some("Self" | "You"))
                {
                    return None;
                }
                let raw = p.take("Num").or_else(|| p.take("Amount"))?;
                let n = self.amount_or_count_ext(&raw)?;
                vec![format!("Effect::Mobilize({n})")]
            }
            "Endure" => {
                if self.on_a_spell
                    || targets_here
                    || (target.is_some() && !prior_target_used)
                    || !matches!(p.take("Defined").as_deref(), None | Some("Self"))
                {
                    return None;
                }
                let raw = p.take("Num").or_else(|| p.take("Amount"))?;
                let n = self.amount_or_count_ext(&raw)?;
                vec![format!("Effect::Endure({n})")]
            }
            "Firebend" | "Firebending" => {
                if targets_here
                    || (target.is_some() && !prior_target_used)
                    || !matches!(p.take("Defined").as_deref(), None | Some("You"))
                {
                    return None;
                }
                let raw = p.take("Num").or_else(|| p.take("Amount"))?;
                let n = self.amount_or_count_ext(&raw)?;
                vec![format!("Effect::Firebend({n})")]
            }
            "Cipher" => {
                if !self.on_a_spell
                    || targets_here
                    || (target.is_some() && !prior_target_used)
                    || !matches!(p.take("Defined").as_deref(), None | Some("Self"))
                {
                    return None;
                }
                vec!["Effect::Cipher".to_string()]
            }
            "ReturnChampioned" => {
                if self.on_a_spell
                    || targets_here
                    || (target.is_some() && !prior_target_used)
                    || !matches!(p.take("Defined").as_deref(), None | Some("Self"))
                {
                    return None;
                }
                vec!["Effect::ReturnChampioned".to_string()]
            }
            "AddPhase" => self.add_phase_effect(p, target, targets_here, prior_target_used)?,
            "ChooseNumber" => {
                self.choose_number_effect(p, target, targets_here, prior_target_used)?
            }
            "NameCard" => self.name_card_effect(p, target, targets_here)?,
            "DealDamage" => {
                let num_dmg = p.take("NumDmg")?;
                let mut damage_source = p.take("DamageSource");
                // "It deals" refers to the attacker even when the ability
                // is printed on the equipment (CR 120.2b).
                if damage_source.is_none()
                    && self.trigger_mode.as_deref() == Some("AttackerBlocked")
                    && p.peek("Defined") == Some("TriggeredDefendingPlayer")
                    && self
                        .rule_sentence()
                        .is_some_and(|s| s.contains("becomes blocked, it deals"))
                {
                    damage_source = Some("TriggeredAttackerLKICopy".into());
                }
                // The other line already names the controller. This one
                // has the target the player actually chose.
                if targets_here
                    && target == Some("TargetSpec::AnyTarget")
                    && p.peek("Defined") == Some("You")
                    && p.peek("DamageMap") == Some("True")
                    && self
                        .rule_sentence()
                        .is_some_and(|s| s.contains("to you and any target"))
                {
                    p.take("Defined");
                }
                let no_prevention = match p.take("NoPrevention").as_deref() {
                    None | Some("False") => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                let may = match p.take("OptionalDecider").as_deref() {
                    None => false,
                    Some("You") => true,
                    Some(_) => return None,
                };
                // Some reference chains gather assignments into a damage
                // map; the paired-recipient reader handles the printed
                // permanent-and-controller shape before this path.
                if p.take("DamageMap").is_some_and(|v| v != "True") {
                    return None;
                }
                if matches!(damage_source.as_deref(), Some("Targeted" | "ParentTarget")) {
                    if no_prevention {
                        return None;
                    }
                    let defined = p.take("Defined");
                    if (damage_source.as_deref() == Some("ParentTarget") && targets_here)
                        || !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
                        || !self.is_power_of(
                            &num_dmg,
                            &["Targeted$CardPower", "ParentTargeted$CardPower"],
                        )
                    {
                        return self.wave29b_targeted_damage_source_fallback(
                            defined.as_deref(),
                            &num_dmg,
                            damage_source.as_deref(),
                            may,
                            target,
                            targets_here,
                            single_target,
                        );
                    }
                    let dmg = match defined.as_deref() {
                        Some("TargetedController" | "ParentTargetController") => {
                            "Effect::TargetDealsDamageToController { amount: Amount::TargetPower }"
                                .to_string()
                        }
                        None if targets_here => {
                            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::First }"
                                .to_string()
                        }
                        Some("Self") if !self.on_a_spell => {
                            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::This }"
                                .to_string()
                        }
                        None if !targets_here
                            && !self.on_a_spell
                            && self.wave29b_oracle_deals_damage_to_self() =>
                        {
                            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::This }"
                                .to_string()
                        }
                        _ => {
                            return self.wave29b_targeted_damage_source_fallback(
                                defined.as_deref(),
                                &num_dmg,
                                damage_source.as_deref(),
                                may,
                                target,
                                targets_here,
                                single_target,
                            );
                        }
                    };
                    return Some(if may {
                        vec![format!("Effect::MayDo {{ effects: &[{dmg}] }}")]
                    } else {
                        vec![dmg]
                    });
                }
                let turn_start_hand = match p.peek("Defined") {
                    Some("You.CardsInHandAtBeginningOfTurn") => Some(true),
                    Some("You.!CardsInHandAtBeginningOfTurn") => Some(false),
                    _ => None,
                };
                if turn_start_hand.is_some() {
                    if damage_source.is_some() || no_prevention {
                        return None;
                    }
                    p.take("Defined");
                }
                if damage_source.is_none()
                    && turn_start_hand.is_none()
                    && !self.on_a_spell
                    && !no_prevention
                    && matches!(p.peek("Defined"), Some("Enchanted" | "Equipped"))
                {
                    p.take("Defined");
                    let n = self.amount_or_count_ext(&num_dmg)?;
                    let dmg = format!("Effect::DealDamageToAttached {{ amount: {n} }}");
                    return Some(if may {
                        vec![format!("Effect::MayDo {{ effects: &[{dmg}] }}")]
                    } else {
                        vec![dmg]
                    });
                }
                if let Some(fx) = self.wave28b_deal_damage_special(
                    p,
                    &num_dmg,
                    damage_source.as_deref(),
                    no_prevention,
                    may,
                ) {
                    return Some(fx);
                }
                self.wave28_damage_draw_prepare_deal_damage(
                    p,
                    target,
                    targets_a_player,
                    single_target,
                );
                let to = if turn_start_hand.is_some() {
                    "TargetSpec::Player(PlayerRel::You)".to_string()
                } else {
                    let block_role = self.block_line.as_ref().map(|(r, _, _)| *r);
                    match p.take("Defined").as_deref() {
                        None if target.is_some() => aimed.to_string(),
                        None | Some("Self") if !self.on_a_spell => {
                            "TargetSpec::ThisObject".to_string()
                        }
                        None => return None,
                        Some("Targeted" | "ParentTarget") if !targets_here && target.is_some() => {
                            aimed.to_string()
                        }
                        Some("TriggeredAttackerLKICopy" | "TriggeredAttacker")
                            if matches!(
                                self.trigger_mode.as_deref(),
                                Some("Attacks" | "AttackerUnblocked" | "AttackerBlocked")
                            ) || (self.trigger_mode.as_deref()
                                == Some("AttackerBlockedByCreature")
                                && block_role == Some(super::BlockRole::Blocks)) =>
                        {
                            "TargetSpec::EventObject".to_string()
                        }
                        Some("TriggeredBlockerLKICopy" | "TriggeredBlocker")
                            if self.trigger_mode.as_deref() == Some("Blocks")
                                || (self.trigger_mode.as_deref()
                                    == Some("AttackerBlockedByCreature")
                                    && block_role == Some(super::BlockRole::Blocked)) =>
                        {
                            "TargetSpec::EventObject".to_string()
                        }
                        Some("TriggeredAttackerLKICopy,TriggeredBlockerLKICopy")
                            if matches!(
                                self.trigger_mode.as_deref(),
                                Some("Attacks" | "Blocks")
                            ) =>
                        {
                            "TargetSpec::EventObject".to_string()
                        }
                        Some("TriggeredAttackerController")
                            if matches!(
                                self.trigger_mode.as_deref(),
                                Some("Attacks" | "AttackerUnblocked" | "AttackerBlocked")
                            ) || (self.trigger_mode.as_deref()
                                == Some("AttackerBlockedByCreature")
                                && block_role == Some(super::BlockRole::Blocks)) =>
                        {
                            "TargetSpec::Player(PlayerRel::ControllerOfEvent)".to_string()
                        }
                        Some("TriggeredBlockerController")
                            if self.trigger_mode.as_deref() == Some("Blocks")
                                || (self.trigger_mode.as_deref()
                                    == Some("AttackerBlockedByCreature")
                                    && block_role == Some(super::BlockRole::Blocked)) =>
                        {
                            "TargetSpec::Player(PlayerRel::ControllerOfEvent)".to_string()
                        }
                        Some("TriggeredCardLKICopy" | "TriggeredCard")
                            if matches!(
                                self.trigger_mode.as_deref(),
                                Some(
                                    "ChangesZone"
                                        | "Exerted"
                                        | "Enlisted"
                                        | "Taps"
                                        | "Untaps"
                                        | "TurnFaceUp"
                                        | "Transformed"
                                )
                            ) && target.is_none() =>
                        {
                            "TargetSpec::EventObject".to_string()
                        }
                        Some("TriggeredNewCardLKICopy" | "TriggeredNewCard")
                            if self.trigger_mode.as_deref() == Some("ChangesZone")
                                && target.is_none() =>
                        {
                            "TargetSpec::EventObject".to_string()
                        }
                        Some("TriggeredTargetLKICopy" | "TriggeredTarget")
                            if matches!(
                                self.trigger_mode.as_deref(),
                                Some("DamageDone" | "DamageDoneOnce")
                            ) && target.is_none()
                                && !self.damage_trigger_binds_player =>
                        {
                            "TargetSpec::EventObject".to_string()
                        }
                        Some("TriggeredTargetLKICopy" | "TriggeredTarget")
                            if self.becomes_target_binds_target
                                && self.trigger_mode.as_deref() == Some("BecomesTarget")
                                && target.is_none() =>
                        {
                            "TargetSpec::EventObject".to_string()
                        }
                        Some("DelayTriggerRemembered" | "DelayTriggerRememberedLKI")
                            if self.in_delayed && target.is_none() =>
                        {
                            "TargetSpec::EventObject".to_string()
                        }
                        // "Deals 1 damage to that player" and every other
                        // player the line names without targeting one.
                        Some(who) => format!(
                            "TargetSpec::Player({})",
                            self.wave11_player_of_line(Some(who), target, false)?
                        ),
                    }
                };
                // Two DealDamage operations would let redirection deal
                // separate damage to the same recipient (CR 614.9, 120.4b).
                if matches!(
                    to.as_str(),
                    "TargetSpec::Player(PlayerRel::ControllerOfTarget)"
                        | "TargetSpec::Player(PlayerRel::ControllerOfEvent)"
                ) && self.prints_simultaneous_damage_to_controller()
                {
                    return self
                        .deny("simultaneous damage to a permanent and its controller".to_string());
                }
                let damage_effect = if no_prevention {
                    "DealDamageWithoutPrevention"
                } else {
                    "DealDamage"
                };
                let dmg = if let Some(src) = damage_source {
                    if let Some(grantor_dmg) = self.wave28_damage_draw_deal_damage_source(
                        &src,
                        no_prevention,
                        &num_dmg,
                        &to,
                    ) {
                        grantor_dmg
                    } else if src == "Self" {
                        let n = self.amount_or_count_ext(&num_dmg)?;
                        format!("Effect::{damage_effect} {{ amount: {n}, target: {to} }}")
                    } else if src == "Targeted"
                        && to == "TargetSpec::ThisObject"
                        && target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
                        && single_target
                        && self.is_power_of(&num_dmg, &["Targeted$CardPower"])
                    {
                        "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::This }"
                            .to_string()
                    } else {
                        if no_prevention {
                            return None;
                        }
                        let power_names: &[&str] =
                            match (src.as_str(), self.trigger_mode.as_deref()) {
                                (
                                    "TriggeredCard" | "TriggeredCardLKICopy",
                                    Some(
                                        "ChangesZone" | "Exerted" | "Enlisted" | "Sacrificed"
                                        | "Taps" | "Untaps" | "TurnFaceUp" | "Transformed"
                                        | "TapsForMana",
                                    ),
                                ) => &["TriggeredCard$CardPower", "TriggeredCardLKICopy$CardPower"],
                                ("DelayTriggerRemembered" | "DelayTriggerRememberedLKI", _)
                                    if self.in_delayed =>
                                {
                                    &["TriggerRemembered$CardPower"]
                                }
                                ("Spawner>TriggeredCardLKICopy", None) if self.in_delayed => &[
                                    "Spawner>TriggeredCard$CardPower",
                                    "Spawner>TriggeredCardLKICopy$CardPower",
                                ],
                                (
                                    "TriggeredNewCard" | "TriggeredNewCardLKICopy",
                                    Some("ChangesZone"),
                                ) => &[
                                    "TriggeredNewCard$CardPower",
                                    "TriggeredNewCardLKICopy$CardPower",
                                ],
                                (
                                    "TriggeredExploited" | "TriggeredExploitedLKICopy",
                                    Some("Exploited"),
                                ) => &[
                                    "TriggeredExploited$CardPower",
                                    "TriggeredExploitedLKICopy$CardPower",
                                ],
                                (
                                    "TriggeredTarget" | "TriggeredTargetLKICopy",
                                    Some("DamageDone" | "DamageDoneOnce"),
                                ) => &[
                                    "TriggeredTarget$CardPower",
                                    "TriggeredTargetLKICopy$CardPower",
                                ],
                                (
                                    "TriggeredAttacker" | "TriggeredAttackerLKICopy",
                                    Some("Attacks" | "AttackerUnblocked" | "AttackerBlocked"),
                                ) => &[
                                    "TriggeredAttacker$CardPower",
                                    "TriggeredAttackerLKICopy$CardPower",
                                ],
                                (
                                    "TriggeredBlocker" | "TriggeredBlockerLKICopy",
                                    Some("Blocks"),
                                ) => &[
                                    "TriggeredBlocker$CardPower",
                                    "TriggeredBlockerLKICopy$CardPower",
                                ],
                                (
                                    "TriggeredSource" | "TriggeredSourceLKICopy",
                                    Some("DamageDone"),
                                ) if self.has_chosen_source_player()
                                    && to == "TargetSpec::Player(PlayerRel::ChosenBySource)" =>
                                {
                                    &[
                                        "TriggeredSource$CardPower",
                                        "TriggeredSourceLKICopy$CardPower",
                                    ]
                                }
                                _ => return None,
                            };
                        if self.is_power_of(&num_dmg, power_names) {
                            format!("Effect::EventObjectDealsDamageEqualToPower {{ target: {to} }}")
                        } else {
                            let n = self.amount_or_count_ext(&num_dmg)?;
                            format!(
                                "Effect::EventObjectDealsDamage {{ amount: {n}, target: {to} }}"
                            )
                        }
                    }
                } else if to == "TargetSpec::ThisObject"
                    && self.is_power_of(
                        &num_dmg,
                        &["Targeted$CardPower", "ParentTargeted$CardPower"],
                    )
                {
                    if target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
                        && single_target
                        && self.wave29b_oracle_deals_damage_to_self()
                    {
                        "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::This }"
                            .to_string()
                    } else {
                        return None;
                    }
                } else {
                    let zero_kicked_damage = self.kicked_branch.is_some_and(|kicked| {
                        self.kicked_pair(&num_dmg)
                            .is_some_and(|(when_kicked, when_unkicked)| {
                                (if kicked { when_kicked } else { when_unkicked }) == 0
                            })
                    });
                    let n = if zero_kicked_damage {
                        self.kicked_branch_used.set(true);
                        "Amount::Fixed(0)".to_string()
                    } else if self.trigger_mode.as_deref() == Some("DamageDone")
                        && self
                            .svars
                            .get(&num_dmg)
                            .is_some_and(|v| v.trim() == "Count$CardPower")
                        && self
                            .rule_sentence()
                            .is_some_and(|s| s.contains("deal that much damage"))
                    {
                        "Amount::EventAmount".to_string()
                    } else {
                        self.amount_or_count_ext(&num_dmg)?
                    };
                    format!("Effect::{damage_effect} {{ amount: {n}, target: {to} }}")
                };
                let dmg = if turn_start_hand == Some(true) {
                    format!(
                        "Effect::IfCondition {{ condition: Condition::Not(&Condition::HandSizeAtTurnStartAtMost(0)), then: &[{dmg}], otherwise: &[] }}"
                    )
                } else {
                    dmg
                };
                let dmg = if p.peek("ConditionDefined") == Some("Targeted")
                    && p.peek("ConditionPresent") == Some("Land.Basic")
                    && p.peek("ConditionCompare") == Some("EQ0")
                {
                    p.claim_label("ConditionDescription", "ConditionPresent");
                    p.take("ConditionDefined");
                    p.take("ConditionPresent");
                    p.take("ConditionCompare");
                    format!(
                        "Effect::IfTargetMatches {{ filter: &Filter::NONBASIC_LAND, then: &[{dmg}] }}"
                    )
                } else {
                    dmg
                };
                if may {
                    vec![format!("Effect::MayDo {{ effects: &[{dmg}] }}")]
                } else {
                    vec![dmg]
                }
            }
            // A number, or the X the player announced (Stream of Life's
            // "target player gains X life"): [`amount`] asks both of its
            // questions of an `X`, so a count spelled with the same letter
            // is still refused.
            "GainLife" => {
                if let Some(fx) =
                    self.wave29_top_parent_target_gain_life(p, target, targets_a_player)
                {
                    return Some(fx);
                }
                let n = self.amount_or_count_ext(&p.take("LifeAmount")?)?;
                let fixed = n
                    .strip_prefix("Amount::Fixed(")
                    .and_then(|r| r.strip_suffix(')'));
                let you_gain = match fixed {
                    Some(k) => format!("Effect::gain_life({k})"),
                    None => format!("Effect::GainLife {{ amount: {n} }}"),
                };
                if let Some(other_rel) =
                    self.split_you_and_player(p.peek("Defined"), target, targets_a_player)
                {
                    p.take("Defined");
                    return Some(vec![
                        you_gain,
                        format!("Effect::GainLifeFor {{ amount: {n}, who: {other_rel} }}"),
                    ]);
                }
                match self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )? {
                    "PlayerRel::You" => vec![you_gain],
                    who => vec![format!("Effect::GainLifeFor {{ amount: {n}, who: {who} }}")],
                }
            }
            "LoseLife" => {
                if let Some(fx) = self
                    .wave29b_qualified_multi_player_lose_life(p, target, targets_a_player)
                    .or_else(|| self.wave29_top_corrupted_lose_life(p, target, targets_a_player))
                {
                    return Some(fx);
                }
                let n = self.amount_or_count_ext(&p.take("LifeAmount")?)?;
                if let Some(other_rel) =
                    self.split_you_and_player(p.peek("Defined"), target, targets_a_player)
                {
                    p.take("Defined");
                    return Some(vec![
                        format!("Effect::LoseLife {{ amount: {n}, target: PlayerRel::You }}"),
                        format!("Effect::LoseLife {{ amount: {n}, target: {other_rel} }}"),
                    ]);
                }
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                vec![format!("Effect::LoseLife {{ amount: {n}, target: {who} }}")]
            }
            "Dig" => self.dig_effect(p, target, targets_here, targets_a_player)?,
            "DigUntil" => {
                let only_conds = |params: &Params| {
                    params
                        .entries
                        .iter()
                        .all(|(k, _)| k.starts_with("Condition"))
                };
                let snapshot = p.clone();
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                let is_named_card = matches!(
                    p.peek("Valid").map(str::trim),
                    Some("Card.NamedCard" | "NamedCard")
                );
                if !is_named_card
                    && let Some(effects) = self.dig_until_effect(p, target, targets_a_player)
                    && only_conds(p)
                {
                    effects
                } else {
                    p.clone_from(&snapshot);
                    self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
                    self.body.statics.truncate(saved_statics_len);
                    if let Some(effects) = self.wave4_dig_until_effect(p, target, targets_a_player)
                        && only_conds(p)
                    {
                        effects
                    } else {
                        p.clone_from(&snapshot);
                        self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
                        self.body.statics.truncate(saved_statics_len);
                        if let Some(effects) =
                            self.wave7_dig_until_effect(p, target, targets_a_player)
                            && only_conds(p)
                        {
                            effects
                        } else {
                            *p = snapshot;
                            *self.unclaimed.borrow_mut() = saved_unclaimed;
                            self.body.statics.truncate(saved_statics_len);
                            self.wave23a_dig_until_effect(p, target, targets_a_player)?
                        }
                    }
                }
            }
            "Draw"
                if matches!(
                    p.peek("Defined"),
                    Some("You.CardsInHandAtBeginningOfTurn" | "You.!CardsInHandAtBeginningOfTurn")
                ) =>
            {
                let had_cards =
                    p.take("Defined").as_deref() == Some("You.CardsInHandAtBeginningOfTurn");
                let n = self.amount_or_count_ext(p.take("NumCards").as_deref().unwrap_or("1"))?;
                let draw = if let Some(fixed) = n
                    .strip_prefix("Amount::Fixed(")
                    .and_then(|rest| rest.strip_suffix(')'))
                {
                    format!("Effect::draw({fixed})")
                } else {
                    format!("Effect::DrawCards {{ amount: {n} }}")
                };
                let condition = if had_cards {
                    "Condition::Not(&Condition::HandSizeAtTurnStartAtMost(0))"
                } else {
                    "Condition::HandSizeAtTurnStartAtMost(0)"
                };
                vec![format!(
                    "Effect::IfCondition {{ condition: {condition}, then: &[{draw}], otherwise: &[] }}"
                )]
            }
            // The same two readings as `GainLife`: Braingeyser's "target
            // player draws X cards".
            "Draw" => {
                if let Some(fx) = self.wave28b_draw_effect(p, target, targets_a_player) {
                    return Some(fx);
                }
                if let Some(fx) =
                    self.wave29b_qualified_multi_player_draw(p, target, targets_a_player)
                {
                    return Some(fx);
                }
                let n = self.amount_or_count_ext(p.take("NumCards").as_deref().unwrap_or("1"))?;
                let mut may = match p.take("OptionalDecider").as_deref() {
                    None => false,
                    Some("You") => true,
                    Some(_) => return None,
                };
                if !may
                    && !targets_a_player
                    && matches!(p.peek("Defined"), None | Some("You"))
                    && p.peek("Optional") == Some("True")
                {
                    p.take("Optional");
                    may = true;
                }
                // One instruction to both seats draws in active-player order (CR 121.2c).
                // As in `split_you_and_player`, `TargetedAndYou` names one target.
                if targets_a_player
                    && self.current_opponent_target
                    && p.peek("Defined") == Some("TargetedAndYou")
                    && !may
                    && n.starts_with("Amount::Fixed(")
                {
                    p.take("Defined");
                    return Some(vec![format!(
                        "Effect::DrawCardsFor {{ amount: {n}, who: PlayerRel::YouAndTargetOpponent }}"
                    )]);
                }
                if let Some(other_rel) =
                    self.split_you_and_player(p.peek("Defined"), target, targets_a_player)
                {
                    p.take("Defined");
                    let you_draw = if let Some(fixed) = n
                        .strip_prefix("Amount::Fixed(")
                        .and_then(|r| r.strip_suffix(')'))
                    {
                        format!("Effect::draw({fixed})")
                    } else {
                        format!("Effect::DrawCards {{ amount: {n} }}")
                    };
                    let other_draw =
                        format!("Effect::DrawCardsFor {{ amount: {n}, who: {other_rel} }}");
                    return Some(if may {
                        vec![format!(
                            "Effect::MayDo {{ effects: &[{you_draw}, {other_draw}] }}"
                        )]
                    } else {
                        vec![you_draw, other_draw]
                    });
                }
                let defined = p.take("Defined");
                let who = if defined.as_deref() == Some("CardOwner") && !targets_here {
                    "PlayerRel::OwnerOfSource"
                } else {
                    self.wave11_player_of_line(defined.as_deref(), target, targets_a_player)?
                };
                let draw = match (
                    who,
                    n.strip_prefix("Amount::Fixed(")
                        .and_then(|r| r.strip_suffix(')')),
                ) {
                    ("PlayerRel::You", Some(fixed)) => format!("Effect::draw({fixed})"),
                    ("PlayerRel::You", None) => format!("Effect::DrawCards {{ amount: {n} }}"),
                    (who, _) => {
                        format!("Effect::DrawCardsFor {{ amount: {n}, who: {who} }}")
                    }
                };
                if may {
                    vec![format!("Effect::MayDo {{ effects: &[{draw}] }}")]
                } else {
                    vec![draw]
                }
            }
            // "Target player discards a card": the discarding player
            // chooses, which is what discarding means unless the effect
            // says otherwise (CR 701.9b).
            // "Each player discards their hand" (Wheel of Fortune): every
            // card, nobody choosing.
            "Discard" if p.peek("Mode") == Some("Hand") => {
                p.take("Mode");
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                vec![format!("Effect::DiscardHand {{ who: {who} }}")]
            }
            "Discard" if p.peek("Mode") == Some("TgtChoose") => {
                if let Some(effs) =
                    self.wave28d_discard_tgt_choose_extra(p, target, targets_a_player)
                {
                    return Some(effs);
                }
                if let Some(effs) =
                    self.wave28_damage_draw_discard_unless_type(p, target, targets_a_player)
                {
                    return Some(effs);
                }
                if let Some(cost_raw) = p.peek("Cost").map(str::to_string) {
                    let draw_expr = self.draw_cost_effect(&cost_raw)?;
                    p.take("Cost");
                    if p.take("Mode").as_deref() != Some("TgtChoose")
                        || !matches!(p.take("Defined").as_deref(), None | Some("You"))
                    {
                        return None;
                    }
                    let raw_n = p.take("NumCards").unwrap_or_else(|| "1".to_string());
                    let discard_expr = if let Some(n) =
                        self.plain_num(&raw_n).and_then(|n| u8::try_from(n).ok())
                    {
                        format!("Effect::DiscardForPlayers {{ who: PlayerRel::You, count: {n} }}")
                    } else if let Some(cond_eff) =
                        self.wave30b_discard_draw_cost_conditional(&raw_n)
                    {
                        return Some(vec![format!(
                            "Effect::MayDo {{ effects: &[{draw_expr}, {cond_eff}] }}"
                        )]);
                    } else {
                        let amount = self.amount_or_count_ext(&raw_n)?;
                        format!(
                            "Effect::DiscardAmountForPlayers {{ who: PlayerRel::You, amount: {amount} }}"
                        )
                    };
                    return Some(vec![format!(
                        "Effect::MayDo {{ effects: &[{draw_expr}, {discard_expr}] }}"
                    )]);
                }
                p.take("Mode");
                p.take("IsCurse");
                if let Some(remember) = p.take("RememberDiscarded")
                    && remember != "True"
                {
                    return None;
                }
                let raw_n = p.take("NumCards").unwrap_or_else(|| "1".to_string());
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                if let Some(n) = self.plain_num(&raw_n).and_then(|n| u8::try_from(n).ok()) {
                    vec![format!(
                        "Effect::DiscardForPlayers {{ who: {who}, count: {n} }}"
                    )]
                } else {
                    let amount = self.amount_or_count_ext(&raw_n)?;
                    vec![format!(
                        "Effect::DiscardAmountForPlayers {{ who: {who}, amount: {amount} }}"
                    )]
                }
            }
            "Discard" if p.peek("Mode") == Some("RevealDiscardAll") => {
                p.take("Mode");
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                let valid = p.take("DiscardValid")?;
                let expr = self.filter_expr_in_zone(&valid, true)?;
                let name = self.body.filter_static("DISCARD", &expr);
                vec![
                    format!("Effect::RevealHand {{ who: {who} }}"),
                    format!("Effect::DiscardMatching {{ who: {who}, filter: &{name} }}"),
                ]
            }
            "Discard" if p.peek("Mode") == Some("RevealYouChoose") && p.has("RevealNumber") => {
                self.discard_reveal_subset_you_choose(p, target, targets_a_player)?
            }
            "Discard" if p.peek("Mode") == Some("RevealYouChoose") => {
                self.wave28d_discard_reveal_you_choose(p, target, targets_a_player)?
            }
            "Discard" if p.peek("Mode") == Some("LookYouChoose") => {
                self.wave28d_discard_look_you_choose(p, target, targets_a_player)?
            }
            "Discard" if p.peek("Mode") == Some("RevealTgtChoose") => {
                self.wave29b_discard_reveal_tgt_choose(p, target, targets_a_player)?
            }
            "Discard" if p.peek("Mode") == Some("Defined") => {
                self.wave27b_discard_defined(p, target, targets_a_player)?
            }
            "Discard" => {
                // Refuse other modes instead of turning a chosen discard
                // into a random one. Unconsumed qualifiers also refuse it.
                if p.take("Mode").as_deref() != Some("Random") {
                    return None;
                }
                let n = self.amount_or_count_ext(p.take("NumCards").as_deref().unwrap_or("1"))?;
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                vec![format!(
                    "Effect::DiscardRandom {{ who: {who}, count: {n} }}"
                )]
            }
            "Mill" => self.wave28d_mill_effect(p, target, targets_a_player)?,
            "Bolster" => {
                if targets_here
                    || (target.is_some() && !prior_target_used)
                    || !matches!(p.take("Defined").as_deref(), None | Some("You"))
                {
                    return None;
                }
                let raw = p.take("Num").or_else(|| p.take("Amount"))?;
                let n = self.amount_or_count_ext(&raw)?;
                vec![format!("Effect::Bolster({n})")]
            }
            "Blight" => self.wave16b_blight_effect(p, target, targets_a_player)?,
            "Learn" => self.wave17a_learn_effect(p, target, prior_target_used, targets_here)?,
            "PutCounter" => {
                if let Some(fx) =
                    self.wave29_top_put_counter(p, target, targets_here, targets_a_player)
                {
                    return Some(fx);
                }
                if p.has("TriggeredCounterMap") {
                    let aimed = targets_here && !targets_a_player;
                    return self.lane_triggers_just_put(p, target, aimed);
                }
                if let Some(monstrosity) = p.take("Monstrosity") {
                    if self.on_a_spell
                        || target.is_some()
                        || !matches!(p.take("Defined").as_deref(), None | Some("Self"))
                    {
                        return None;
                    }
                    let n = self.amount_or_count_ext(&monstrosity)?;
                    return Some(vec![format!("Effect::Monstrosity({n})")]);
                }
                if let Some(adapt) = p.take("Adapt") {
                    if self.on_a_spell
                        || target.is_some()
                        || !matches!(p.take("Defined").as_deref(), None | Some("Self"))
                    {
                        return None;
                    }
                    let n: u32 = adapt.trim().parse().ok().filter(|&v| v > 0)?;
                    return Some(vec![format!(
                        "Effect::IfCondition {{ condition: Condition::Not(&Condition::CountersOnSelf(CounterKind::P1P1, 1)), then: &[Effect::AddCounterFilter {{ filter: &Filter::This, kind: CounterKind::P1P1, amount: Amount::Fixed({n}) }}], otherwise: &[] }}"
                    )]);
                }
                if let Some(bolster) = p.take("Bolster") {
                    if targets_here
                        || (target.is_some() && !prior_target_used)
                        || !matches!(p.take("Defined").as_deref(), None | Some("You"))
                    {
                        return None;
                    }
                    let n = self.amount_or_count_ext(&bolster)?;
                    return Some(vec![format!("Effect::Bolster({n})")]);
                }
                if p.peek("CounterType") == Some("EachFromSource") {
                    if p.peek("CounterNum").is_none() {
                        return self.wave17b_put_counters_from_source(
                            p,
                            target,
                            targets_here,
                            targets_a_player,
                        );
                    }
                    return self.wave27e_put_each_counter_kind_from_source(
                        p,
                        target,
                        targets_here,
                        targets_a_player,
                    );
                }
                let specs = if let Some(code) = p.take("CounterType") {
                    let Some(kind) = counter_kind(&code) else {
                        return self.deny(format!("counter `{code}`"));
                    };
                    let n =
                        self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
                    if matches!(code.as_str(), "ENERGY" | "POISON" | "RAD" | "Experience")
                        && (targets_a_player
                            || p.peek("Defined").is_some_and(|d| {
                                self.wave11_player_of_line(Some(d), target, targets_a_player)
                                    .is_some()
                            }))
                    {
                        let who = self.wave11_player_of_line(
                            p.take("Defined").as_deref(),
                            target,
                            targets_a_player,
                        )?;
                        p.take("IsCurse");
                        if code == "Experience" {
                            return Some(vec![format!(
                                "Effect::PlayerCounters {{ who: {who}, kind: {kind}, amount: {n} }}"
                            )]);
                        }
                        let variant = match code.as_str() {
                            "ENERGY" => "Energy",
                            "POISON" => "Poison",
                            "RAD" => "Rad",
                            _ => unreachable!(),
                        };
                        return Some(vec![format!(
                            "Effect::{variant} {{ who: {who}, amount: {n} }}"
                        )]);
                    }
                    // Only players have experience counters.
                    if code == "Experience" {
                        return self.deny("an experience counter on a permanent".to_string());
                    }
                    vec![(kind, n)]
                } else {
                    let codes = p.take("CounterTypes")?;
                    let raw_num = p.take("CounterNum");
                    let n = self.amount_or_count_ext(raw_num.as_deref().unwrap_or("1"))?;
                    match Self::collect_counter_specs(&codes, &n) {
                        Ok(specs) => specs,
                        Err(bad) => return self.deny(format!("counter `{bad}`")),
                    }
                };
                p.take("IsCurse");
                let emit_filter = |filter: &str| -> Vec<String> {
                    specs
                        .iter()
                        .map(|(kind, n)| {
                            format!(
                                "Effect::AddCounterFilter {{ filter: {filter}, kind: {kind}, \
                                 amount: {n} }}"
                            )
                        })
                        .collect()
                };
                let emit_target = || -> Vec<String> {
                    if let [(first, n), (second, m)] = specs.as_slice()
                        && n == m
                        && self
                            .oracle
                            .ends_with("Put a +0/+1 counter or a +1/+0 counter on target creature.")
                    {
                        return vec![format!(
                            "Effect::PutCounterChoice {{ target: TargetSpec::Object(&Filter::CREATURE), choices: &[{first}, {second}], amount: {n} }}"
                        )];
                    }
                    specs
                        .iter()
                        .map(|(kind, n)| {
                            format!("Effect::AddCounter {{ kind: {kind}, amount: {n} }}")
                        })
                        .collect()
                };
                match p.take("Defined").as_deref() {
                    Some("Self") if target.is_some() || self.counter_on_source => {
                        return Some(emit_filter("&Filter::This"));
                    }
                    None if self.counter_on_source => {
                        return Some(emit_filter("&Filter::This"));
                    }
                    // A line with neither `Defined$` nor a target of its own
                    // puts its counters on the host card, however many targets
                    // earlier lines of its chain declared. Here those targets
                    // are the whole ability's, and `AddCounter` hands them
                    // the counter: "return up to one target permanent; if one
                    // was returned this way, put a +1/+1 counter on this
                    // creature" put it on the card just returned to its
                    // owner's hand. A spell's host is the spell itself, so
                    // its lines keep their old reading.
                    None if !targets_here && target.is_some() && !self.on_a_spell => {
                        return Some(
                            specs
                                .iter()
                                .map(|(kind, n)| {
                                    format!(
                                        "Effect::AddCounterSource {{ kind: {kind}, amount: {n} }}"
                                    )
                                })
                                .collect(),
                        );
                    }
                    Some("Self & Targeted" | "Targeted & Self")
                        if !self.on_a_spell
                            && target.is_some_and(|t| t.starts_with("TargetSpec::Object(")) =>
                    {
                        let mut out = emit_target();
                        out.extend(emit_filter("&Filter::This"));
                        return Some(out);
                    }
                    Some("Targeted" | "ParentTarget")
                        if !targets_here && target.is_some() && !targets_a_player => {}
                    Some("Enchanted" | "Equipped") if !targets_here && !self.on_a_spell => {
                        return Some(emit_filter("&Filter::AttachedToBySource"));
                    }
                    Some(def) if let Some(filter) = self.triggered_event_filter(def, target) => {
                        return Some(emit_filter(filter));
                    }
                    Some(def)
                        if self.trigger_mode.as_deref() == Some("ChangesZone")
                            && target.is_none()
                            && (def.starts_with("TriggeredCardLKICopy.")
                                || def.starts_with("TriggeredCard.")
                                || def.starts_with("TriggeredNewCardLKICopy.")
                                || def.starts_with("TriggeredNewCard.")) =>
                    {
                        let qual = def
                            .strip_prefix("TriggeredCardLKICopy.")
                            .or_else(|| def.strip_prefix("TriggeredCard."))
                            .or_else(|| def.strip_prefix("TriggeredNewCardLKICopy."))
                            .or_else(|| def.strip_prefix("TriggeredNewCard."))?;
                        let q = self.filter_expr(&format!("Card.{qual}"))?;
                        let expr = format!("Filter::And(&[Filter::Reference, {q}])");
                        let name = self.body.filter_static("COUNTER", &expr);
                        return Some(emit_filter(&format!("&{name}")));
                    }
                    Some(
                        "TriggeredCardLKICopy & Self"
                        | "Self & TriggeredCardLKICopy"
                        | "TriggeredCard & Self"
                        | "Self & TriggeredCard",
                    ) if matches!(
                        self.trigger_mode.as_deref(),
                        Some("ChangesZone" | "TurnFaceUp" | "Transformed")
                    ) && target.is_none() =>
                    {
                        let mut out = emit_filter("&Filter::Reference");
                        out.extend(emit_filter("&Filter::This"));
                        return Some(out);
                    }
                    Some(def)
                        if target.is_none()
                            && def.starts_with("Valid ")
                            && !def.contains("Remembered")
                            && !def.contains("Targeted") =>
                    {
                        let valid = def.strip_prefix("Valid ")?.trim();
                        let expr = self.filter_expr(valid)?;
                        let name = self.body.filter_static("COUNTER", &expr);
                        return Some(emit_filter(&format!("&{name}")));
                    }
                    None | Some("Self") => {}
                    Some(other) => {
                        return self.wave28b_put_counter_defined(
                            other,
                            target,
                            targets_here,
                            targets_a_player,
                            single_target,
                            &specs,
                        );
                    }
                }
                emit_target()
            }
            "PutCounterAll" if targets_here && targets_a_player => {
                self.lane_targets_counters_on_their_permanents(p)?
            }
            "PutCounterAll" => {
                if targets_here || (target.is_some() && !prior_target_used) {
                    return None;
                }
                let valid = p.take("ValidCards")?;
                let code = p.take("CounterType")?;
                let Some(kind) = counter_kind(&code) else {
                    return self.deny(format!("counter `{code}`"));
                };
                let n = self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
                p.take("IsCurse");
                let expr = self.filter_expr(&valid)?;
                let filter = self.body.filter_static("COUNTERS", &expr);
                vec![format!(
                    "Effect::AddCounterFilter {{ filter: &{filter}, kind: {kind}, amount: {n} }}"
                )]
            }
            "MakeCard" if !targets_here => vec![self.lane_effects_conjure(p)?],
            "DayTime" => {
                if targets_here {
                    return None;
                }
                let what = match p.take("Value").as_deref() {
                    Some("Day") => "Day",
                    Some("Night") => "Night",
                    Some("Switch") => "TheOther",
                    _ => return None,
                };
                vec![format!("Effect::BecomeDayOrNight(DayOrNight::{what})")]
            }
            "TimeTravel" => {
                if targets_here {
                    return None;
                }
                let times = match p.take("Amount") {
                    None => 1,
                    Some(raw) => usize::try_from(self.plain_num(&raw)?)
                        .ok()
                        .filter(|n| (1..=4).contains(n))?,
                };
                vec!["Effect::TimeTravel".to_string(); times]
            }
            "Proliferate" => {
                if targets_here || (target.is_some() && !prior_target_used) {
                    return None;
                }
                match p.take("Amount") {
                    None => vec!["Effect::Proliferate".to_string()],
                    Some(raw) => {
                        if let Some(times) = self
                            .plain_num(&raw)
                            .and_then(|n| usize::try_from(n).ok())
                            .filter(|&n| (1..=4).contains(&n))
                        {
                            vec!["Effect::Proliferate".to_string(); times]
                        } else {
                            self.wave28d_proliferate_minus_remembered(&raw)?
                        }
                    }
                }
            }
            "SetState" => self.lower_set_state(p, target, targets_here)?,
            "Meld" => self.lower_meld(p)?,
            "Manifest" => {
                if p.has("Defined") {
                    return None;
                }
                p.take("IsCurse");
                let who = self.wave11_player_of_line(
                    p.take("DefinedPlayer").as_deref(),
                    target,
                    targets_a_player,
                )?;
                let count = match p.take("Amount") {
                    None => "Amount::Fixed(1)".to_string(),
                    Some(raw) => self.amount_or_count_ext(&raw)?,
                };
                vec![format!(
                    "Effect::ManifestTop {{ who: {who}, count: {count} }}"
                )]
            }
            "ManifestDread" => {
                let who = match p.take("DefinedPlayer").as_deref() {
                    None | Some("You") => "PlayerRel::You",
                    Some(d) => self.wave11_player_of_line(Some(d), target, targets_a_player)?,
                };
                if targets_here
                    || (target.is_some() && !prior_target_used && who == "PlayerRel::You")
                {
                    return None;
                }
                let times = match p.take("Amount").as_deref() {
                    None | Some("1") => 1usize,
                    Some(raw) => {
                        let n = usize::try_from(self.plain_num(raw)?).ok()?;
                        if (1..=4).contains(&n) {
                            n
                        } else {
                            return None;
                        }
                    }
                };
                let dread = vec!["Effect::ManifestDread".to_string(); times];
                if who == "PlayerRel::You" {
                    dread
                } else {
                    vec![Self::lane_effects_as_player(
                        who,
                        "Amount::Fixed(1)",
                        &dread.join(", "),
                    )?]
                }
            }
            "RemoveCounterAll" => {
                if !targets_here
                    && (target.is_none() || prior_target_used)
                    && p.peek("AllCounters") == Some("True")
                    && !p.has("ValidZone")
                    && !p.has("AllCounterTypes")
                {
                    p.take("AllCounters");
                    let kind = counter_kind(&p.take("CounterType")?)?;
                    let valid = p.take("ValidCards")?;
                    let expr = self.filter_expr(&valid)?;
                    let filter = self.body.filter_static("COUNTERS", &expr);
                    vec![format!(
                        "Effect::RemoveAllCountersFilter {{ filter: &{filter}, kind: {kind} }}"
                    )]
                } else {
                    self.remove_counter_all_effect(p, target, targets_here, prior_target_used)?
                }
            }
            "Cleanup" => {
                let rem = p.take("ClearRemembered");
                let col = p.take("ClearChosenColor");
                let named = p.take("ClearNamedCard");
                let player = p.take("ClearChosenPlayer");
                let imp = if self.wave30a_allow_clear_imprinted {
                    p.take("ClearImprinted")
                } else {
                    None
                };
                let any_true = rem.as_deref() == Some("True")
                    || col.as_deref() == Some("True")
                    || named.as_deref() == Some("True")
                    || player.as_deref() == Some("True")
                    || imp.as_deref() == Some("True");
                if !any_true
                    || rem.as_deref().is_some_and(|v| v != "True")
                    || col.as_deref().is_some_and(|v| v != "True")
                    || named.as_deref().is_some_and(|v| v != "True")
                    || player.as_deref().is_some_and(|v| v != "True")
                    || imp.as_deref().is_some_and(|v| v != "True")
                    || !p.exhausted()
                {
                    return None;
                }
                vec![]
            }
            "RemoveCounter" => {
                if let Some(effs) = self.wave29_remove_counter_attached_all(p, target, targets_here)
                {
                    effs
                } else {
                    self.remove_counter_effect(p, target, targets_here, single_target)?
                }
            }
            "Scry" => {
                if !matches!(p.take("Defined").as_deref(), None | Some("You")) {
                    return None;
                }
                let raw = p.take("ScryNum").unwrap_or_else(|| "1".to_string());
                if targets_here {
                    // "Target player scries 3" is the target's library and
                    // choice (CR 701.22a).
                    if !target.is_some_and(super::lane_triggers::is_player_target) {
                        return self.deny("a `Scry` that targets no player".to_string());
                    }
                    let n = self.amount_or_count_ext(&raw)?;
                    vec![format!(
                        "Effect::ScryFor {{ player: PlayerRel::Chosen, amount: {n} }}"
                    )]
                } else if let Some(n) = self.plain_num(&raw) {
                    vec![format!("Effect::scry({n})")]
                } else {
                    let n = self.amount_or_count_ext(&raw)?;
                    vec![format!("Effect::Scry {{ amount: {n} }}")]
                }
            }
            "Surveil" => {
                // `Amount$` and never `Defined$`: not one of the reference
                // corpus's 228 surveil lines names a player, because a
                // surveil is the controller's own library by construction
                // (CR 701.25a). 224 of them write `Amount$` and 219 of those
                // write a plain number; the rest announce an `X`, and the
                // constructor only fits the first kind.
                let raw = p.take("Amount").unwrap_or_else(|| "1".to_string());
                if let Some(n) = self.plain_num(&raw) {
                    vec![format!("Effect::surveil({n})")]
                } else {
                    let n = self.amount_or_count_ext(&raw)?;
                    vec![format!("Effect::Surveil {{ amount: {n} }}")]
                }
            }
            "Mana" => self.mana_effect(p, target)?,
            "ManaReflected" => self.mana_reflected_db_effect(p, target, targets_here)?,
            "Branch" => {
                let mut temp = Chain {
                    target: target.map(str::to_string),
                    ..Chain::default()
                };
                self.wave24a_branch_effect(p, target, single_target, &mut temp)?
            }
            "Destroy" => {
                // `NoRegen$ True` is **read** and no longer merely consumed.
                // It was vacuous while this engine had no regeneration at
                // all — one door, and every card printing "it can't be
                // regenerated" was right for free — and the day a shield
                // existed the two doors stopped being the same function
                // (CR 701.19c). Any other value is a third thing the DSL
                // cannot say, so it refuses.
                let no_regen = match p.take("NoRegen").as_deref() {
                    None => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                if self.countered_this_way
                    && !targets_here
                    && target.is_some_and(|t| {
                        t.starts_with("TargetSpec::ActivatedAbility(")
                            || t.starts_with("TargetSpec::AbilityOnStack(")
                            || t.starts_with("TargetSpec::SpellOrAbility(")
                    })
                    && p.peek("Defined") == Some("Remembered")
                    && !no_regen
                {
                    p.take("Defined");
                    if self.rule_sentence().is_some_and(|text| {
                        text.contains(" and destroy that artifact if it's on the battlefield")
                    }) {
                        return Some(vec!["Effect::DestroyTargetedAbilitySource".to_string()]);
                    }
                    return Some(vec!["Effect::DestroyCounteredAbilitySource".to_string()]);
                }
                if !self.on_a_spell
                    && target.is_none()
                    && self.trigger_mode.as_deref() != Some("BecomesTarget")
                    && matches!(p.peek("Defined"), Some("Enchanted" | "Equipped"))
                {
                    p.take("Defined");
                    return Some(vec![format!(
                        "Effect::DestroyAll {{ filter: &Filter::AttachedToBySource, no_regen: {no_regen} }}"
                    )]);
                }
                let verb = if no_regen {
                    "destroy_no_regen"
                } else {
                    "destroy"
                };
                if self.trigger_blocks_creature
                    && target.is_none()
                    && !self.on_a_spell
                    && p.peek("Defined") == Some("TriggeredAttackerLKICopy & Self")
                {
                    p.take("Defined");
                    return Some(vec![
                        format!("Effect::{verb}(TargetSpec::EventObject)"),
                        format!("Effect::{verb}(TargetSpec::ThisObject)"),
                    ]);
                }
                // "Destroy that creature" in a delayed trigger's body: the
                // object it remembers ([`Tx::delayed_trigger`]). Anywhere
                // else the key is left for the unclaimed check to refuse.
                let remembered = (self.in_delayed
                    && target.is_none()
                    && matches!(
                        p.peek("Defined"),
                        Some("DelayTriggerRememberedLKI" | "DelayTriggerRemembered")
                    ))
                    || (matches!(
                        self.trigger_mode.as_deref(),
                        Some("DamageDone" | "DamageDoneOnce" | "DamageDealtOnce")
                    ) && target.is_none()
                        && (matches!(
                            p.peek("Defined"),
                            Some("TriggeredTargetLKICopy" | "TriggeredTarget")
                        ) || (self.damage_trigger_binds_source
                            && matches!(
                                p.peek("Defined"),
                                Some("TriggeredSourceLKICopy" | "TriggeredSource")
                            ))))
                    || (self.becomes_target_binds_target
                        && self.trigger_mode.as_deref() == Some("BecomesTarget")
                        && target.is_none()
                        && matches!(
                            p.peek("Defined"),
                            Some("TriggeredTargetLKICopy" | "TriggeredTarget")
                        ))
                    || (matches!(
                        self.trigger_mode.as_deref(),
                        Some(
                            "ChangesZone"
                                | "Taps"
                                | "Untaps"
                                | "Exerted"
                                | "Enlisted"
                                | "TurnFaceUp"
                                | "Transformed"
                        )
                    ) && target.is_none()
                        && matches!(
                            p.peek("Defined"),
                            Some("TriggeredCardLKICopy" | "TriggeredCard")
                        ))
                    || (self.trigger_mode.as_deref() == Some("AttackerBlockedByCreature")
                        && target.is_none()
                        && ((p.peek("Defined") == Some("TriggeredBlockerLKICopy")
                            && self
                                .block_line
                                .as_ref()
                                .is_some_and(|(r, _, _)| *r == super::BlockRole::Blocked))
                            || (p.peek("Defined") == Some("TriggeredAttackerLKICopy")
                                && self
                                    .block_line
                                    .as_ref()
                                    .is_some_and(|(r, _, _)| *r == super::BlockRole::Blocks))));
                let single_obj_target = !targets_here
                    && single_target
                    && target.is_some_and(|t| t.starts_with("TargetSpec::Object("));
                let target_cond_filter: Option<String> = if single_obj_target
                    && let Some(suffix) =
                        p.peek("Defined").and_then(|d| d.strip_prefix("Targeted."))
                    && !p.entries.iter().any(|(k, _)| k.starts_with("Condition"))
                {
                    let expr = self.filter_expr(&format!("Card.{suffix}"))?;
                    p.take("Defined");
                    Some(self.body.filter_static("TARGET", &expr))
                } else if single_obj_target
                    && matches!(p.peek("Defined"), Some("ParentTarget" | "Targeted"))
                    && p.peek("ConditionDefined") == Some("ParentTarget")
                    && p.peek("ConditionPresent").is_some()
                    && matches!(p.peek("ConditionCompare"), None | Some("GE1" | "EQ1"))
                    && p.entries.iter().all(|(k, _)| {
                        !k.starts_with("Condition")
                            || matches!(
                                k.as_str(),
                                "ConditionDefined"
                                    | "ConditionPresent"
                                    | "ConditionCompare"
                                    | "ConditionDescription"
                            )
                    })
                {
                    let present = p.take("ConditionPresent")?;
                    let expr = self.filter_expr(&present)?;
                    p.take("Defined");
                    p.take("ConditionDefined");
                    p.take("ConditionCompare");
                    p.take("ConditionDescription");
                    Some(self.body.filter_static("TARGET", &expr))
                } else {
                    None
                };
                // Forge counts the target itself in this condition. GE2 therefore
                // means another permanent shares its name, but the target remains
                // legal without one: the condition belongs to resolution, not to
                // target selection.
                let gated_by_name_twin = targets_here
                    && target.is_some()
                    && p.peek("ConditionCheckSVar")
                        .and_then(|var| self.svars.get(var.trim()))
                        .is_some_and(|def| {
                            def.trim() == "Count$Valid Permanent.sharesNameWith Targeted"
                        })
                    && p.peek("ConditionSVarCompare") == Some("GE2");
                if gated_by_name_twin {
                    p.take("ConditionCheckSVar");
                    p.take("ConditionSVarCompare");
                }
                let effects = if remembered {
                    p.take("Defined");
                    vec![format!("Effect::{verb}(TargetSpec::EventObject)")]
                } else if !self.on_a_spell && target.is_none() && p.peek("Defined") == Some("Self")
                {
                    p.take("Defined");
                    vec![format!("Effect::{verb}(TargetSpec::ThisObject)")]
                } else {
                    if target.is_some()
                        && (p.peek("Defined") == Some("Targeted")
                            || (targets_here && p.peek("Defined") == Some("ThisTargetedCard")))
                    {
                        p.take("Defined");
                    }
                    vec![format!("Effect::{verb}({aimed})")]
                };
                if let Some(cond_name) = target_cond_filter {
                    vec![format!(
                        "Effect::IfTargetMatches {{ filter: &{cond_name}, then: &[{}] }}",
                        effects.join(", ")
                    )]
                } else if gated_by_name_twin {
                    vec![format!(
                        "Effect::IfTargetMatches {{ filter: &Filter::SharesNameWithAnotherPermanent, then: &[{}] }}",
                        effects.join(", ")
                    )]
                } else {
                    effects
                }
            }
            "SacrificeAll" => {
                if targets_here {
                    return self.wave30_top_sacrifice_all_defined(
                        p.take("Defined").as_deref(),
                        target,
                        targets_here,
                        single_target,
                    );
                }
                if let Some(ctrl) = p.take("Controller")
                    && ctrl != "You"
                {
                    return self.deny(format!("`SacrificeAll` with `Controller$ {ctrl}`"));
                }
                if let Some(valid) = p.take("ValidCards") {
                    let filter = self.filter_expr(&valid)?;
                    if !self.on_a_spell
                        && (filter.contains("Filter::CmcAtMostX")
                            || filter.contains("Filter::CmcExactlyX"))
                    {
                        return None;
                    }
                    let name = self.body.filter_static("SWEEP", &filter);
                    vec![format!("Effect::SacrificeAll {{ filter: &{name} }}")]
                } else {
                    match p.take("Defined").as_deref() {
                        Some("Self") if !self.on_a_spell && target.is_none() => {
                            vec!["Effect::SacrificeSelf".to_string()]
                        }
                        Some("Equipped")
                            if !self.on_a_spell
                                && !self.cost_sacrifices_self
                                && target.is_none() =>
                        {
                            vec![
                                "Effect::SacrificeAll { filter: &Filter::AttachedToBySource }"
                                    .to_string(),
                            ]
                        }
                        Some("DelayTriggerRemembered" | "DelayTriggerRememberedLKI")
                            if self.in_delayed && target.is_none() =>
                        {
                            vec![self.values_delayed_sacrifice().to_string()]
                        }
                        other => self.wave30_top_sacrifice_all_defined(
                            other,
                            target,
                            targets_here,
                            single_target,
                        )?,
                    }
                }
            }
            // "Destroy all lands", "destroy all creatures. They can't be
            // regenerated": every permanent the valid-string names, none of
            // them a target (so an ability that also targets is refused
            // rather than read as a sweep of its target). `NoRegen$` is the
            // same two doors as the single destroy above (CR 701.19c).
            "DestroyAll" => {
                if let Some(effs) = Self::wave29_top_destroy_all_effect(p) {
                    return Some(effs);
                }
                if let Some(effs) = self.wave18c_destroy_all_effect(p, target, flags) {
                    return Some(effs);
                }
                let valid = p.take("ValidCards")?;
                // “Other than this creature” also excludes the source when
                // an effect has made it an artifact (Grim Giganotosaurus).
                let valid = if valid == "Creature.Other,Artifact"
                    && self
                        .oracle
                        .split_once(" all artifacts and creatures other than ")
                        .is_some_and(|(_, rest)| {
                            rest.starts_with("this creature.")
                                || rest
                                    .strip_prefix(self.script_name)
                                    .is_some_and(|tail| tail.starts_with('.'))
                        }) {
                    "Creature.Other,Artifact.Other"
                } else {
                    &valid
                };
                if !targets_here && let Some(effect) = self.lane_filter_destroy_counted(p, valid) {
                    return Some(vec![effect]);
                }
                let no_regen = p.take("NoRegen");
                if target == Some("TargetSpec::Player(PlayerRel::Chosen)")
                    && let Some(stripped) = valid.strip_suffix("+TargetedPlayerCtrl")
                {
                    let no_regen = match no_regen.as_deref() {
                        None => false,
                        Some("True") => true,
                        Some(_) => return None,
                    };
                    let expr = self.filter_expr(stripped)?;
                    let name = self.body.filter_static("DESTROY", &expr);
                    return Some(vec![format!(
                        "Effect::DestroyAllOf {{ who: PlayerRel::Chosen, filter: &{name}, no_regen: {no_regen} }}"
                    )]);
                }
                if targets_here || (target.is_some() && !prior_target_used) {
                    return None;
                }
                if let Some(filter) = self.filter_expr(valid) {
                    // `Filter::CmcAtMostX` and `Filter::CmcExactlyX` read
                    // `this.x_value`, which is the announced X on a spell on
                    // the stack (`SP$`) and 0 on a permanent activating `AB$`.
                    if !self.has_x
                        && (filter.contains("Filter::CmcAtMostX")
                            || filter.contains("Filter::CmcExactlyX"))
                    {
                        return None;
                    }
                    let verb = match no_regen.as_deref() {
                        None => "destroy_all",
                        Some("True") => "destroy_all_no_regen",
                        Some(_) => return None,
                    };
                    vec![format!("Effect::{verb}(&{filter})")]
                } else if no_regen.is_none() {
                    let source_counter_amount = self.cost_sacrifices_self
                        && self
                            .svars
                            .get("X")
                            .is_some_and(|def| def.trim().starts_with("Count$CardCounters."));
                    let stripped: Option<Vec<&str>> = valid
                        .split(',')
                        .map(|alt| {
                            let alt = alt.trim();
                            alt.strip_suffix(".cmcEQX").or_else(|| {
                                let base = alt.strip_suffix("+cmcEQX")?;
                                (source_counter_amount && base.contains('.')).then_some(base)
                            })
                        })
                        .collect();
                    let filter = self.filter_expr(&stripped?.join(","))?;
                    let value = self.amount_num("X")?;
                    vec![format!(
                        "Effect::DestroyAllWithManaValue {{ filter: &{filter}, value: {value} }}"
                    )]
                } else {
                    return None;
                }
            }
            // "X damage to each creature without flying and each player"
            // (Earthquake): `DealDamageEach` for the permanents and a
            // `DealDamage` for the players, which is the one spelling
            // `DealDamageEach` names for the second half. Nothing is
            // targeted, so an ability that also targets is refused.
            // Where the reference deals the damage `DamageMap$` gathered:
            // the `DealDamage` lines before it already did.
            "DamageResolve" => Vec::new(),
            // "Prevent the next N damage that would be dealt to any target
            // this turn" (Samite Healer; CR 615.7): a shield on what the
            // line targets, or on the player `Defined$` names. With
            // neither, nothing is shielded, and that is not a card.
            "PreventDamage" => {
                if let Some(fx) = self.wave28_damage_draw_prevent_damage(p, target) {
                    return Some(fx);
                }
                let raw_amount = p.take("Amount")?;
                let n = if self.svars.get(raw_amount.trim()).map(|d| d.trim())
                    == Some("Count$Domain")
                {
                    "Amount::BasicLandTypesAmong(&Filter::YOUR_LAND)".to_string()
                } else {
                    self.amount_or_count_ext(&raw_amount)?
                };
                let to = match (p.take("Defined").as_deref(), target) {
                    (Some("Self"), None) if !self.on_a_spell => {
                        "TargetSpec::ThisObject".to_string()
                    }
                    (Some(who), None) => {
                        format!("TargetSpec::Player({})", self.wave11_player_rel(Some(who))?)
                    }
                    (None, Some(aimed)) => aimed.to_string(),
                    _ => return None,
                };
                if let Some(rider) = p.take("PreventionSubAbility") {
                    let then = self.values_prevented_then(&rider, p, &to)?;
                    vec![format!(
                        "Effect::PreventNextAmountWithThen {{ target: {to}, amount: {n}, then: DamageRider::new(&[{then}]) }}"
                    )]
                } else {
                    vec![format!(
                        "Effect::PreventNextDamage {{ target: {to}, amount: {n} }}"
                    )]
                }
            }
            "RevealHand" => {
                if p.has("RememberRevealed")
                    || p.has("ImprintRevealed")
                    || p.has("RememberRevealedPlayer")
                    || p.has("RevealType")
                    || p.has("Optional")
                {
                    return None;
                }
                p.take("IsCurse");
                if p.peek("Look") == Some("True") {
                    p.take("Look");
                    let who = self.wave11_player_of_line(
                        p.take("Defined").as_deref(),
                        target,
                        targets_a_player,
                    )?;
                    if who != "PlayerRel::Chosen" {
                        return self.deny(format!("`RevealHand` `Look$ True` for `{who}`"));
                    }
                    vec!["Effect::LookAtChosenHand".to_string()]
                } else {
                    let lower = self.oracle.to_ascii_lowercase();
                    if !(lower.contains("reveals their hand")
                        || lower.contains("reveal your hand")
                        || lower.contains("reveals his or her hand")
                        || lower.contains("reveal their hands")
                        || lower.contains("reveal their hand"))
                        || lower.contains("look at")
                    {
                        return None;
                    }
                    let who = self.wave11_player_of_line(
                        p.take("Defined").as_deref(),
                        target,
                        targets_a_player,
                    )?;
                    vec![format!("Effect::RevealHand {{ who: {who} }}")]
                }
            }
            "CopySpellAbility" => self.copy_spell_ability_effect(p, target, targets_here)?,
            // "Prevent all combat damage that would be dealt this turn."
            // The bare line only: the reference narrows it with keys this
            // rule does not claim, and those refuse.
            "Fog" => vec!["Effect::PreventAllCombatDamageThisTurn".to_string()],
            "EachDamage" => self.lane_faults_each_damage(p, target, single_target)?,
            "DamageAll" if p.has("DamageSource") => {
                self.lane_faults_group_damage_by(p, target, single_target)?
            }
            "DamageAll" => {
                if targets_here {
                    let mut probe = p.clone();
                    if let Some(effs) = self.evenly_divided_damage_all(&mut probe, target) {
                        *p = probe;
                        return Some(effs);
                    }
                    if let Some(effs) = self.lane_faults_player_and_theirs(p, target, single_target)
                    {
                        return Some(effs);
                    }
                    return self.wave30_top_targeted_player_damage_all(p, target, single_target);
                }
                let raw_dmg = p.take("NumDmg")?;
                let threshold_dmg = self
                    .svars
                    .get(raw_dmg.trim())
                    .and_then(|s| s.trim().strip_prefix("Count$Threshold."))
                    .and_then(|s| s.strip_suffix(".0"))
                    .and_then(|s| s.parse::<u32>().ok());
                let n = match threshold_dmg {
                    Some(v) => format!("Amount::Fixed({v})"),
                    None => self.amount_or_count_ext(&raw_dmg)?,
                };
                // The printed words for the two keys below ("each creature
                // and each player"), which say nothing those keys do not.
                p.take("ValidDescription");
                let mut out = Vec::new();
                if let Some(valid) = p.take("ValidCards") {
                    let filter = if self.current_object_target
                        && !targets_here
                        && valid.contains("ControlledBy TargetedController")
                    {
                        self.wave28d_damage_all_target_controller_filter(&valid)?
                    } else if let Some(filter) = self.lane_filter_chosen_players(&valid) {
                        filter
                    } else {
                        self.filter_expr(&valid)?
                    };
                    let filter = self.body.filter_static("EACH", &filter);
                    out.push(format!(
                        "Effect::DealDamageEach {{ amount: {n}, filter: &{filter} }}"
                    ));
                }
                if let Some(players) = p.take("ValidPlayers") {
                    let who = self.player_rel(Some(&players))?;
                    out.push(format!(
                        "Effect::DealDamage {{ amount: {n}, target: TargetSpec::Player({who}) }}"
                    ));
                }
                if out.is_empty() {
                    return None;
                }
                if threshold_dmg.is_some() {
                    vec![format!(
                        "Effect::IfCondition {{ condition: Condition::GraveyardCountAtLeast(7), then: &[{}], otherwise: &[] }}",
                        out.join(", ")
                    )]
                } else {
                    out
                }
            }
            "Regenerate" => {
                // Bare `AB$ Regenerate` is "regenerate CARDNAME" — 181 of
                // the reference's 275 lines writing this API name no target
                // at all — so the absent target is the source and not a
                // missing one, the same reading `Untap` makes two arms
                // below. `Defined$` names something else entirely (the
                // enchanted creature, a remembered object; 33 lines) and is
                // refused rather than guessed at, which leaves the 62 that
                // carry a `ValidTgts$` as the targeted half.
                match p.take("Defined").as_deref() {
                    None => {}
                    Some("Self") if target.is_none() && !self.on_a_spell => {}
                    Some("Targeted" | "ParentTarget")
                        if !targets_here
                            && target.is_some_and(|t| t.starts_with("TargetSpec::Object(")) => {}
                    // "Regenerate enchanted creature" (Regeneration): the
                    // Aura's host, which the filter binds to the source.
                    Some("Enchanted" | "Equipped") if target.is_none() => {
                        return Some(vec![
                            "Effect::RegenerateAll { filter: &Filter::AttachedToBySource }"
                                .to_string(),
                        ]);
                    }
                    Some(def) if !targets_here && def.starts_with("Valid ") => {
                        let valid = def.strip_prefix("Valid ")?.trim();
                        if valid.contains("targetedBy") && (!prior_target_used || target.is_none())
                        {
                            return None;
                        }
                        if p.has("RegenerationAbility") {
                            return None;
                        }
                        let expr = self.filter_expr(valid)?;
                        let filter_name = self.body.filter_static("REGENERATE", &expr);
                        return Some(vec![format!(
                            "Effect::RegenerateAll {{ filter: &{filter_name} }}"
                        )]);
                    }
                    Some(_) => return None,
                }
                match target {
                    Some(t) => vec![format!("Effect::regenerate({t})")],
                    None => vec!["Effect::regenerate(TargetSpec::ThisObject)".to_string()],
                }
            }
            "ControlPlayer" => {
                if target != Some("TargetSpec::Player(PlayerRel::Chosen)") {
                    return None;
                }
                vec!["Effect::ControlPlayerNextTurn { player: PlayerRel::Chosen }".to_string()]
            }
            "Play" => self.play_effect(p, target, targets_here, targets_a_player)?,
            "Token" => self.token_effect(p, target, targets_a_player)?,
            "Investigate" => self.investigate_effect(p, targets_a_player)?,
            "Animate" => {
                let saved_p = p.clone();
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                let Some(effs) = self.animate_effect(p, target) else {
                    let animate_unclaimed = self.unclaimed.borrow().clone();
                    *p = saved_p;
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                    if let Some(effs) =
                        self.set_pt_by_count_filter_effect(false, p, target, single_target)
                    {
                        return Some(effs);
                    }
                    *self.unclaimed.borrow_mut() = animate_unclaimed;
                    return None;
                };
                if !single_target && target.is_some() {
                    effs.into_iter()
                        .map(|eff| Self::continuous_this_to_modify_targets(&eff))
                        .collect::<Option<Vec<_>>>()?
                } else {
                    effs
                }
            }
            "Debuff" => self.debuff_effect(p, target)?,
            "AnimateAll"
                if target.is_none()
                    && p.peek("ValidCards") == Some("Creature.OppCtrl")
                    && p.peek("RemoveKeywords") == Some("Hexproof & Shroud")
                    && p.peek("CantHaveKeyword") == Some("Hexproof & Shroud") =>
            {
                p.take("ValidCards");
                p.take("RemoveKeywords");
                p.take("CantHaveKeyword");
                vec!["Effect::continuous(&Filter::OPPONENT_CREATURE, Modifier::CantHaveKeywords(KeywordSet::HEXPROOF.union(KeywordSet::SHROUD)), Duration::UntilEndOfTurn)".to_string()]
            }
            "AnimateAll" => {
                let saved_p = p.clone();
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                if let Some(effs) = self.animate_all_effect(p, target) {
                    effs
                } else {
                    let animate_unclaimed = self.unclaimed.borrow().clone();
                    *p = saved_p;
                    *self.unclaimed.borrow_mut() = saved_unclaimed;
                    self.body.statics.truncate(saved_statics_len);
                    if let Some(effs) =
                        self.set_pt_by_count_filter_effect(true, p, target, single_target)
                    {
                        effs
                    } else {
                        *self.unclaimed.borrow_mut() = animate_unclaimed;
                        return None;
                    }
                }
            }
            "Pump" if p.peek("KW") == Some("Protection from everything") => {
                self.everything_protection(p)?
            }
            "Phases" => self.phase_effect(p, target, targets_here)?,
            "CopyPermanent" => {
                self.copy_permanent_effect(p, target, targets_here, targets_a_player)?
            }
            "Clone" => self.become_copy_effect(p, target, targets_here, false)?,
            "Pump" => self
                .wave29b_pump_effect(p, aimed, target, false)
                .or_else(|| self.pump_vanishing_effect(p, aimed))
                .or_else(|| self.pump_effect(p, aimed, false))?,
            "PumpAll" => {
                self.pump_all_effect(p, target, targets_here, targets_a_player, prior_target_used)?
            }
            "Effect" => {
                let snapshot = p.clone();
                let saved_unclaimed = self.unclaimed.borrow().clone();
                let saved_statics_len = self.body.statics.len();
                if let Some(effects) = self.lane_faults_player_cant_attack(p, target) {
                    effects
                } else if let Some(effects) = self.static_effect(p, target) {
                    if targets_here && !single_target {
                        Self::lane_targets_modify_each(effects)
                    } else {
                        effects
                    }
                } else {
                    p.clone_from(&snapshot);
                    self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
                    self.body.statics.truncate(saved_statics_len);
                    if let Some(effects) = self.wave3_effect_api(p, target) {
                        effects
                    } else {
                        p.clone_from(&snapshot);
                        self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
                        self.body.statics.truncate(saved_statics_len);
                        if let Some(effects) = self.grant_linked_exile_permission_effect(p, target)
                        {
                            effects
                        } else if target.is_none() && snapshot.peek("ReplacementEffects").is_some()
                        {
                            p.clone_from(&snapshot);
                            self.unclaimed.borrow_mut().clone_from(&saved_unclaimed);
                            self.body.statics.truncate(saved_statics_len);
                            if let Some(effects) =
                                self.wave30d_effect_remember_valid_prevention(p, target)
                            {
                                effects
                            } else {
                                *p = Params::default();
                                *self.unclaimed.borrow_mut() = saved_unclaimed;
                                self.body.statics.truncate(saved_statics_len);
                                let mut dummy_chain = Chain::default();
                                self.prevention_effect_shield(snapshot, &mut dummy_chain)?
                            }
                        } else {
                            return None;
                        }
                    }
                }
            }
            "MustBlock" => {
                if !targets_here || !target.is_some_and(|t| t.starts_with("TargetSpec::Object(")) {
                    return None;
                }
                let this_combat_only = match p.take("Duration").as_deref() {
                    None | Some("UntilEndOfTurn") => false,
                    Some("UntilEndOfCombat") => true,
                    Some(_) => return None,
                };
                let attacker = match p.take("DefinedAttacker").as_deref() {
                    None if !self.on_a_spell => "TargetSpec::ThisObject",
                    Some("TriggeredAttacker" | "TriggeredAttackerLKICopy")
                        if self.trigger_mode.as_deref() == Some("Attacks") =>
                    {
                        "TargetSpec::EventObject"
                    }
                    _ => return None,
                };
                if attacker == "TargetSpec::ThisObject" && this_combat_only {
                    vec!["Effect::MustBlockSourceIfAbleThisCombat".to_string()]
                } else {
                    vec![format!(
                        "Effect::MustBlockIfAble {{ blocker: {aimed}, attacker: {attacker}, \
                         this_combat_only: {this_combat_only} }}"
                    )]
                }
            }
            "GainControl" => {
                if let Some(effs) = self.wave18c_gain_control_special(p, target, targets_a_player) {
                    effs
                } else {
                    self.gain_control_effect(p, target, targets_here, targets_a_player)?
                }
            }
            "BecomesBlocked" => self.wave18c_becomes_blocked(p, target)?,
            "Shuffle" => {
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                vec![format!("Effect::ShuffleLibrary {{ who: {who} }}")]
            }
            "ChangeZone" => {
                if let Some(effs) = self.lane_filter_search_each(p, targets_here) {
                    effs
                } else if let Some(effs) = self
                    .wave18c_put_self_on_bottom(p)
                    .or_else(|| self.wave29_zones_shuffle_self_from_stack(p))
                {
                    effs
                } else if let Some(effs) = self.wave29_zones_change_zone_with_at_eot(
                    p,
                    target,
                    targets_here,
                    single_target,
                    prior_target_used,
                ) {
                    effs
                } else {
                    self.change_zone_with_prior(
                        p,
                        target,
                        targets_here,
                        single_target,
                        prior_target_used,
                    )?
                }
            }
            "ChangeZoneAll" => self.shuffle_into_library_with_prior(
                p,
                target,
                targets_a_player,
                prior_target_used,
            )?,
            // "Look at the top three cards of target player's library and
            // put them back in any order. You may have that player shuffle"
            // (Natural Selection). The ability's controller looks and
            // decides; a count the player announced is refused.
            "RearrangeTopOfLibrary" => {
                let count: u8 = p.take("NumCards")?.parse().ok()?;
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                let mut effects = vec![if who == "PlayerRel::You" {
                    format!("Effect::ReorderTopLibrary {{ count: {count} }}")
                } else {
                    format!("Effect::ReorderTopLibraryOf {{ who: {who}, count: {count} }}")
                }];
                match p.take("MayShuffle").as_deref() {
                    None => {}
                    Some("True") => effects.push(format!(
                        "Effect::MayDo {{ effects: &[Effect::ShuffleLibrary {{ who: {who} }}] }}"
                    )),
                    Some(_) => return None,
                }
                effects
            }
            "Sacrifice" => self.sacrifice_effect(p, target, targets_a_player)?,
            // "Tap enchanted creature" (Paralyze): the host, and not a
            // target.
            // "Tap all lands target player controls" (Mana Short): the
            // permanents of the players `Defined$` names, or of the line's
            // own player target. Without either it is every matching
            // permanent, `TapAll`, and the line must target nothing, for
            // a target it never uses is not a card.
            "TapAll" => {
                let filter = self.filter_expr(&p.take("ValidCards")?)?;
                let defined = p.take("Defined");
                if defined.is_none() && !targets_a_player {
                    if targets_here || (target.is_some() && !prior_target_used) {
                        return None;
                    }
                    return Some(vec![format!("Effect::TapAll {{ filter: &{filter} }}")]);
                }
                let who =
                    self.wave11_player_of_line(defined.as_deref(), target, targets_a_player)?;
                vec![format!(
                    "Effect::TapAllOf {{ who: {who}, filter: &{filter} }}"
                )]
            }
            // "That player loses all unspent mana" (CR 106.4).
            "DrainMana" => {
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                vec![format!("Effect::LoseUnspentMana {{ who: {who} }}")]
            }
            // "You may tap or untap target artifact, creature, or land"
            // (Twiddle): one of the two choices always does nothing, so
            // the choice is a yes or a no (`Effect::ToggleTapTarget`).
            "TapOrUntap" if target.is_some() && p.take("Defined").is_none() => {
                vec!["Effect::MayDo { effects: &[Effect::ToggleTapTarget] }".to_string()]
            }
            "Tap" => {
                if !targets_here
                    && p.has("CardChoices")
                    && !p.has("Defined")
                    && !p.has("Optional")
                    && !p.has("Max")
                    && !p.has("Min")
                    && p.peek("AnyNumber") == Some("True")
                {
                    let choices = p.peek("CardChoices")?.trim().to_string();
                    if choices.contains("targetedBy") {
                        return None;
                    }
                    if let Some(ca) = p.peek("ChoiceAmount") {
                        let valid_ca = ca.trim().strip_prefix("Count$Valid ")?;
                        if valid_ca != choices && !Self::same_valid_atoms(valid_ca, &choices) {
                            return None;
                        }
                    }
                    let expr = self.filter_expr(&choices)?;
                    p.take("CardChoices");
                    p.take("AnyNumber");
                    p.take("ChoiceAmount");
                    let filter_name = self.body.filter_static("TAP_CHOICE", &expr);
                    // `then` runs once, with the first of the chosen as its
                    // event object: each of them is tapped in its own round.
                    return Some(vec![format!(
                        "Effect::ChooseCardEx {{ chooser: PlayerRel::You, zone: ChooseZone::Battlefield, filter: &{filter_name}, min: 0, max: Amount::Fixed(255), reveal_chosen: false, movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, then: &[Effect::RepeatEachObject {{ zone: ZoneSel::Battlefield, filter: &Filter::Any, only_found: true, then: &[Effect::TapEventObject] }}], for_unchosen: &[] }}"
                    )]);
                }
                match (p.take("Defined").as_deref(), target) {
                    (None, Some(t))
                        if t.starts_with("TargetSpec::Object(")
                            || t.starts_with("TargetSpec::ObjectOfEachOpponent(") =>
                    {
                        vec!["Effect::TapTarget".to_string()]
                    }
                    (None, None) | (Some("Self"), _) => vec!["Effect::TapSelf".to_string()],
                    (Some("Targeted" | "ParentTarget"), Some(t))
                        if t.starts_with("TargetSpec::Object(")
                            || t.starts_with("TargetSpec::ObjectOfEachOpponent(") =>
                    {
                        vec!["Effect::TapTarget".to_string()]
                    }
                    (Some("Enchanted" | "Equipped"), _) => {
                        vec!["Effect::TapAll { filter: &Filter::AttachedToBySource }".to_string()]
                    }
                    (Some(def), None) if self.is_event_object_defined(def) => {
                        vec!["Effect::TapEventObject".to_string()]
                    }
                    _ => return None,
                }
            }
            // `AB$ Untap` with no `ValidTgts$` is the source, not a target
            // — Basalt Monolith's "{3}: Untap this artifact". Read as
            // `UntapTarget` it would walk an empty `res.targets` and untap
            // nothing at all, which is a card that compiles, claims
            // `Implemented` and does nothing. Nothing in the pool was
            // written that way (asserted in `untap_tests`); it was one
            // reference script away from being.
            "Untap" if p.peek("UntapUpTo") == Some("True") && !p.has("Optional") => {
                if targets_here || (target.is_some() && !prior_target_used) {
                    return None;
                }
                let raw_type = p
                    .peek("UntapType")
                    .unwrap_or("Permanent")
                    .trim()
                    .to_string();
                if raw_type.contains("targetedBy") {
                    return None;
                }
                let count = p
                    .peek("Amount")
                    .unwrap_or("1")
                    .trim()
                    .parse::<u8>()
                    .ok()
                    .filter(|&n| n >= 1)?;
                if !matches!(p.peek("Defined"), None | Some("You")) {
                    return None;
                }
                let expr = self.filter_expr(&raw_type)?;
                p.take("UntapUpTo");
                p.take("IsCurse");
                p.take("Defined");
                p.take("UntapType");
                p.take("Amount");
                let filter = self.body.filter_static("UNTAP_UP_TO", &expr);
                vec![format!(
                    "Effect::UntapChosen {{ filter: &{filter}, count: {count} }}"
                )]
            }
            "Untap" => {
                p.take("IsCurse");
                match (p.take("Defined").as_deref(), target) {
                    (None, Some(t))
                        if t.starts_with("TargetSpec::Object(")
                            || t.starts_with("TargetSpec::ObjectOfEachOpponent(") =>
                    {
                        vec!["Effect::UntapTarget".to_string()]
                    }
                    (Some("Targeted" | "ParentTarget"), Some(t))
                        if t.starts_with("TargetSpec::Object(")
                            || t.starts_with("TargetSpec::ObjectOfEachOpponent(") =>
                    {
                        vec!["Effect::UntapTarget".to_string()]
                    }
                    (None, None) | (Some("Self"), _) => vec!["Effect::UntapSelf".to_string()],
                    // "Untap enchanted creature" (Instill Energy).
                    (Some("Enchanted" | "Equipped"), _) => {
                        vec!["Effect::UntapAll { filter: &Filter::AttachedToBySource }".to_string()]
                    }
                    (Some("Remembered"), _)
                        if !targets_here && (target.is_none() || prior_target_used) =>
                    {
                        vec!["Effect::UntapAll { filter: &Filter::IsRemembered }".to_string()]
                    }
                    (Some(def), None) if self.is_event_object_defined(def) => {
                        vec!["Effect::UntapAll { filter: &Filter::Reference }".to_string()]
                    }
                    _ => return None,
                }
            }
            "UntapAll" => {
                if targets_here || (target.is_some() && !prior_target_used) {
                    return None;
                }
                let valid = p.take("ValidCards")?;
                if target == Some("TargetSpec::Player(PlayerRel::Chosen)")
                    && valid.contains("TargetedPlayerCtrl")
                {
                    self.wave28d_untap_all_targeted_player(&valid)?
                } else {
                    let expr = self.filter_expr(&valid)?;
                    let name = self.body.filter_static("UNTAP_ALL", &expr);
                    vec![format!("Effect::UntapAll {{ filter: &{name} }}")]
                }
            }
            "RemoveFromCombat" => match (p.take("Defined").as_deref(), target) {
                (None | Some("Self"), None) => {
                    vec!["Effect::RemoveTargetFromCombat { unblock: false }".to_string()]
                }
                (Some(def), None) if self.is_event_object_defined(def) => {
                    vec!["Effect::RemoveEventObjectFromCombat { unblock: false }".to_string()]
                }
                (defined, target) => {
                    self.wave29_top_remove_from_combat_targeted(defined, target)?
                }
            },
            // A fixed single skip owed by the resolving ability's controller.
            // Other players and counts are not represented by SkipNextTurn.
            "SkipTurn" => {
                if target.is_some()
                    || targets_a_player
                    || p.take("NumTurns").as_deref() != Some("1")
                    || p.take("Defined").as_deref() != Some("You")
                {
                    return None;
                }
                vec!["Effect::SkipNextTurn".to_string()]
            }
            "Planeswalk" if target.is_none() && !targets_a_player => {
                vec!["Effect::Planeswalk".to_string()]
            }
            // "Take an extra turn after this one" (Time Walk; CR 500.7).
            // One turn, and yours: another count or another player is a
            // different sentence.
            "AddTurn" => {
                let turns = p
                    .take("NumTurns")
                    .and_then(|s| s.trim().parse::<usize>().ok())
                    .filter(|&n| (1..=4).contains(&n))?;
                if (turns > 1 && (target.is_some() || targets_a_player))
                    || !matches!(p.take("Defined").as_deref(), None | Some("You"))
                {
                    return None;
                }
                if p.has("ExtraTurnDelayedTrigger") {
                    if turns != 1 || target.is_some() || targets_a_player {
                        return None;
                    }
                    let ruled = self.turn_with_rules(p);
                    vec![match ruled {
                        Some((turn, rest)) => {
                            *p = rest;
                            turn
                        }
                        None => self.turn_with_end_step(p)?,
                    }]
                } else {
                    vec!["Effect::TakeExtraTurn".to_string(); turns]
                }
            }
            "ProtectionAll" => {
                if target.is_some() || targets_a_player || p.has("Defined") || p.has("ValidPlayers")
                {
                    return None;
                }
                let valid = p.take("ValidCards")?;
                let expr = self.filter_expr(&valid)?;
                let filter = self.body.filter_static("PROT", &expr);
                let duration = match p.take("Duration").as_deref() {
                    None => "Duration::UntilEndOfTurn",
                    Some("Permanent") => "Duration::Indefinitely",
                    Some(_) => return None,
                };
                match p.take("Gains").as_deref() {
                    Some("Choice") => {
                        if duration != "Duration::UntilEndOfTurn"
                            || p.take("Choices").as_deref() != Some("AnyColor")
                        {
                            return None;
                        }
                        vec![
                            "Effect::ChooseColor".to_string(),
                            format!(
                                "Effect::GrantProtectionFromChosenColorUntilEot {{ filter: &{filter} }}"
                            ),
                        ]
                    }
                    Some(gains) => {
                        let mut out = Vec::new();
                        for part in gains.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                            let from =
                                self.protection_filter(&format!("Protection from {part}"))?;
                            out.push(format!(
                                "Effect::continuous(&{filter}, Modifier::ProtectionFrom(&{from}), {duration})"
                            ));
                        }
                        if out.is_empty() {
                            return None;
                        }
                        out
                    }
                    None => return None,
                }
            }
            "Protection" => {
                match (p.take("Defined").as_deref(), target) {
                    (None | Some("Targeted"), Some(_)) => {}
                    (None | Some("Self"), None) if !self.on_a_spell => {}
                    _ => return None,
                }
                let duration = match p.take("Duration").as_deref() {
                    None => "Duration::UntilEndOfTurn",
                    Some("Permanent") => "Duration::Indefinitely",
                    Some(_) => return None,
                };
                let effs = self.wave30_top_protection_effect(p, duration)?;
                if !single_target && target.is_some() {
                    effs.into_iter()
                        .map(|eff| Self::continuous_this_to_modify_targets(&eff))
                        .collect::<Option<Vec<_>>>()?
                } else {
                    effs
                }
            }
            "Counter" => self.wave29_modal_mana_counter_effect(p, target, targets_here)?,
            "ChangeX" => self.x_becomes(p, target)?,
            "Attach" => {
                if p.peek("Move") == Some("True")
                    && p.has("Choices")
                    && ((p.peek("Object") == Some("Targeted") && targets_here)
                        || (p.peek("Object") == Some("ParentTarget") && !targets_here))
                    && let Some(tgt) = target.filter(|t| t.starts_with("TargetSpec::Object("))
                {
                    p.take("Object");
                    return Some(vec![self.parse_move_attachment_step(p, tgt, &[])?]);
                }
                let optional = match p.take("Optional").as_deref() {
                    None | Some("False") => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                if let Some(effs) = self.attach_extended_effect(p, target, flags, optional) {
                    return Some(effs);
                }
                if p.has("Choices")
                    || p.peek("Object")
                        .is_some_and(|o| o.starts_with("Valid ") || o == "ThisTargetedCard")
                {
                    return self.wave27b_attach_effect(p, target, targets_here, optional);
                }
                match (p.take("Object").as_deref(), p.take("Defined").as_deref()) {
                    (None | Some("Self"), Some(def)) => {
                        if optional || target.is_some() {
                            return None;
                        }
                        if self.is_event_object_defined(def) {
                            vec![
                                "Effect::AttachSelf { target: TargetSpec::EventObject }"
                                    .to_string(),
                            ]
                        } else {
                            let rel = self.wave11_trigger_player_rel(def)?;
                            vec![format!(
                                "Effect::AttachSelf {{ target: TargetSpec::Player({rel}) }}"
                            )]
                        }
                    }
                    (None | Some("Self"), None) => {
                        let tgt = target.filter(|t| t.starts_with("TargetSpec::Object("))?;
                        if !targets_here {
                            return None;
                        }
                        if optional {
                            if self.on_a_spell || !single_target {
                                return None;
                            }
                            vec![
                                "Effect::AttachSlot { object: TargetSlot::This, to: TargetSlot::First, optional: true }"
                                    .to_string(),
                            ]
                        } else {
                            vec![format!("Effect::AttachSelf {{ target: {tgt} }}")]
                        }
                    }
                    (Some("Targeted"), Some("Self")) => {
                        if self.on_a_spell
                            || !targets_here
                            || !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
                        {
                            return None;
                        }
                        vec![format!(
                            "Effect::AttachSlot {{ object: TargetSlot::First, to: TargetSlot::This, optional: {optional} }}"
                        )]
                    }
                    (Some("ParentTarget"), Some("Self")) => {
                        if self.on_a_spell
                            || targets_here
                            || prior_target_used
                            || !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
                        {
                            return None;
                        }
                        vec![format!(
                            "Effect::AttachSlot {{ object: TargetSlot::First, to: TargetSlot::This, optional: {optional} }}"
                        )]
                    }
                    _ => return None,
                }
            }
            "Poison" => {
                let n = self.amount_or_count_ext(&p.take("Num")?)?;
                let who = self.wave11_player_of_line(
                    p.take("Defined").as_deref(),
                    target,
                    targets_a_player,
                )?;
                vec![format!("Effect::Poison {{ who: {who}, amount: {n} }}")]
            }
            "Goad" => self.goad_effect(p, target, targets_a_player)?,
            "Connive" => self.connive_effect(p, target, targets_here, single_target)?,
            "Explore" => self.explore_effect(p, target, targets_here, single_target)?,
            "Discover" => self.discover_effect(p, target, targets_here, prior_target_used)?,
            "SetLife" => self.set_life_effect(p, target, targets_a_player, prior_target_used)?,
            "WinsGame" => {
                if target.is_some() || p.take("Defined").as_deref() != Some("You") {
                    return None;
                }
                vec!["Effect::WinGame".to_string()]
            }
            _ => return None,
        })
    }

    pub(super) fn collect_counter_specs<'a>(
        codes: &'a str,
        amount: &str,
    ) -> Result<Vec<(String, String)>, &'a str> {
        let fixed_base = amount
            .strip_prefix("Amount::Fixed(")
            .and_then(|s| s.strip_suffix(')'))
            .and_then(|s| s.parse::<u32>().ok());
        let mut out: Vec<(String, String)> = Vec::new();
        let mut fixed_counts: Vec<(String, u32)> = Vec::new();
        for raw in codes.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let Some(kind) = counter_kind(raw) else {
                return Err(raw);
            };
            if let Some(base) = fixed_base {
                if let Some((_, count)) = fixed_counts.iter_mut().find(|(k, _)| *k == kind) {
                    *count = count.checked_add(base).ok_or(raw)?;
                } else {
                    fixed_counts.push((kind, base));
                }
            } else {
                out.push((kind, amount.to_string()));
            }
        }
        if fixed_base.is_some() {
            if fixed_counts.is_empty() {
                return Err(codes);
            }
            Ok(fixed_counts
                .into_iter()
                .map(|(k, n)| (k, format!("Amount::Fixed({n})")))
                .collect())
        } else if out.is_empty() {
            Err(codes)
        } else {
            Ok(out)
        }
    }

    fn connive_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
    ) -> Option<Vec<String>> {
        if let Some(effects) = self.lane_effects_connive_named(p, target, targets_here) {
            return Some(effects);
        }
        let defined = p.take("Defined");
        let player_only_target = target.is_some_and(|t| {
            matches!(
                t,
                "TargetSpec::AnyPlayer"
                    | "TargetSpec::AnyOpponent"
                    | "TargetSpec::PlayerWhoAttackedThisTurn"
                    | "TargetSpec::ActiveOpponent"
            ) || t.starts_with("TargetSpec::Player(")
                || t.starts_with("TargetSpec::OpponentWithMoreThan")
        });
        let ok = match defined.as_deref() {
            None if targets_here => {
                single_target && target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            }
            Some("Targeted" | "ParentTarget") if !targets_here => {
                single_target && target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            }
            None | Some("Self") if !targets_here => {
                !self.on_a_spell && (target.is_none() || player_only_target)
            }
            _ => false,
        };
        if !ok {
            return None;
        }
        let amount = match p.take("ConniveNum").as_deref() {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self.amount_or_count_ext(raw)?,
        };
        Some(vec![format!("Effect::Connive {{ amount: {amount} }}")])
    }

    fn explore_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        single_target: bool,
    ) -> Option<Vec<String>> {
        let defined = p.take("Defined");
        let subject = match defined.as_deref() {
            None if targets_here => {
                if !single_target {
                    return None;
                }
                let tgt = target.filter(|t| t.starts_with("TargetSpec::Object("))?;
                tgt.to_string()
            }
            Some("Targeted" | "ParentTarget") if !targets_here => {
                if !single_target {
                    return None;
                }
                let tgt = target.filter(|t| t.starts_with("TargetSpec::Object("))?;
                tgt.to_string()
            }
            None | Some("Self") if !targets_here && !self.on_a_spell => {
                "TargetSpec::ThisObject".to_string()
            }
            Some(def)
                if !targets_here
                    && !matches!(
                        self.trigger_mode.as_deref(),
                        Some("SpellCast" | "SpellCastOrCopy")
                    )
                    && self.is_event_object_defined(def) =>
            {
                "TargetSpec::EventObject".to_string()
            }
            _ => return None,
        };
        if let Some(raw) = p.peek("Num").map(str::to_string)
            && raw.trim().parse::<u32>().is_err()
        {
            // "It explores X times": once more for every one of a number that
            // is worked out as the instruction begins.
            p.take("Num");
            let times = self.amount_or_count_ext(&raw)?;
            return Some(vec![format!(
                "Effect::Repeat {{ times: {times}, effects: &[Effect::Explore {{ target: {subject} }}] }}"
            )]);
        }
        let times: usize = match p.take("Num").as_deref() {
            None => 1,
            Some(raw) => raw
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|&n| (1..=4).contains(&n))?,
        };
        Some(vec![
            format!("Effect::Explore {{ target: {subject} }}");
            times
        ])
    }

    fn discover_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        if targets_here || (target.is_some() && !prior_target_used) {
            return None;
        }
        let who = p.take("Defined").filter(|who| who != "You");
        if let Some(who) = who {
            // "Then that player discovers X": the owner or the controller of
            // the target, as it last was.
            let who = self.wave11_player_of_line(Some(&who), target, false)?;
            let raw = p.take("Num")?;
            let amount = self.amount_or_count_ext(&raw)?;
            let discover = format!("Effect::DiscoverAmount {{ mana_value: {amount} }}");
            return Self::lane_effects_as_player(who, &amount, &discover).map(|one| vec![one]);
        }
        let raw = p.take("Num")?;
        if let Ok(n) = raw.trim().parse::<u8>() {
            return Some(vec![format!("Effect::Discover {{ mana_value: {n} }}")]);
        }
        let amount = self.amount_or_count_ext(&raw)?;
        Some(vec![format!(
            "Effect::DiscoverAmount {{ mana_value: {amount} }}"
        )])
    }

    fn set_life_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        prior_target_used: bool,
    ) -> Option<Vec<String>> {
        p.take("IsCurse");
        let raw = p.take("LifeAmount")?;
        let defined = p.take("Defined");
        let who = if defined.is_none() && !targets_a_player {
            if target.is_some() && !prior_target_used {
                return None;
            }
            "PlayerRel::You"
        } else {
            self.wave11_player_of_line(defined.as_deref(), target, targets_a_player)?
        };
        let amount = match self.lane_effects_life_total(&raw, who, defined.as_deref()) {
            Some(amount) => amount,
            None => self.amount_or_count_ext(&raw)?,
        };
        Some(vec![format!(
            "Effect::SetLifeTotal {{ who: {who}, amount: {amount} }}"
        )])
    }

    pub(super) fn is_power_of(&self, raw: &str, expected: &[&str]) -> bool {
        let resolved = self
            .svars
            .get(raw.trim())
            .map_or(raw.trim(), String::as_str)
            .trim();
        expected.contains(&resolved)
    }

    fn fight_effect(
        &self,
        p: &mut Params,
        second_target: bool,
        same_line_pair: bool,
    ) -> Option<Vec<String>> {
        let may = match p.take("OptionalDecider").as_deref() {
            None => false,
            Some("You") => true,
            Some(_) => return None,
        };
        let (fighter, foe) = if second_target {
            if same_line_pair {
                if p.take("Defined").is_some() {
                    return None;
                }
            } else if p.take("Defined").as_deref() != Some("ParentTarget") {
                return None;
            }
            ("TargetSlot::First", "TargetSlot::Second")
        } else {
            let fighter = match p.take("Defined").as_deref() {
                Some("Self") if !self.on_a_spell => "TargetSlot::This",
                Some("TriggeredCardLKICopy" | "TriggeredCard")
                    if self.is_etb_self_trigger || self.trigger_self_etb_kicked =>
                {
                    "TargetSlot::This"
                }
                Some("TriggeredTargetLKICopy" | "TriggeredTarget") if self.trigger_is_self => {
                    "TargetSlot::This"
                }
                other => self.values_fighter(other)?,
            };
            (fighter, "TargetSlot::First")
        };
        let effect = format!("Effect::Fight {{ fighter: {fighter}, foe: {foe} }}");
        Some(if may {
            vec![format!("Effect::MayDo {{ effects: &[{effect}] }}")]
        } else {
            vec![effect]
        })
    }

    fn bite_effect(&self, p: &mut Params) -> Option<Vec<String>> {
        if p.take("Defined").is_some() || p.take("DamageSource").as_deref() != Some("ParentTarget")
        {
            return None;
        }
        let num_dmg = p.take("NumDmg")?;
        if !self.is_power_of(
            &num_dmg,
            &["ParentTargeted$CardPower", "Targeted$CardPower"],
        ) {
            return None;
        }
        let may = match p.take("OptionalDecider").as_deref() {
            None => false,
            Some("You") => true,
            Some(_) => return None,
        };
        let effect = if p.has("ExcessDamage") {
            Self::values_bite_excess(p)?.to_string()
        } else {
            "Effect::DamageEqualToPower { dealer: TargetSlot::First, to: TargetSlot::Second }"
                .to_string()
        };
        Some(if may {
            vec![format!("Effect::MayDo {{ effects: &[{effect}] }}")]
        } else {
            vec![effect]
        })
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn copy_spell_ability_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        // CR 111.10 / CR 111.13: a cast trigger whose Oracle creates a token
        // copy directly on the battlefield (e.g. Osgood, Operation Double) is
        // not a stack spell copy (`Effect::CopySpellOrAbility`).
        let oracle_lower = self.oracle.to_ascii_lowercase();
        if oracle_lower.contains("create a token that's a copy")
            && !oracle_lower.contains("copy target")
            && !oracle_lower.contains("copy that spell")
            && !oracle_lower.contains("copy it")
        {
            if !targets_here
                && target.is_none()
                && self.trigger_mode.as_deref() == Some("SpellCast")
                && p.take("Defined").as_deref() == Some("TriggeredSpellAbility")
                && p.take("NonLegendary").as_deref() == Some("True")
                && oracle_lower
                    .contains("create a token that's a copy of it, except it isn't legendary")
                && p.exhausted()
            {
                return Some(vec![
                    "Effect::CreateTokenCopy { target: TargetSpec::EventObject, \
                     controller: PlayerRel::You, amount: Amount::Fixed(1), \
                     mods: &[CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)], tapped: false, \
                     attacking: false, haste_until_eot: false, cleanup: CopyCleanup::None }"
                        .to_string(),
                ]);
            }
            return self.deny(
                "`CopySpellAbility` on a card whose Oracle creates a token copy directly"
                    .to_string(),
            );
        }
        if let Some(effs) = self.wave29c_copy_spell_ability_special(p, target, targets_here) {
            return Some(effs);
        }
        if !matches!(p.take("Secondary").as_deref(), None | Some("True")) {
            return None;
        }
        let may_choose = match p.take("MayChooseTarget").as_deref() {
            Some("True") => true,
            Some("False") => false,
            None => {
                let lower = self.oracle.to_ascii_lowercase();
                if lower.contains("you may choose new targets")
                    || lower.contains("may choose new targets for")
                {
                    true
                } else if lower.contains("choose new target") {
                    return None;
                } else {
                    false
                }
            }
            Some(_) => return None,
        };
        p.take("UnlessAI");
        let mut optional = match p.take("Optional").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let controller = self.player_of_line(p.take("Controller").as_deref(), target, false)?;
        if !optional
            && controller != "PlayerRel::You"
            && self
                .oracle
                .to_ascii_lowercase()
                .contains("they may copy this spell")
        {
            optional = true;
        }
        let mods = self.copy_mods(p, false)?;
        let target_type = p.take("TargetType");
        let defined = p.take("Defined");
        let raw_num = p.take("NumCopies").or_else(|| p.take("Amount"));
        let plain_small = raw_num
            .as_deref()
            .and_then(|r| usize::try_from(self.plain_num(r)?).ok())
            .filter(|&n| (1..=4).contains(&n));
        let is_legacy = may_choose
            && controller == "PlayerRel::You"
            && mods.is_empty()
            && (raw_num.is_none() || plain_small.is_some());
        if is_legacy
            && let Some((effect, n)) = self.legacy_copy_spell_ability(
                target_type.as_deref(),
                defined.as_deref(),
                raw_num.as_deref(),
                plain_small.unwrap_or(1),
                target,
                targets_here,
            )
        {
            let copies = vec![effect; n];
            return Some(if optional {
                vec![format!(
                    "Effect::MayDo {{ effects: &[{}] }}",
                    copies.join(", ")
                )]
            } else {
                copies
            });
        }
        let amount = match raw_num.as_deref() {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self
                .wave29c_copy_spell_amount(raw)
                .or_else(|| self.amount_or_count_ext(raw))?,
        };
        let stack_target = target.filter(|t| {
            t.starts_with("TargetSpec::Spell(")
                || t.starts_with("TargetSpec::AbilityOnStack(")
                || t.starts_with("TargetSpec::SpellOrAbility(")
        });
        let copy_target = match (target_type.as_deref(), defined.as_deref()) {
            (
                Some(
                    "Spell"
                    | "Activated"
                    | "Activated,Triggered"
                    | "Triggered,Activated"
                    | "Activated.YouCtrl,Triggered.YouCtrl"
                    | "Triggered.YouCtrl,Activated.YouCtrl"
                    | "Triggered"
                    | "Triggered.YouCtrl"
                    | "Activated.YouCtrl"
                    | "Spell,Activated,Triggered"
                    | "Activated,Triggered,Spell"
                    | "Spell,Triggered,Activated",
                ),
                None,
            ) if targets_here => stack_target?.to_string(),
            (None, Some("Targeted" | "ParentTarget")) => stack_target?.to_string(),
            (None, Some("TriggeredSpellAbility"))
                if matches!(
                    self.trigger_mode.as_deref(),
                    Some("SpellCast" | "SpellCastOrCopy" | "LoyaltyAbilityActivated")
                ) && !targets_here
                    && target.is_none() =>
            {
                "TargetSpec::EventObject".to_string()
            }
            (None, Some("Parent")) if self.on_a_spell && !targets_here => {
                "TargetSpec::ThisObject".to_string()
            }
            _ => return None,
        };
        let effect = format!(
            "Effect::CopySpellOrAbility {{ target: {copy_target}, controller: {controller}, \
             amount: {amount}, mods: &[{}], may_choose_new_targets: {may_choose} }}",
            mods.join(", ")
        );
        Some(vec![Self::wrap_optional_copy_for(
            optional, controller, effect,
        )?])
    }

    fn wrap_optional_copy_for(optional: bool, controller: &str, effect: String) -> Option<String> {
        if !optional {
            return Some(effect);
        }
        if controller == "PlayerRel::You" {
            return Some(format!("Effect::MayDo {{ effects: &[{effect}] }}"));
        }
        matches!(
            controller,
            "PlayerRel::Chosen"
                | "PlayerRel::ControllerOfTarget"
                | "PlayerRel::ControllerOfEvent"
                | "PlayerRel::TargetPlayerOrController"
                | "PlayerRel::EventPlayer"
                | "PlayerRel::DefendingPlayer"
                | "PlayerRel::ActivePlayer"
                | "PlayerRel::OwnerOfTarget"
        )
        .then(|| format!("Effect::MayDoFor {{ player: {controller}, effects: &[{effect}] }}"))
    }

    fn legacy_copy_spell_ability(
        &mut self,
        target_type: Option<&str>,
        defined: Option<&str>,
        raw_num: Option<&str>,
        count: usize,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<(String, usize)> {
        match (target_type, defined) {
            (Some("Spell"), None)
                if targets_here && target.is_some_and(|t| t.starts_with("TargetSpec::Spell(")) =>
            {
                Some(("Effect::CopyTargetSpell { mods: &[] }".to_string(), count))
            }
            (
                Some(
                    "Activated"
                    | "Activated,Triggered"
                    | "Triggered,Activated"
                    | "Activated.YouCtrl,Triggered.YouCtrl"
                    | "Triggered.YouCtrl,Activated.YouCtrl"
                    | "Triggered"
                    | "Triggered.YouCtrl"
                    | "Activated.YouCtrl",
                ),
                None,
            ) if targets_here
                && target.is_some_and(|t| t.starts_with("TargetSpec::AbilityOnStack(")) =>
            {
                Some(("Effect::CopyTargetAbility".to_string(), count))
            }
            (None, Some("TriggeredSpellAbility"))
                if (matches!(
                    self.trigger_mode.as_deref(),
                    Some("SpellCast" | "SpellCastOrCopy" | "LoyaltyAbilityActivated")
                ) || (self.trigger_mode.as_deref() == Some("AbilityCast")
                    && self.wave30_top_allow_ability_cast_copy()))
                    && !targets_here
                    && target.is_none() =>
            {
                Some(("Effect::CopyEventSpellOrAbility".to_string(), count))
            }
            (None, Some("Parent")) if self.on_a_spell && !targets_here => {
                let amount = match raw_num {
                    None => "Amount::Fixed(1)".to_string(),
                    Some(r) => self.amount_or_count_ext(r)?,
                };
                Some((format!("Effect::CopyThisSpell {{ amount: {amount} }}"), 1))
            }
            _ => None,
        }
    }

    pub(super) fn sub_is_api(&self, sub: Option<&str>, expected: &str) -> bool {
        sub.and_then(|name| self.svars.get(name.trim()))
            .and_then(|body| Params::parse(body))
            .is_some_and(|(api, mut sp)| {
                if api == expected {
                    true
                } else if expected == "TargetOnly" && api == "Pump" {
                    sp.drop_prose();
                    Self::is_bare_target_only_pump(&sp)
                } else {
                    false
                }
            })
    }

    /// Whether `sub` is an unconditional `DB$ Shuffle` of your own library, so
    /// a preceding `Dig` with no explicit remainder position leaves the
    /// unpicked cards in place instead of prompting for a bottom-of-library order.
    pub(super) fn sub_is_unconditional_self_shuffle(&self, sub: Option<&str>) -> bool {
        let Some(body) = sub.and_then(|name| self.svars.get(name.trim())) else {
            return false;
        };
        let Some((api, mut sp)) = Params::parse(body) else {
            return false;
        };
        if api != "Shuffle" {
            return false;
        }
        sp.drop_prose();
        let defined_ok = matches!(sp.take("Defined").as_deref(), None | Some("You"));
        sp.take("SubAbility");
        defined_ok && sp.exhausted()
    }

    /// Wave-7/9b/16c/21b named conditions (`Condition$ Surge/Prowl/Blitz/AltCost/Bargain/Prototype/Warp/Monarch/Initiative/CompletedDungeon`).
    pub(super) fn wave7_named_condition(cond: &str) -> Option<&'static str> {
        Some(match cond.trim() {
            "Surge" => "Condition::Surge",
            "Prowl" => "Condition::Prowl",
            "Blitz" => "Condition::BlitzCostPaid",
            "AltCost" => "Condition::AltCostPaid",
            "Bargain" | "Bargained" => "Condition::Bargained",
            "Prototype" | "Prototyped" => "Condition::Prototyped",
            "Warp" | "Warped" => "Condition::WarpCostPaid",
            "Monarch" => "Condition::IsMonarch(PlayerRel::You)",
            "Initiative" => "Condition::HasInitiative(PlayerRel::You)",
            "CompletedDungeon" | "DungeonCompleted" => {
                "Condition::CompletedADungeon(PlayerRel::You)"
            }
            _ => return None,
        })
    }

    fn bargained_or_prototyped_pair(&self, raw: &str) -> Option<(&'static str, String, String)> {
        let def = self.svars.get(raw.trim())?.trim();
        if self.can_check_optional_cost() {
            if let Some(rest) = def
                .strip_prefix("Count$OptionalGenericCostPaid.")
                .or_else(|| def.strip_prefix("CastSA>Count$OptionalGenericCostPaid."))
            {
                let (a, b) = rest.split_once('.')?;
                if !a.is_empty() && !b.is_empty() && !b.contains('.') {
                    return Some(("Condition::OptionalCostPaid", a.to_string(), b.to_string()));
                }
            }
            if self
                .body
                .optional_cost
                .as_deref()
                .is_some_and(|c| c.contains("CollectEvidence("))
                && let Some(compare) = def.strip_prefix("Count$Compare ")
                && let Some((lhs, b)) = compare.rsplit_once('.')
                && let Some((cond_part, a)) = lhs.rsplit_once('.')
                && let Some((var, cmp)) = cond_part.trim().rsplit_once(' ')
                && matches!(cmp.trim(), "GE1" | "GT0" | "NE0")
                && self.svars.get(var.trim()).is_some_and(|v| {
                    matches!(v.trim(), "Collected$Amount" | "CastSA>Collected$Amount")
                })
                && !a.is_empty()
                && !b.is_empty()
            {
                return Some(("Condition::OptionalCostPaid", a.to_string(), b.to_string()));
            }
        }
        let (cond, rest) = if let Some(rest) = def
            .strip_prefix("Count$Bargained.")
            .or_else(|| def.strip_prefix("Count$Bargain."))
        {
            ("Condition::Bargained", rest)
        } else if let Some(rest) = def.strip_prefix("Count$PromisedGift.") {
            ("Condition::GiftWasPromised", rest)
        } else if let Some(rest) = def
            .strip_prefix("Count$Warped.")
            .or_else(|| def.strip_prefix("Count$Warp."))
        {
            ("Condition::WarpCostPaid", rest)
        } else if let Some(rest) = def.strip_prefix("Count$Monarch.") {
            ("Condition::IsMonarch(PlayerRel::You)", rest)
        } else if let Some(rest) = def.strip_prefix("Count$Initiative.") {
            ("Condition::HasInitiative(PlayerRel::You)", rest)
        } else {
            let rest = def
                .strip_prefix("Count$Prototyped.")
                .or_else(|| def.strip_prefix("Count$Prototype."))?;
            ("Condition::Prototyped", rest)
        };
        let (a, b) = rest.split_once('.')?;
        if a.is_empty() || b.is_empty() || b.contains('.') {
            return None;
        }
        Some((cond, a.to_string(), b.to_string()))
    }

    /// Splits a line carrying `Count$Bargained.<A>.<B>` or
    /// `Count$Prototyped.<A>.<B>` into `Effect::IfCondition`.
    #[allow(clippy::too_many_lines)]
    fn try_split_bargained_or_prototyped_amount(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        targets_a_player: bool,
        chain: &Chain,
    ) -> Result<Option<Vec<String>>, ()> {
        if api == "Branch"
            || chain.second_target.is_some()
            || p.has("Condition")
            || p.has("ConditionCheckSVar")
            || p.has("ConditionPresent")
            || p.has("ConditionDefined")
        {
            return Ok(None);
        }
        let mut chosen_cond: Option<&'static str> = None;
        let mut p_then = p.clone();
        let mut p_else = p.clone();
        for idx in 0..p.entries.len() {
            let value = p.entries[idx].1.trim();
            let (sign, core) = if let Some(rest) = value.strip_prefix('-') {
                ("-", rest)
            } else if let Some(rest) = value.strip_prefix('+') {
                ("+", rest)
            } else {
                ("", value)
            };
            if let Some((cond, a, b)) = self.bargained_or_prototyped_pair(core) {
                if let Some(prev) = chosen_cond
                    && prev != cond
                {
                    return Ok(None);
                }
                chosen_cond = Some(cond);
                p_then.entries[idx].1 = if a == "0" {
                    "0".to_string()
                } else {
                    format!("{sign}{a}")
                };
                p_else.entries[idx].1 = if b == "0" {
                    "0".to_string()
                } else {
                    format!("{sign}{b}")
                };
            }
        }
        let Some(cond) = chosen_cond else {
            return Ok(None);
        };
        let single_target = chain.target_exact.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && !chain.has_times_kicked_target()
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n == 1);
        let prior_target_used = !targets_here && !chain.effects.is_empty();
        let flags = LineFlags {
            targets_here,
            targets_a_player,
            single_target,
            prior_target_used,
        };
        let then_raw = self.effect_of_inner(api, &mut p_then, target, flags);
        let else_raw = self.effect_of_inner(api, &mut p_else, target, flags);
        let (Some(mut then_effects), Some(mut else_effects)) = (then_raw, else_raw) else {
            if self.unclaimed.borrow().is_none() {
                if super::is_supported_api(api) {
                    self.note(format!("unreadable value in `{api}`"));
                } else {
                    self.note(format!("effect `{api}`"));
                }
            }
            return Err(());
        };
        if let Some(key) = p_then.first_key().or_else(|| p_else.first_key()) {
            self.note(format!("unclaimed parameter `{api}.{key}`"));
            return Err(());
        }
        let is_noop_pump = |list: &[String]| {
            matches!(
                list,
                [one] if one.starts_with(
                    "Effect::PumpTarget { power: Amount::Fixed(0), toughness: Amount::Fixed(0), keywords: KeywordSet::EMPTY,"
                ) || (one.starts_with("Effect::DiscardForPlayers { ") && one.ends_with(", count: 0 }"))
            )
        };
        if is_noop_pump(&else_effects) && !then_effects.is_empty() {
            else_effects.clear();
        } else if is_noop_pump(&then_effects) && !else_effects.is_empty() {
            then_effects.clear();
        }
        if then_effects.is_empty() && else_effects.is_empty() {
            self.note(format!("unreadable value in `{api}`"));
            return Err(());
        }
        p.entries.clear();
        Ok(Some(vec![format!(
            "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[{}] }}",
            then_effects.join(", "),
            else_effects.join(", ")
        )]))
    }

    /// Wave-7 `CheckSVar$` / `ConditionCheckSVar$` conditions for Wave 6b
    /// alternative-cost & opponent-life-loss clauses.
    #[allow(clippy::too_many_lines)]
    pub(super) fn wave7_svar_condition(&self, var: &str, cmp: &str) -> Option<String> {
        let trimmed = var.trim();
        let raw = if let Some(body) = self.svars.get(trimmed) {
            body.trim()
        } else if trimmed.starts_with("Count$")
            || trimmed.starts_with("DungeonsCompleted$")
            || trimmed.starts_with("PlayerCount")
        {
            trimmed
        } else {
            return None;
        };
        let cmp = cmp.trim();
        match raw {
            "Count$Monarch.1.0" | "Count$Monarch" => match cmp {
                "GE1" | "EQ1" | "GT0" => Some("Condition::IsMonarch(PlayerRel::You)".to_string()),
                "EQ0" | "LT1" | "LE0" => {
                    Some("Condition::Not(&Condition::IsMonarch(PlayerRel::You))".to_string())
                }
                _ => None,
            },
            "Count$Initiative.1.0" | "Count$Initiative" => match cmp {
                "GE1" | "EQ1" | "GT0" => {
                    Some("Condition::HasInitiative(PlayerRel::You)".to_string())
                }
                "EQ0" | "LT1" | "LE0" => {
                    Some("Condition::Not(&Condition::HasInitiative(PlayerRel::You))".to_string())
                }
                _ => None,
            },
            "DungeonsCompleted$Amount" => match cmp {
                "GE1" | "GT0" => Some("Condition::CompletedADungeon(PlayerRel::You)".to_string()),
                "EQ0" | "LT1" | "LE0" => Some(
                    "Condition::Not(&Condition::CompletedADungeon(PlayerRel::You))".to_string(),
                ),
                _ => None,
            },
            "PlayerCountPlayers$HasPropertyisMonarch" => match cmp {
                "GE1" | "GT0" => Some("Condition::IsMonarch(PlayerRel::EachPlayer)".to_string()),
                "EQ0" | "LT1" | "LE0" => {
                    Some("Condition::Not(&Condition::IsMonarch(PlayerRel::EachPlayer))".to_string())
                }
                _ => None,
            },
            "PlayerCountPlayers$HasPropertyhasInitiative" => match cmp {
                "GE1" | "GT0" => {
                    Some("Condition::HasInitiative(PlayerRel::EachPlayer)".to_string())
                }
                "EQ0" | "LT1" | "LE0" => Some(
                    "Condition::Not(&Condition::HasInitiative(PlayerRel::EachPlayer))".to_string(),
                ),
                _ => None,
            },
            "PlayerCountPropertyYou$DomainPlayer" => {
                let amt = "Amount::BasicLandTypesAmong(&Filter::YOUR_LAND)";
                if let Some(n_raw) = cmp.strip_prefix("GE") {
                    let n = n_raw.parse::<u32>().ok()?;
                    (n >= 1).then(|| format!("Condition::AmountAtLeast({amt}, {n})"))
                } else if let Some(n_raw) = cmp.strip_prefix("GT") {
                    let n = n_raw.parse::<u32>().ok()?.checked_add(1)?;
                    Some(format!("Condition::AmountAtLeast({amt}, {n})"))
                } else if let Some(n_raw) = cmp.strip_prefix("LE") {
                    let n = n_raw.parse::<u32>().ok()?.checked_add(1)?;
                    Some(format!(
                        "Condition::Not(&Condition::AmountAtLeast({amt}, {n}))"
                    ))
                } else if let Some(n_raw) = cmp.strip_prefix("LT") {
                    let n = n_raw.parse::<u32>().ok()?;
                    (n >= 1).then(|| {
                        format!("Condition::Not(&Condition::AmountAtLeast({amt}, {n}))")
                    })
                } else if cmp == "EQ0" {
                    Some(format!(
                        "Condition::Not(&Condition::AmountAtLeast({amt}, 1))"
                    ))
                } else if let Some(n_raw) = cmp.strip_prefix("EQ") {
                    let n = n_raw.parse::<u32>().ok()?;
                    Some(format!(
                        "Condition::AmountCompare {{ left: &{amt}, op: AmountCmp::Equal, \
                         right: &Amount::Fixed({n}) }}"
                    ))
                } else {
                    None
                }
            }
            "Count$AltCost.1.0" | "Count$AltCost" => match cmp {
                "GE1" | "EQ1" => Some("Condition::AltCostPaid".to_string()),
                "EQ0" | "LT1" => Some("Condition::Not(&Condition::AltCostPaid)".to_string()),
                _ => None,
            },
            "Count$AltCost.2.0" => match cmp {
                "GE1" | "GE2" | "EQ2" => Some("Condition::AltCostPaid".to_string()),
                "EQ0" | "LT1" => Some("Condition::Not(&Condition::AltCostPaid)".to_string()),
                _ => None,
            },
            "Count$AltCost.0.2" => match cmp {
                "EQ0" | "LT1" => Some("Condition::AltCostPaid".to_string()),
                "GE1" | "GE2" | "EQ2" => {
                    Some("Condition::Not(&Condition::AltCostPaid)".to_string())
                }
                _ => None,
            },
            "Count$Blitz.1.0" | "Count$Blitz" => match cmp {
                "GE1" | "EQ1" => Some("Condition::BlitzCostPaid".to_string()),
                "EQ0" | "LT1" => Some("Condition::Not(&Condition::BlitzCostPaid)".to_string()),
                _ => None,
            },
            "Count$Surge.1.0" | "Count$Surge" => match cmp {
                "GE1" | "EQ1" => Some("Condition::Surge".to_string()),
                "EQ0" | "LT1" => Some("Condition::Not(&Condition::Surge)".to_string()),
                _ => None,
            },
            "Count$Prowl.1.0" | "Count$Prowl" => match cmp {
                "GE1" | "EQ1" => Some("Condition::Prowl".to_string()),
                "EQ0" | "LT1" => Some("Condition::Not(&Condition::Prowl)".to_string()),
                _ => None,
            },
            "Count$Bargained.1.0" | "Count$Bargained" | "Count$Bargain.1.0" | "Count$Bargain"
                if self.body.bargain =>
            {
                match cmp {
                    "GE1" | "EQ1" | "GT0" => Some("Condition::Bargained".to_string()),
                    "EQ0" | "LT1" => Some("Condition::Not(&Condition::Bargained)".to_string()),
                    _ => None,
                }
            }
            "Count$PromisedGift.1.0" | "Count$PromisedGift" => match cmp {
                "GE1" | "EQ1" | "GT0" => Some("Condition::GiftWasPromised".to_string()),
                "EQ0" | "LT1" => Some("Condition::Not(&Condition::GiftWasPromised)".to_string()),
                _ => None,
            },
            "Count$PromisedGift.0.1" => match cmp {
                "EQ0" | "LT1" => Some("Condition::GiftWasPromised".to_string()),
                "GE1" | "EQ1" | "GT0" => {
                    Some("Condition::Not(&Condition::GiftWasPromised)".to_string())
                }
                _ => None,
            },
            "Count$Prototyped.1.0"
            | "Count$Prototyped"
            | "Count$Prototype.1.0"
            | "Count$Prototype" => match cmp {
                "GE1" | "EQ1" | "GT0" => Some("Condition::Prototyped".to_string()),
                "EQ0" | "LT1" => Some("Condition::Not(&Condition::Prototyped)".to_string()),
                _ => None,
            },
            "Count$LifeOppsLostThisTurn" => {
                if matches!(cmp, "EQ0" | "LT1") {
                    Some("Condition::Not(&Condition::OpponentLostLifeThisTurn)".to_string())
                } else if matches!(cmp, "GE1" | "GT0") {
                    Some("Condition::OpponentLostLifeThisTurn".to_string())
                } else if let Some(n) = cmp
                    .strip_prefix("GE")
                    .and_then(|s| s.parse::<u32>().ok())
                    .filter(|&n| n >= 2)
                {
                    Some(format!(
                        "Condition::AmountAtLeast(Amount::OpponentsLifeLostThisTurn, {n})"
                    ))
                } else if let Some(n) = cmp
                    .strip_prefix("GT")
                    .and_then(|s| s.parse::<u32>().ok())
                    .filter(|&n| n >= 1)
                {
                    let min = n.checked_add(1)?;
                    Some(format!(
                        "Condition::AmountAtLeast(Amount::OpponentsLifeLostThisTurn, {min})"
                    ))
                } else {
                    None
                }
            }
            "Count$LifeOppsLostThisTurn/LimitMax.1" => match cmp {
                "GE1" | "EQ1" | "GT0" => Some("Condition::OpponentLostLifeThisTurn".to_string()),
                "EQ0" | "LT1" => {
                    Some("Condition::Not(&Condition::OpponentLostLifeThisTurn)".to_string())
                }
                _ => None,
            },
            "Count$Spectacle.1.0"
            | "Count$Spectacle"
            | "PlayerCountOpponents$HasPropertyLostLifeThisTurn"
            | "PlayerCountRegisteredOpponents$HasPropertyLostLifeThisTurn" => match cmp {
                "GE1" | "EQ1" => Some("Condition::OpponentLostLifeThisTurn".to_string()),
                "EQ0" | "LT1" => {
                    Some("Condition::Not(&Condition::OpponentLostLifeThisTurn)".to_string())
                }
                _ => None,
            },
            "Count$Morbid.1.0" | "Count$Morbid" => match cmp {
                "GE1" | "EQ1" => Some("Condition::CreaturesDiedThisTurnAtLeast(1)".to_string()),
                "EQ0" | "LT1" => {
                    Some("Condition::Not(&Condition::CreaturesDiedThisTurnAtLeast(1))".to_string())
                }
                _ => None,
            },
            "Count$ThisTurnEntered_Graveyard_from_Battlefield_Creature" => {
                if matches!(cmp, "EQ0" | "LT1") {
                    Some("Condition::Not(&Condition::CreaturesDiedThisTurnAtLeast(1))".to_string())
                } else if let Some(n) = cmp
                    .strip_prefix("GE")
                    .and_then(|s| s.parse::<u32>().ok())
                    .filter(|&n| n >= 1)
                {
                    Some(format!("Condition::CreaturesDiedThisTurnAtLeast({n})"))
                } else if let Some(n) = cmp.strip_prefix("GT").and_then(|s| s.parse::<u32>().ok()) {
                    let min = n.checked_add(1)?;
                    Some(format!("Condition::CreaturesDiedThisTurnAtLeast({min})"))
                } else {
                    None
                }
            }
            "Count$ThisTurnCast_Card.YouCtrl" | "Count$ThisTurnCast_Card.YouCtrl/LimitMax.1" => {
                match cmp {
                    "EQ0" | "LT1" => Some("Condition::YouCastNoSpellThisTurn".to_string()),
                    "GE1" | "GT0" | "EQ1" => {
                        Some("Condition::Not(&Condition::YouCastNoSpellThisTurn)".to_string())
                    }
                    _ => None,
                }
            }
            "Count$ThisTurnCast_Instant.YouCtrl,Sorcery.YouCtrl"
            | "Count$ThisTurnCast_Sorcery.YouCtrl,Instant.YouCtrl" => match cmp {
                "GE1" | "GT0" => Some("Condition::CastInstantOrSorceryThisTurn".to_string()),
                "EQ0" | "LT1" => {
                    Some("Condition::Not(&Condition::CastInstantOrSorceryThisTurn)".to_string())
                }
                _ => None,
            },
            "Count$ThisTurnCast_Creature.YouCtrl"
            | "Count$ThisTurnCast_Creature.YouCtrl/LimitMax.1" => match cmp {
                "GE1" | "GT0" | "EQ1" => Some("Condition::CastCreatureThisTurn".to_string()),
                "EQ0" | "LT1" => {
                    Some("Condition::Not(&Condition::CastCreatureThisTurn)".to_string())
                }
                _ => None,
            },
            "Count$LifeYouGainedThisTurn" => Self::amount_at_least_cmp(
                "Amount::LifeGainedThisTurn(PlayerRel::You)",
                cmp,
            ),
            "Count$LifeYouGainedThisTurn/LimitMax.1" => match cmp {
                "GE1" | "EQ1" | "GT0" => Some(
                    "Condition::AmountAtLeast(Amount::LifeGainedThisTurn(PlayerRel::You), 1)"
                        .to_string(),
                ),
                "EQ0" | "LT1" => Some(
                    "Condition::Not(&Condition::AmountAtLeast(Amount::LifeGainedThisTurn(PlayerRel::You), 1))"
                        .to_string(),
                ),
                _ => None,
            },
            "Count$DamageYouTookThisTurn" => {
                Self::amount_at_least_cmp("Amount::DamageDealtToYouThisTurn", cmp)
            }
            "Count$ThisTurnEntered_Battlefield_Creature.YouCtrl" => Self::amount_at_least_cmp(
                "Amount::CreaturesEnteredUnderYourControlThisTurn",
                cmp,
            ),
            _ => {
                if let Some(n) = raw
                    .strip_prefix("PlayerCount$HasPropertyHasCardsInHand_Card_LE")
                    .and_then(|s| s.parse::<u8>().ok())
                {
                    match cmp {
                        "GE1" | "GT0" => Some(format!("Condition::APlayerHandSizeAtMost({n})")),
                        "EQ0" | "LT1" => {
                            Some(format!("Condition::Not(&Condition::APlayerHandSizeAtMost({n}))"))
                        }
                        _ => None,
                    }
                } else if let Some(sub_raw) = raw
                    .strip_prefix("Count$ThisTurnEntered_Battlefield_")
                    .and_then(|s| s.strip_suffix(".YouCtrl"))
                    && let Some(subtype) = self.single_subtype_const(sub_raw.trim())
                {
                    match cmp {
                        "GE1" | "GT0" => Some(format!(
                            "Condition::EnteredSubtypeUnderYourControlThisTurn(&[{subtype}])"
                        )),
                        "EQ0" | "LT1" => Some(format!(
                            "Condition::Not(&Condition::EnteredSubtypeUnderYourControlThisTurn(&[{subtype}]))"
                        )),
                        _ => None,
                    }
                } else if raw == "Count$xPaid" && self.trigger_mode.is_none() {
                    if let Some(n) = cmp
                        .strip_prefix("GE")
                        .and_then(|s| s.parse::<u32>().ok())
                        .filter(|&n| n >= 1)
                    {
                        Some(format!("Condition::XAtLeast({n})"))
                    } else if let Some(n) = cmp
                        .strip_prefix("GT")
                        .and_then(|s| s.parse::<u32>().ok())
                    {
                        Some(format!("Condition::XAtLeast({})", n.checked_add(1)?))
                    } else if matches!(cmp, "EQ0" | "LT1") {
                        Some("Condition::Not(&Condition::XAtLeast(1))".to_string())
                    } else {
                        None
                    }
                } else {
                    Self::wave16_svar_condition(raw, cmp)
                }
            }
        }
    }

    fn amount_at_least_cmp(amount_expr: &str, cmp: &str) -> Option<String> {
        if matches!(cmp, "EQ0" | "LT1") {
            Some(format!(
                "Condition::Not(&Condition::AmountAtLeast({amount_expr}, 1))"
            ))
        } else if let Some(n) = cmp
            .strip_prefix("GE")
            .and_then(|s| s.parse::<u32>().ok())
            .filter(|&n| n >= 1)
        {
            Some(format!("Condition::AmountAtLeast({amount_expr}, {n})"))
        } else if let Some(n) = cmp.strip_prefix("GT").and_then(|s| s.parse::<u32>().ok()) {
            let min = n.checked_add(1)?;
            Some(format!("Condition::AmountAtLeast({amount_expr}, {min})"))
        } else {
            None
        }
    }

    fn can_target_only_group_followup(sub_api: &str, sp: &Params) -> bool {
        match sub_api {
            "ChangeZoneAll" => {
                sp.peek("Origin") == Some("Battlefield")
                    && sp.peek("Destination") == Some("Exile")
                    && sp.peek("ChangeType") == Some("Card.IsRemembered,Aura.AttachedTo Targeted")
            }
            "ChooseCard" => {
                sp.peek("DefinedCards") == Some("Targeted")
                    && ((sp.peek("AtRandom") == Some("True") && sp.peek("Amount") == Some("1"))
                        || sp.peek("Defined") == Some("TargetedController"))
            }
            "Sacrifice" => {
                sp.peek("Defined") == Some("TargetedController")
                    && sp.peek("SacValid") == Some("Card.targetedBy")
            }
            "Branch" => {
                sp.has("BranchConditionSVar")
                    && sp.has("TrueSubAbility")
                    && sp.has("FalseSubAbility")
            }
            _ => false,
        }
    }

    /// Lower single-group multi-target `TargetOnly` followups where every
    /// action reads the chosen first-slot targets as one set:
    /// - *Silence the Believers*: `RememberTargets$ True` -> `ChangeZoneAll` exile targets + attached Auras
    /// - *Wild Swing*: `ChooseCard | AtRandom$ True` -> `Destroy`
    /// - *Incriminate* / *Barrin's Spite*: `SameController` sacrifice-one (+ return other)
    /// - *Deliver Unto Evil*: `Branch` (Bolas check -> return all vs opponent picks 2 to keep) + exile self
    #[allow(clippy::too_many_lines)]
    fn try_target_only_group_followup(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        let sub_name = sub.as_deref()?.trim().to_string();
        let body = self.svars.get(&sub_name)?.clone();
        let (sub_api, mut sp) = Params::parse(&body)?;
        sp.drop_prose();
        let target = chain.target.as_deref()?;
        let is_obj = target.starts_with("TargetSpec::Object(");
        let is_gy_you = target.starts_with("TargetSpec::CardInGraveyard(")
            && target.ends_with(", PlayerRel::You)");

        // 1. Silence the Believers: `TargetOnly (Object) | RememberTargets$ True`
        //    -> `ChangeZoneAll | ChangeType$ Card.IsRemembered,Aura.AttachedTo Targeted | Origin$ Battlefield | Destination$ Exile`
        if is_obj
            && p.peek("RememberTargets") == Some("True")
            && sub_api == "ChangeZoneAll"
            && sp.take("Origin").as_deref() == Some("Battlefield")
            && sp.take("Destination").as_deref() == Some("Exile")
            && sp.take("ChangeType").as_deref()
                == Some("Card.IsRemembered,Aura.AttachedTo Targeted")
        {
            let _ = sp.take("UseAllOriginZones");
            let mut next = sp.take("SubAbility");
            if !sp.exhausted() {
                return None;
            }
            let _ = self.wave30b_consume_cleanup(next.clone(), &["ClearRemembered"], &mut next);
            p.take("RememberTargets");
            let auras = self.body.filter_static(
                "EXILE",
                "Filter::And(&[Filter::HasSubtype(subtypes::enchantment::AURA), Filter::AttachedTo(&Filter::IsRemembered)])",
            );
            let combined = self.body.filter_static(
                "EXILE",
                &format!("Filter::Or(&[Filter::IsRemembered, {auras}])"),
            );
            *sub = next;
            return Some(vec![format!(
                "Effect::RememberTargetsThen {{ then: &[Effect::ExileAll {{ filter: &{combined}, linked: false }}] }}"
            )]);
        }

        // 2. Wild Swing: `TargetOnly (Object)` -> `ChooseCard | AtRandom$ True | DefinedCards$ Targeted` -> `Destroy | Defined$ ChosenCard`
        if is_obj
            && !p.has("RememberTargets")
            && sub_api == "ChooseCard"
            && sp.take("AtRandom").as_deref() == Some("True")
            && matches!(sp.take("Defined").as_deref(), None | Some("You"))
            && sp.take("Amount").as_deref() == Some("1")
            && sp.take("DefinedCards").as_deref() == Some("Targeted")
        {
            let dest_name = sp.take("SubAbility")?;
            if !sp.exhausted() {
                return None;
            }
            let dest_body = self.svars.get(dest_name.trim())?.clone();
            let (dest_api, mut dp) = Params::parse(&dest_body)?;
            dp.drop_prose();
            if dest_api != "Destroy" || dp.take("Defined").as_deref() != Some("ChosenCard") {
                return None;
            }
            let next = dp.take("SubAbility");
            if !dp.exhausted() {
                return None;
            }
            let rem_name = self.body.filter_static("DESTROY", "Filter::IsRemembered");
            *sub = next;
            return Some(vec![format!(
                "Effect::RememberTargetsThen {{ then: &[Effect::DestroyRandom {{ filter: &{rem_name} }}] }}"
            )]);
        }

        // 3. Incriminate / Barrin's Spite (`SameController` sacrifice-one, optional return-other):
        if is_obj
            && !p.has("RememberTargets")
            && chain.target_constraint == Some("TargetConstraint::SameController")
        {
            if sub_api == "Sacrifice"
                && sp.take("Defined").as_deref() == Some("TargetedController")
                && sp.take("SacValid").as_deref() == Some("Card.targetedBy")
            {
                let next = sp.take("SubAbility");
                if !sp.exhausted() {
                    return None;
                }
                *sub = next;
                return Some(vec![
                    "Effect::RememberTargetsThen { then: &[Effect::ChooseCardEx { chooser: PlayerRel::ControllerOfTarget, zone: ChooseZone::Remembered, filter: &Filter::Any, min: 1, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, then: &[Effect::SacrificeEvent], for_unchosen: &[] }] }".to_string(),
                ]);
            }
            if sub_api == "ChooseCard"
                && sp.take("Defined").as_deref() == Some("TargetedController")
                && sp.take("DefinedCards").as_deref() == Some("Targeted")
                && sp.take("Mandatory").as_deref() == Some("True")
                && matches!(sp.take("Amount").as_deref(), None | Some("1"))
            {
                let _ = sp.take("ChoiceTitle");
                let sac_name = sp.take("SubAbility")?;
                if !sp.exhausted() {
                    return None;
                }
                let sac_body = self.svars.get(sac_name.trim())?.clone();
                let (sac_api, mut sac_p) = Params::parse(&sac_body)?;
                sac_p.drop_prose();
                if sac_api != "SacrificeAll"
                    || sac_p.take("Defined").as_deref() != Some("ChosenCard")
                {
                    return None;
                }
                let bounce_name = sac_p.take("SubAbility")?;
                if !sac_p.exhausted() {
                    return None;
                }
                let bounce_body = self.svars.get(bounce_name.trim())?.clone();
                let (b_api, mut bp) = Params::parse(&bounce_body)?;
                bp.drop_prose();
                if b_api != "ChangeZone"
                    || bp.take("Defined").as_deref() != Some("Targeted.!ChosenCard")
                    || bp.take("Origin").as_deref() != Some("Battlefield")
                    || bp.take("Destination").as_deref() != Some("Hand")
                {
                    return None;
                }
                let next = bp.take("SubAbility");
                if !bp.exhausted() {
                    return None;
                }
                *sub = next;
                return Some(vec![
                    "Effect::RememberTargetsThen { then: &[Effect::ChooseCardEx { chooser: PlayerRel::ControllerOfTarget, zone: ChooseZone::Remembered, filter: &Filter::Any, min: 1, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::None, not_chosen_movement: ChooseMove::None, then: &[Effect::SacrificeEvent], for_unchosen: &[Effect::ReturnToHand { target: TargetSpec::EventObject }] }] }".to_string(),
                ]);
            }
        }

        // 4. Deliver Unto Evil: `TargetOnly (Graveyard, You)` -> `Branch` (condition -> return all vs opponent chooses K to stay and rest return) -> optional self-exile
        if is_gy_you && !p.has("RememberTargets") && sub_api == "Branch" {
            let cond_var = sp.take("BranchConditionSVar")?;
            let true_name = sp.take("TrueSubAbility")?;
            let false_name = sp.take("FalseSubAbility")?;
            let trailing_sub = sp.take("SubAbility");
            if !sp.exhausted() {
                return None;
            }
            let cond = self
                .svar_condition(&cond_var, "GE1")
                .or_else(|| self.wave7_svar_condition(&cond_var, "GE1"))?;

            let true_body = self.svars.get(true_name.trim())?.clone();
            let (t_api, mut tp) = Params::parse(&true_body)?;
            tp.drop_prose();
            if t_api != "ChangeZone"
                || tp.take("Defined").as_deref() != Some("Targeted")
                || tp.take("Origin").as_deref() != Some("Graveyard")
                || tp.take("Destination").as_deref() != Some("Hand")
                || !tp.exhausted()
            {
                return None;
            }

            let false_body = self.svars.get(false_name.trim())?.clone();
            let (f_api, mut fp) = Params::parse(&false_body)?;
            fp.drop_prose();
            if f_api != "ChoosePlayer"
                || fp.take("Choices").as_deref() != Some("Player.Opponent")
                || !matches!(fp.take("Defined").as_deref(), None | Some("You"))
            {
                return None;
            }
            let opp_choose_name = fp.take("SubAbility")?;
            if !fp.exhausted() {
                return None;
            }
            let opp_choose_body = self.svars.get(opp_choose_name.trim())?.clone();
            let (oc_api, mut ocp) = Params::parse(&opp_choose_body)?;
            ocp.drop_prose();
            if oc_api != "ChooseCard"
                || ocp.take("DefinedCards").as_deref() != Some("Targeted")
                || ocp.take("ChoiceZone").as_deref() != Some("Graveyard")
                || ocp.take("Mandatory").as_deref() != Some("True")
                || ocp.take("Defined").as_deref() != Some("ChosenPlayer")
            {
                return None;
            }
            let pick_k: u8 = ocp.take("Amount")?.trim().parse().ok()?;
            let rest_name = ocp.take("SubAbility")?;
            if !ocp.exhausted() {
                return None;
            }
            let rest_body = self.svars.get(rest_name.trim())?.clone();
            let (r_api, mut rp) = Params::parse(&rest_body)?;
            rp.drop_prose();
            if r_api != "ChangeZone"
                || rp.take("Defined").as_deref() != Some("Targeted.!ChosenCard")
                || rp.take("Origin").as_deref() != Some("Graveyard")
                || rp.take("Destination").as_deref() != Some("Hand")
                || !rp.exhausted()
            {
                return None;
            }

            *sub = trailing_sub;
            return Some(vec![format!(
                "Effect::IfCondition {{ condition: {cond}, then: &[Effect::ReturnToHand {{ target: {target} }}], otherwise: &[Effect::ChoosePlayerFrom {{ among: PlayerRel::Opponent }}, Effect::RememberTargetsThen {{ then: &[Effect::ChooseCardEx {{ chooser: PlayerRel::Chosen, zone: ChooseZone::Remembered, filter: &Filter::Any, min: {pick_k}, max: Amount::Fixed({pick_k}), reveal_chosen: false, movement: ChooseMove::None, not_chosen_movement: ChooseMove::Hand, then: &[], for_unchosen: &[] }}] }}] }}"
            )]);
        }

        None
    }

    fn can_two_target_only(&self, sub: Option<&str>, chain: &Chain, second_spec: &str) -> bool {
        let Some(sub_name) = sub else {
            return false;
        };
        let Some(body) = self.svars.get(sub_name.trim()) else {
            return false;
        };
        let Some((api, sp)) = Params::parse(body) else {
            return false;
        };
        if sp.has("ValidTgts")
            || sp.peek("Defined") != Some("Targeted")
            || self.later_line_targets(sp.peek("SubAbility"))
        {
            return false;
        }
        let first_spec = chain.target.as_deref().unwrap_or_default();
        let both_obj = first_spec.starts_with("TargetSpec::Object(")
            && second_spec.starts_with("TargetSpec::Object(");
        let is_dmg_spec = |s: &str| {
            s.starts_with("TargetSpec::Object(")
                || matches!(
                    s,
                    "TargetSpec::AnyTarget"
                        | "TargetSpec::AnyPlayer"
                        | "TargetSpec::AnyOpponent"
                        | "TargetSpec::PlayerOrPlaneswalker"
                        | "TargetSpec::CreatureOrPlaneswalker"
                )
        };
        match api.as_str() {
            "Destroy" | "Tap" | "Untap" | "RemoveCounter" | "Detain" | "Goad" | "Regenerate"
            | "TapOrUntap" => both_obj,
            "Pump" => {
                both_obj
                    && ["NumAtt", "NumDef"].iter().all(|key| {
                        sp.peek(key)
                            .is_none_or(|value| value.parse::<i16>().is_ok())
                    })
            }
            "DealDamage" => {
                sp.peek("DamageSource").is_none()
                    && is_dmg_spec(first_spec)
                    && is_dmg_spec(second_spec)
            }
            "ChangeZone" => {
                let is_bf_and_gy_exile = first_spec.starts_with("TargetSpec::Object(")
                    && second_spec.starts_with("TargetSpec::CardInGraveyard(")
                    && matches!(
                        sp.peek("Origin"),
                        Some("Battlefield,Graveyard" | "Graveyard,Battlefield")
                    )
                    && sp.peek("Destination") == Some("Exile");
                (both_obj || is_bf_and_gy_exile)
                    && !sp.has("RememberChanged")
                    && !sp.has("RememberTargets")
                    && !sp.has("RememberLKI")
                    && !sp.has("Imprint")
                    && !sp.has("Duration")
                    && !sp.has("ThisDefinedAndTgts")
            }
            "PutCounter" => both_obj && !sp.has("DividedAsYouChoose") && !sp.has("Support"),
            "Phases" => both_obj && !sp.has("WontPhaseInNormal"),
            _ => false,
        }
    }

    /// Lower `ChangeZone | Origin$ Battlefield | Destination$ Hand | RememberTargets$ True`
    /// followed by `ChangeZoneAll | ChangeType$ Remembered.<Filter+Attached>`
    /// (*Word of Undoing*): returns all matching attached Auras to owners' hands,
    /// then bounces the target permanent.
    fn remember_bounce_with_attached_auras_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let single_target = chain.target_exact.is_none()
            && chain.target_range.is_none()
            && !chain.target_is_x
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n <= 1);
        let tgt = target?;
        if !single_target || !tgt.starts_with("TargetSpec::Object(") {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("RememberTargets");
        probe.take("IsCurse");
        if !probe.exhausted() {
            return None;
        }
        let s1 = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if a1 != "ChangeZoneAll"
            || p1.take("Origin").as_deref() != Some("Battlefield")
            || p1.take("Destination").as_deref() != Some("Hand")
        {
            return None;
        }
        let change_type = p1.take("ChangeType")?;
        let s1_sub = p1.take("SubAbility");
        if !p1.exhausted() {
            return None;
        }
        let rest = change_type.strip_prefix("Remembered.")?;
        let atoms: Vec<&str> = rest
            .split('+')
            .map(str::trim)
            .filter(|a| !a.is_empty())
            .collect();
        if !atoms.contains(&"Attached") {
            return None;
        }
        let base_atoms: Vec<&str> = atoms.into_iter().filter(|a| *a != "Attached").collect();
        if base_atoms.is_empty() {
            return None;
        }
        let aura_valid = Self::join_valid_atoms(&base_atoms);
        let aura_filter = self.filter_attached_to_reference(&aura_valid)?;
        let mut trailing = s1_sub;
        if !self.take_clear_remembered_cleanup(&mut trailing) {
            return None;
        }
        *p = probe;
        *sub = trailing;
        Some(vec![
            format!("Effect::ReturnAllToHand {{ filter: &{aura_filter}, opponents_only: false }}"),
            format!("Effect::bounce({tgt})"),
        ])
    }

    /// Lower `TargetOnly | RememberObjects$ Targeted` followed by
    /// `ChangeZoneAll | ChangeType$ <Base>.IsRemembered,<Rest>.AttachedTo <Base>.IsRemembered[+<Extra>]`
    /// (*Orzhov Charm* mode 1): returns matching attached Auras, then bounces the target.
    fn target_only_bounce_with_attached_auras_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        _chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let tgt = target?;
        if !tgt.starts_with("TargetSpec::Object(") {
            return None;
        }
        let mut probe = p.clone();
        probe.take("RememberObjects");
        if !probe.exhausted() {
            return None;
        }
        let s1 = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if a1 != "ChangeZoneAll"
            || p1.take("Origin").as_deref() != Some("Battlefield")
            || p1.take("Destination").as_deref() != Some("Hand")
        {
            return None;
        }
        let change_type = p1.take("ChangeType")?;
        let s1_sub = p1.take("SubAbility");
        if !p1.exhausted() {
            return None;
        }
        let (first_alt, second_alt) = change_type.split_once(',')?;
        let base = first_alt.trim().strip_suffix(".IsRemembered")?;
        if !matches!(base, "Creature" | "Permanent") {
            return None;
        }
        let marker = format!(".AttachedTo {base}.IsRemembered");
        let (prefix, extra) = second_alt.trim().split_once(&marker)?;
        if prefix.is_empty() {
            return None;
        }
        let extra = extra.trim().strip_prefix('+').unwrap_or(extra.trim());
        let combined_valid = if extra.is_empty() {
            prefix.to_string()
        } else {
            format!("{prefix}.{extra}")
        };
        let aura_filter = self.filter_attached_to_reference(&combined_valid)?;
        let mut trailing = s1_sub;
        if !self.take_clear_remembered_cleanup(&mut trailing) {
            return None;
        }
        *p = probe;
        *sub = trailing;
        Some(vec![
            format!("Effect::ReturnAllToHand {{ filter: &{aura_filter}, opponents_only: false }}"),
            format!("Effect::bounce({tgt})"),
        ])
    }

    /// Join type + modifier atoms with Forge's `<base>.<mod1>+<mod2>` syntax.
    fn join_valid_atoms(atoms: &[&str]) -> String {
        match atoms {
            [] => String::new(),
            [only] => (*only).to_string(),
            [first, rest @ ..] => format!("{first}.{}", rest.join("+")),
        }
    }

    /// Build a static `Filter::And(&[base, Filter::AttachedTo(&Filter::Reference)])`.
    fn filter_attached_to_reference(&mut self, valid: &str) -> Option<String> {
        let saved_unclaimed = self.unclaimed.borrow().clone();
        let saved_statics = self.body.statics.len();
        let Some(base) = self.filter_expr(valid) else {
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics);
            return None;
        };
        let expr = if base == "Filter::Any" {
            "Filter::AttachedTo(&Filter::Reference)".to_string()
        } else {
            format!("Filter::And(&[{base}, Filter::AttachedTo(&Filter::Reference)])")
        };
        Some(self.body.filter_static("AURA", &expr))
    }

    /// Lower `TargetOnly | RememberObjects$ Targeted` -> `Destroy | Defined$ Remembered`
    /// -> `PumpAll | ValidCards$ Creature.blockedByRemembered` (*Ride Down*).
    fn target_only_destroy_pump_blocked_by_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        _chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let tgt = target?;
        if !tgt.starts_with("TargetSpec::Object(") {
            return None;
        }
        let mut probe = p.clone();
        probe.take("RememberObjects");
        if !probe.exhausted() {
            return None;
        }
        let s1 = sub.as_deref()?.trim().to_string();
        let s1_body = self.svars.get(&s1)?.clone();
        let (a1, mut p1) = Params::parse(&s1_body)?;
        p1.drop_prose();
        if a1 != "Destroy" || p1.take("Defined").as_deref() != Some("Remembered") {
            return None;
        }
        p1.take("IsCurse");
        let no_regen = match p1.take("NoRegen").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let s2 = p1.take("SubAbility")?;
        if !p1.exhausted() {
            return None;
        }
        let s2_body = self.svars.get(s2.trim())?.clone();
        let (a2, mut p2) = Params::parse(&s2_body)?;
        p2.drop_prose();
        if a2 != "PumpAll"
            || p2.take("ValidCards").as_deref() != Some("Creature.blockedByRemembered")
        {
            return None;
        }
        let kw = p2.take("KW")?;
        let kw_bits = Self::pump_keyword_bits(&kw)?;
        if !matches!(p2.take("NumAtt").as_deref(), None | Some("0" | "+0"))
            || !matches!(p2.take("NumDef").as_deref(), None | Some("0" | "+0"))
        {
            return None;
        }
        let duration = match p2.take("Duration").as_deref() {
            None | Some("UntilEndOfTurn") => "Duration::UntilEndOfTurn",
            Some("UntilEndOfCombat") => "Duration::UntilEndOfCombat",
            Some(_) => return None,
        };
        let s2_sub = p2.take("SubAbility");
        if !p2.exhausted() {
            return None;
        }
        let mut trailing = s2_sub;
        if !self.take_clear_remembered_cleanup(&mut trailing) {
            return None;
        }
        let filter_name = self.body.filter_static(
            "PUMP_ALL",
            "Filter::And(&[Filter::CREATURE, Filter::BlockedByReferenceThisTurn])",
        );
        let destroy = if no_regen {
            format!("Effect::destroy_no_regen({tgt})")
        } else {
            format!("Effect::destroy({tgt})")
        };
        *p = probe;
        *sub = trailing;
        Some(vec![
            destroy,
            format!(
                "Effect::PumpFilter {{ filter: &{filter_name}, controlled_by: None,                  power: Amount::Fixed(0), toughness: Amount::Fixed(0), keywords: {kw_bits},                  duration: {duration} }}"
            ),
        ])
    }

    /// Consumes a mandatory `Cleanup | ClearRemembered$ True` node from `next`
    /// and updates `next` to any trailing `SubAbility$`.
    fn take_clear_remembered_cleanup(&self, next: &mut Option<String>) -> bool {
        let Some(name) = next.take() else {
            return false;
        };
        let Some(body) = self.svars.get(name.trim()) else {
            return false;
        };
        let Some((api, mut cp)) = Params::parse(body) else {
            return false;
        };
        cp.drop_prose();
        if api == "Cleanup" && cp.take("ClearRemembered").as_deref() == Some("True") {
            let after = cp.take("SubAbility");
            if cp.exhausted() {
                *next = after;
                return true;
            }
        }
        false
    }

    #[allow(clippy::too_many_lines)]
    fn two_target_only_followup(
        &mut self,
        sub: &mut Option<String>,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        let sub_name = sub.take()?;
        let body = self.svars.get(sub_name.trim())?.clone();
        let (api, mut dp) = Params::parse(&body)?;
        dp.drop_prose();
        if dp.has("ValidTgts") || dp.take("Defined").as_deref() != Some("Targeted") {
            return None;
        }
        dp.take("IsCurse");
        let next = dp.take("SubAbility");
        let out = match api.as_str() {
            "Destroy" => {
                let no_regen = match dp.take("NoRegen").as_deref() {
                    None => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                vec![format!(
                    "Effect::DestroyTargetSlots {{ targets: &[TargetSlot::First, TargetSlot::Second], no_regen: {no_regen} }}"
                )]
            }
            "Tap" => vec![
                "Effect::TapTargetSlot(TargetSlot::First)".to_string(),
                "Effect::TapTargetSlot(TargetSlot::Second)".to_string(),
            ],
            "Untap" => vec![
                "Effect::UntapTargetSlot(TargetSlot::First)".to_string(),
                "Effect::UntapTargetSlot(TargetSlot::Second)".to_string(),
            ],
            "Pump" => {
                let first_spec = chain.target.as_deref()?;
                let second_spec = chain.second_target.as_deref()?;
                let mut dp_second = dp.clone();
                let mut combined = self.pump_effect(&mut dp, first_spec, false)?;
                let second_effs = self.pump_effect(&mut dp_second, second_spec, true)?;
                if !dp_second.exhausted() {
                    return None;
                }
                combined.extend(second_effs);
                combined
            }
            "DealDamage" => {
                if dp.take("DamageSource").is_some()
                    || dp.take("DamageMap").is_some_and(|v| v != "True")
                {
                    return None;
                }
                let amt = self.amount_or_count_ext(&dp.take("NumDmg")?)?;
                vec![format!(
                    "Effect::DealDamageToBothTargetInstances {{ amount: {amt} }}"
                )]
            }
            "ChangeZone"
                if matches!(
                    dp.peek("Origin"),
                    Some("Battlefield,Graveyard" | "Graveyard,Battlefield")
                ) && dp.peek("Destination") == Some("Exile") =>
            {
                let first_spec = chain.target.as_deref()?;
                let second_spec = chain.second_target.as_deref()?;
                if !first_spec.starts_with("TargetSpec::Object(")
                    || !second_spec.starts_with("TargetSpec::CardInGraveyard(")
                {
                    return None;
                }
                dp.take("Origin");
                dp.take("Destination");
                let ctor = if self.has_linked_exile_reader() {
                    "Effect::exile_linked"
                } else {
                    "Effect::exile"
                };
                vec![
                    format!("{ctor}({first_spec})"),
                    format!("Effect::WithSecondTarget(&[{ctor}({second_spec})])"),
                ]
            }
            "ChangeZone" | "PutCounter" | "RemoveCounter" | "Phases" | "Detain" | "Goad"
            | "Regenerate" | "TapOrUntap" => {
                let first_spec = Self::effect_target_of(chain.target.as_deref()?);
                let second_spec = Self::effect_target_of(chain.second_target.as_deref()?);
                let first_single = chain.target_exact.is_none()
                    && chain.target_range.is_none()
                    && !chain.target_is_x
                    && !chain.target_up_to_x
                    && !chain.has_times_kicked_target()
                    && chain.target_constraint.is_none()
                    && chain.target_up_to.is_none_or(|n| n <= 1);
                let second_single = chain.second_target_up_to.is_none_or(|n| n <= 1)
                    && chain.second_target_range.is_none();
                let mut dp_second = dp.clone();
                let mut combined = self.effect_of_inner(
                    &api,
                    &mut dp,
                    Some(&first_spec),
                    LineFlags {
                        targets_here: true,
                        targets_a_player: false,
                        single_target: first_single,
                        prior_target_used: false,
                    },
                )?;
                let second_effs = self.effect_of_inner(
                    &api,
                    &mut dp_second,
                    Some(&second_spec),
                    LineFlags {
                        targets_here: true,
                        targets_a_player: false,
                        single_target: second_single,
                        prior_target_used: false,
                    },
                )?;
                if !dp_second.exhausted() || second_effs.is_empty() {
                    return None;
                }
                combined.push(format!(
                    "Effect::WithSecondTarget(&[{}])",
                    second_effs.join(", ")
                ));
                combined
            }
            _ => return None,
        };
        if !dp.exhausted() || chain.second_target.is_none() {
            return None;
        }
        *sub = next;
        Some(out)
    }

    fn valid_has_player_qualifier(valid: &str) -> bool {
        valid
            .split(',')
            .flat_map(|alt| alt.split(['.', '+']))
            .any(|atom| {
                let atom = atom.trim();
                atom.contains("Ctrl")
                    || atom.contains("Own")
                    || atom.contains("ControlledBy")
                    || atom.contains("OwnedBy")
            })
    }

    fn continuous_this_to_modify_targets(eff: &str) -> Option<String> {
        let inner = eff
            .strip_prefix("Effect::continuous(&Filter::This, ")?
            .strip_suffix(')')?;
        let (modifier, duration) = inner.rsplit_once(", ")?;
        if !modifier.starts_with("Modifier::") || !duration.starts_with("Duration::") {
            return None;
        }
        Some(format!(
            "Effect::ModifyTargets {{ modifier: {modifier}, duration: {duration} }}"
        ))
    }

    pub(super) fn rewrite_multi_target_gain_control(effs: Vec<String>) -> Option<Vec<String>> {
        effs.into_iter()
            .map(|eff| {
                if eff.starts_with("Effect::continuous(&Filter::This, ") {
                    Self::continuous_this_to_modify_targets(&eff)
                } else if eff == "Effect::UntapTarget"
                    || eff.starts_with("Effect::PumpTarget {")
                    || eff.starts_with("Effect::GainControlEx {")
                    || eff.starts_with(
                        "Effect::AddTempModifier { target: TargetSpec::Object(&Filter::Any),",
                    )
                {
                    Some(eff)
                } else {
                    None
                }
            })
            .collect()
    }

    fn strip_you_dont_ctrl_from_valid(valid: &str, allow_own: bool) -> Option<String> {
        let mut out = Vec::new();
        for alt in valid.split(',').map(str::trim) {
            let (base, rest) = alt.split_once('.')?;
            let mut saw = false;
            let mut kept = Vec::new();
            for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
                if atom == "YouDontCtrl" || (allow_own && atom == "YouDontOwn") {
                    saw = true;
                } else if atom.contains("Ctrl")
                    || atom.contains("Own")
                    || atom.contains("ControlledBy")
                    || atom.contains("OwnedBy")
                {
                    return None;
                } else {
                    kept.push(atom);
                }
            }
            if !saw {
                return None;
            }
            if kept.is_empty() {
                out.push(base.to_string());
            } else {
                out.push(format!("{base}.{}", kept.join("+")));
            }
        }
        (!out.is_empty()).then(|| out.join(","))
    }

    /// Lowers Forge `TargetsForEachPlayer$ True` patterns that are not already
    /// handled by `TargetSpec::ObjectOfEachOpponent` into
    /// `TargetConstraint::OnePerPlayer` (`CR 115.1`):
    /// - `PlayerCountPlayers$Amount`: all living players (battlefield or graveyard)
    /// - `PlayerCountOpponents$Amount`: opponents (graveyard, or mandatory battlefield)
    /// - `PlayerCountOther$Amount`: each other player (battlefield or graveyard)
    fn try_one_per_player_target(
        &mut self,
        p: &mut Params,
        valid: &str,
        spec: &mut String,
        chain: &mut Chain,
    ) -> Option<bool> {
        let max_def = p.peek("TargetMax").map(|v| {
            self.svars
                .get(v.trim())
                .map_or(v.trim(), String::as_str)
                .trim()
        });
        let min_def = p.peek("TargetMin").map(|v| {
            self.svars
                .get(v.trim())
                .map_or(v.trim(), String::as_str)
                .trim()
        });
        let (optional, scope) = match (min_def, max_def) {
            (
                Some("0"),
                Some(
                    scope @ ("PlayerCountPlayers$Amount"
                    | "PlayerCountOpponents$Amount"
                    | "PlayerCountOther$Amount"),
                ),
            ) => (true, scope),
            (
                Some(min),
                Some(
                    scope @ ("PlayerCountPlayers$Amount"
                    | "PlayerCountOpponents$Amount"
                    | "PlayerCountOther$Amount"),
                ),
            ) if min == scope => (false, scope),
            _ => return Some(false),
        };
        let is_object = spec.starts_with("TargetSpec::Object(");
        let is_gy = spec.starts_with("TargetSpec::CardInGraveyard(");
        match scope {
            "PlayerCountPlayers$Amount" => {
                let ok = (is_object && !Self::valid_has_player_qualifier(valid))
                    || (is_gy && spec.ends_with(", PlayerRel::EachPlayer)"));
                if !ok {
                    return Some(false);
                }
            }
            "PlayerCountOpponents$Amount" => {
                if is_gy
                    && (spec.ends_with(", PlayerRel::Opponent)")
                        || spec.ends_with(", PlayerRel::EachOpponent)"))
                {
                } else if is_object
                    && !valid.contains("YouDontCtrl")
                    && let Some(stripped) = Self::strip_opp_ctrl_from_valid(valid)
                {
                    if valid.contains(',') {
                        let base = self.filter_expr(&stripped)?;
                        let wrapped = if base == "Filter::Any" {
                            "Filter::ControlledByOpponent".to_string()
                        } else {
                            format!("Filter::And(&[{base}, Filter::ControlledByOpponent])")
                        };
                        let name = self.body.filter_static("TARGET", &wrapped);
                        *spec = format!("TargetSpec::Object(&{name})");
                    }
                } else {
                    return Some(false);
                }
            }
            "PlayerCountOther$Amount" => {
                if is_gy && spec.ends_with(", PlayerRel::EachOtherPlayer)") {
                } else if is_gy
                    && spec.ends_with(", PlayerRel::Opponent)")
                    && Self::strip_you_dont_ctrl_from_valid(valid, true).is_some()
                {
                    *spec =
                        spec.replacen(", PlayerRel::Opponent)", ", PlayerRel::EachOtherPlayer)", 1);
                } else if is_object
                    && let Some(stripped) = Self::strip_you_dont_ctrl_from_valid(valid, false)
                {
                    if valid.contains(',') {
                        let base = self.filter_expr(&stripped)?;
                        let wrapped = if base == "Filter::Any" {
                            "Filter::Not(&Filter::ControlledByYou)".to_string()
                        } else {
                            format!("Filter::And(&[{base}, Filter::Not(&Filter::ControlledByYou)])")
                        };
                        let name = self.body.filter_static("TARGET", &wrapped);
                        *spec = format!("TargetSpec::Object(&{name})");
                    }
                } else {
                    return Some(false);
                }
            }
            _ => return Some(false),
        }
        p.take("TargetsForEachPlayer");
        p.take("TargetMin");
        p.take("TargetMax");
        if optional {
            chain.target_up_to = Some(1);
        }
        chain.target_constraint = Some("TargetConstraint::OnePerPlayer");
        Some(true)
    }

    fn strip_opp_ctrl_from_valid(valid: &str) -> Option<String> {
        let mut out = Vec::new();
        for alt in valid.split(',').map(str::trim) {
            let (base, rest) = alt.split_once('.')?;
            let mut saw_opp = false;
            let mut kept = Vec::new();
            for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
                if matches!(atom, "OppCtrl" | "YouDontCtrl") {
                    saw_opp = true;
                } else {
                    kept.push(atom);
                }
            }
            if !saw_opp {
                return None;
            }
            if kept.is_empty() {
                out.push(base.to_string());
            } else {
                out.push(format!("{base}.{}", kept.join("+")));
            }
        }
        (!out.is_empty()).then(|| out.join(","))
    }

    fn parse_normalized_valid_alts(s: &str) -> Vec<(String, Vec<String>)> {
        let mut alts: Vec<(String, Vec<String>)> = s
            .split(',')
            .map(|alt| {
                let alt = alt.trim();
                let (base, rest) = alt.split_once('.').unwrap_or((alt, ""));
                let mut atoms: Vec<String> = rest
                    .split('+')
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                    .map(|atom| {
                        atom.strip_prefix("counters_GE_")
                            .map_or_else(|| atom.to_string(), |k| format!("counters_GE1_{k}"))
                    })
                    .collect();
                atoms.sort();
                (base.trim().to_string(), atoms)
            })
            .collect();
        alts.sort();
        alts
    }

    pub(super) fn same_valid_atoms(a: &str, b: &str) -> bool {
        Self::parse_normalized_valid_alts(a) == Self::parse_normalized_valid_alts(b)
    }

    /// True when every alternative in `sub` is a conjunction refinement of some
    /// alternative in `sup` (same base type and all `+` atoms of `sup` present),
    /// ensuring `Count$Valid* <sup>` is an exact upper bound for `sub`.
    pub(super) fn is_valid_superset(sup: &str, sub: &str) -> bool {
        let sup_alts = Self::parse_normalized_valid_alts(sup);
        let sub_alts = Self::parse_normalized_valid_alts(sub);
        !sub_alts.is_empty()
            && sub_alts.iter().all(|(s_base, s_atoms)| {
                sup_alts.iter().any(|(c_base, c_atoms)| {
                    c_base == s_base && c_atoms.iter().all(|a| s_atoms.contains(a))
                })
            })
    }

    /// Reads `Draw<N/You>` used as a loot cost or switched `UnlessCost$`.
    pub(super) fn draw_cost_effect(&mut self, raw: &str) -> Option<String> {
        let inner = raw.trim().strip_prefix("Draw<")?.strip_suffix('>')?;
        let (count_raw, who) = inner.split_once('/')?;
        if who.trim() != "You" {
            return None;
        }
        let amount = self.amount_or_count_ext(count_raw.trim())?;
        if let Some(fixed) = amount
            .strip_prefix("Amount::Fixed(")
            .and_then(|s| s.strip_suffix(')'))
        {
            if fixed == "0" {
                return None;
            }
            Some(format!("Effect::draw({fixed})"))
        } else {
            Some(format!("Effect::DrawCards {{ amount: {amount} }}"))
        }
    }

    fn claim_followed_remember_flag(&self, api: &str, p: &mut Params, sub: Option<&str>) {
        if self.sub_is_api(sub, "ImmediateTrigger") {
            match api {
                "Mill" if p.peek("RememberMilled") == Some("True") => {
                    p.take("RememberMilled");
                }
                "Discard" if p.peek("RememberDiscarded") == Some("True") => {
                    p.take("RememberDiscarded");
                }
                "Sacrifice" if p.peek("RememberSacrificed") == Some("True") => {
                    p.take("RememberSacrificed");
                }
                "DigUntil" if p.peek("RememberFound") == Some("True") => {
                    p.take("RememberFound");
                }
                "ChangeZone" | "ChangeZoneAll"
                    if matches!(
                        (p.peek("Origin"), p.peek("Destination")),
                        (Some("Battlefield"), Some("Exile" | "Hand"))
                            | (Some("Graveyard"), Some("Exile"))
                    ) && p.peek("RememberChanged") == Some("True") =>
                {
                    p.take("RememberChanged");
                }
                _ => {}
            }
        } else if self.sub_is_api(sub, "DelayedTrigger") {
            match api {
                "Token" if p.peek("RememberTokens") == Some("True") => {
                    p.take("RememberTokens");
                }
                "ChangeZone"
                    if p.peek("Origin") == Some("Battlefield")
                        && p.peek("Destination") == Some("Exile")
                        && p.peek("RememberChanged") == Some("True") =>
                {
                    p.take("RememberChanged");
                }
                _ => {}
            }
        } else if p.peek("RememberChanged") == Some("True")
            && ((api == "ChangeZone"
                && sub.is_none()
                && p.peek("Origin") == Some("Battlefield")
                && p.peek("Destination") == Some("Exile")
                && self.wave24a_unused_linked_exile_remember())
                || (api == "ChangeZone"
                    && self.on_a_spell
                    && sub.is_some()
                    && p.peek("Origin") == Some("Library")
                    && p.peek("Destination") == Some("Battlefield")
                    && !self.has_linked_exile_reader()
                    && self.wave24a_no_svar_mentions_remembered()))
        {
            p.take("RememberChanged");
        }
    }

    pub(super) fn single_subtype_const(&self, word: &str) -> Option<String> {
        if word.is_empty() || word.contains(['.', '+', ',', ' ', '!']) {
            return None;
        }
        let expr = self.filter_expr(word)?;
        expr.strip_prefix("Filter::HasSubtype(")
            .and_then(|s| s.strip_suffix(')'))
            .map(str::to_string)
    }

    /// `DamageAll | ValidTgts$ Opponent/Player | ValidCards$ <cards> | NumDmg$ Z`
    /// where `Z` is `<total>/DivideEvenlyDown.<denom>` and `<denom>` is
    /// `Count$Valid <cards>.TargetedPlayerCtrl` (*Dwarven Catapult*).
    fn evenly_divided_damage_all(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if target != Some("TargetSpec::Player(PlayerRel::Chosen)")
            || p.has("ValidPlayers")
            || p.has("RememberDamaged")
            || p.has("DamageSource")
        {
            return None;
        }
        p.take("ValidDescription");
        let valid_cards = p.take("ValidCards")?;
        let raw_dmg = p.take("NumDmg")?;
        let dmg_expr = self
            .svars
            .get(raw_dmg.trim())
            .map_or(raw_dmg.as_str(), String::as_str)
            .trim()
            .to_string();
        let (total_raw, denom_raw) = dmg_expr.split_once("/DivideEvenlyDown.")?;
        let denom_expr = self
            .svars
            .get(denom_raw.trim())
            .map_or(denom_raw.trim(), String::as_str)
            .trim();
        let denom_valid = denom_expr.strip_prefix("Count$Valid ")?.trim();
        let expected_a = format!("{valid_cards}.TargetedPlayerCtrl");
        let expected_b = format!("{valid_cards}.ThisTargetedPlayerCtrl");
        if denom_valid != expected_a && denom_valid != expected_b {
            return None;
        }
        let amount = self.amount_or_count_ext(total_raw.trim())?;
        let filter = self.filter_expr(&valid_cards)?;
        let filter = self.body.filter_static("EACH", &filter);
        Some(vec![format!(
            "Effect::DealDamageEvenlyToFilter {{ amount: {amount}, filter: &{filter} }}"
        )])
    }

    fn wave11_trigger_player_rel(&self, defined: &str) -> Option<&'static str> {
        let trigger = self.trigger_mode.as_deref();
        match defined {
            "TriggeredPlayer" | "TriggeredCardController"
                if matches!(
                    trigger,
                    Some("Sacrificed" | "AbilityCast" | "Taps" | "Untaps")
                ) =>
            {
                Some("PlayerRel::ControllerOfEvent")
            }
            "TriggeredAttackingPlayer" | "TriggeredPlayer"
                if matches!(
                    trigger,
                    Some("Attacked" | "AttackersDeclared" | "AttackersDeclaredOneTarget")
                ) =>
            {
                Some("PlayerRel::EventPlayer")
            }
            "TriggeredPlayer"
                if matches!(
                    trigger,
                    Some(
                        "Drawn"
                            | "Discarded"
                            | "Cycled"
                            | "LandPlayed"
                            | "LifeGained"
                            | "LifeLost"
                            | "SearchedLibrary"
                            | "FlippedCoin"
                            | "RolledDie"
                            | "Exerted"
                            | "Enlisted"
                            | "BecomesPlotted"
                            | "Plotted"
                    )
                ) =>
            {
                Some("PlayerRel::EventPlayer")
            }
            "TriggeredDefender"
                if matches!(
                    trigger,
                    Some("Attacks" | "AttackerBlocked" | "AttackerUnblocked")
                ) =>
            {
                Some("PlayerRel::DefendingPlayer")
            }
            "TriggeredActivatingPlayer" | "TriggeredPlayer"
                if trigger == Some("SpellCastOrCopy") =>
            {
                Some("PlayerRel::EventPlayer")
            }
            "TriggeredSourceController" | "TriggeredSourceSAController"
                if trigger == Some("BecomesTarget") =>
            {
                Some("PlayerRel::EventPlayer")
            }
            "EnchantedPlayer" | "Player.EnchantedBy" => Some("PlayerRel::EnchantedPlayer"),
            _ => None,
        }
    }

    pub(super) fn wave11_player_rel(&self, defined: Option<&str>) -> Option<&'static str> {
        if let Some(who) = defined
            && let Some(rel) = self.wave11_trigger_player_rel(who)
        {
            return Some(rel);
        }
        self.player_rel(defined)
    }

    fn split_you_and_player(
        &self,
        defined: Option<&str>,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<&'static str> {
        if defined == Some("TargetedAndYou") && targets_a_player {
            return Some("PlayerRel::Chosen");
        }
        let (lhs, rhs) = defined?.split_once('&')?;
        let (("You", other_raw) | (other_raw, "You")) = (lhs.trim(), rhs.trim()) else {
            return None;
        };
        let other_rel = self.wave11_player_of_line(Some(other_raw), target, false)?;
        (other_rel != "PlayerRel::You").then_some(other_rel)
    }

    pub(super) fn wave11_player_of_line(
        &self,
        defined: Option<&str>,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<&'static str> {
        let defined = if defined == Some("ParentTargetedController") {
            Some("ParentTargetController")
        } else {
            defined
        };
        if defined.is_none() && targets_a_player {
            return Some("PlayerRel::Chosen");
        }
        if defined == Some("ParentTarget")
            && target == Some("TargetSpec::Player(PlayerRel::Chosen)")
        {
            return Some("PlayerRel::Chosen");
        }
        if defined == Some("TargetedController")
            && target == Some("TargetSpec::CreatureOrPlaneswalker")
        {
            return Some("PlayerRel::ControllerOfTarget");
        }
        if defined == Some("TargetedOwner")
            && target.is_some_and(|t| {
                t.starts_with("TargetSpec::Object(") || t.starts_with("TargetSpec::Spell(")
            })
        {
            return Some("PlayerRel::OwnerOfTarget");
        }
        if let Some(who) = defined
            && let Some(rel) = self.wave11_trigger_player_rel(who)
        {
            return Some(rel);
        }
        if defined == Some("DelayTriggerRememberedController")
            && self.in_delayed
            && target.is_none()
        {
            return Some("PlayerRel::ControllerOfEvent");
        }
        // The player a delayed trigger remembered (`TriggerRemember::
        // TargetController`), bound as its event player.
        if defined == Some("DelayTriggerRemembered")
            && self.in_delayed
            && self.delayed_remembers_player
            && target.is_none()
            && !targets_a_player
        {
            return Some("PlayerRel::EventPlayer");
        }
        if matches!(defined, Some("ChosenPlayer" | "Player.Chosen"))
            && target.is_none()
            && self.has_chosen_source_player()
        {
            return Some("PlayerRel::ChosenBySource");
        }
        self.player_of_line(defined, target, targets_a_player)
            .or_else(|| self.wave28b_player_of_line(defined, target, targets_a_player))
    }

    fn wave11_object_matches_condition(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        negated_key: bool,
    ) -> Option<String> {
        if p.has("PresentPlayer") || !matches!(p.peek("PresentZone"), None | Some("Battlefield")) {
            return None;
        }
        let defined = p.peek("ConditionDefined")?;
        let what = match defined {
            "Targeted" | "ParentTarget"
                if target.is_some_and(|t| t.starts_with("TargetSpec::Object(")) =>
            {
                "&TargetSpec::Object(&Filter::Any)"
            }
            "Self" if !self.on_a_spell => "&TargetSpec::ThisObject",
            "Enchanted" | "Equipped" if !self.on_a_spell && target.is_none() && !negated_key => {
                "&TargetSpec::Object(&Filter::AttachedToBySource)"
            }
            other if self.is_event_object_defined(other) => "&TargetSpec::EventObject",
            _ => return None,
        };
        let key = if negated_key {
            "ConditionNotPresent"
        } else {
            "ConditionPresent"
        };
        let valid = p.peek(key)?.to_string();
        let cmp = p
            .peek("PresentCompare")
            .or_else(|| p.peek("ConditionCompare"))
            .map(str::to_string);
        let positive = match (negated_key, cmp.as_deref()) {
            (false, None | Some("GE1" | "EQ1" | "GT0")) => true,
            (true, None) | (false, Some("EQ0" | "LT1")) => false,
            _ => return None,
        };
        if matches!(defined, "Enchanted" | "Equipped") && !positive {
            return None;
        }
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("COND", &expr);
        p.take("ConditionDefined");
        p.take(key);
        p.take("PresentCompare");
        p.take("ConditionCompare");
        p.take("PresentZone");
        let base = format!("Condition::ObjectMatches {{ what: {what}, filter: &{filter} }}");
        Some(if positive {
            base
        } else {
            format!("Condition::Not(&{base})")
        })
    }

    pub(super) fn wave11_amount_compare_condition(
        &mut self,
        var: &str,
        cmp: &str,
        in_resolution: bool,
    ) -> Option<String> {
        let var = var.trim();
        let cmp = cmp.trim();
        if self.svars.get(var)?.trim() == super::lane_filter::TOKENS_YOU_CREATED || cmp.len() < 3 {
            // The first has a test of its own further on.
            return None;
        }
        let (op_code, rhs_raw) = cmp.split_at(2);
        let op = match op_code {
            "GE" => "AmountCmp::AtLeast",
            "GT" => "AmountCmp::GreaterThan",
            "LE" => "AmountCmp::AtMost",
            "LT" => "AmountCmp::LessThan",
            "EQ" => "AmountCmp::Equal",
            "NE" => "AmountCmp::NotEqual",
            _ => return None,
        };
        let left = self.amount_or_count_ext(var)?;
        if left.starts_with("Amount::Fixed(") || left.contains("Neg") {
            return None;
        }
        let right = if let Ok(n) = rhs_raw.parse::<u32>() {
            format!("Amount::Fixed({n})")
        } else {
            if !self.svars.contains_key(rhs_raw) {
                return None;
            }
            let r = self.amount_or_count_ext(rhs_raw)?;
            if r.contains("Neg") {
                return None;
            }
            r
        };
        if left == right {
            return None;
        }
        if !in_resolution
            && (!Self::is_non_resolution_safe_amount(&left)
                || !Self::is_non_resolution_safe_amount(&right))
        {
            return None;
        }
        Some(format!(
            "Condition::AmountCompare {{ left: &{left}, op: {op}, right: &{right} }}"
        ))
    }

    fn is_non_resolution_safe_amount(expr: &str) -> bool {
        const RESOLUTION_ONLY: &[&str] = &[
            "Amount::X",
            "Amount::DoubleX",
            "Amount::XPlus",
            "Amount::XIf",
            "Amount::Devotion",
            "Amount::TargetPower",
            "Amount::TargetToughness",
            "Amount::TargetCmc",
            "Amount::Event",
            "Amount::LastDieRoll",
            "Amount::LastDice",
            "Amount::TreasureManaSpent",
            "Amount::CoinsWon",
            "Amount::TargetsPutIntoGraveyard",
            "Amount::ThisWay",
            "Amount::Sacrificed",
            "Amount::ManaSpent",
            "Amount::Remembered",
            "Amount::ManaTypeSpentOnX",
            "Amount::TappedPower",
            "PlayerRel::Chosen",
            "PlayerRel::ControllerOfTarget",
            "PlayerRel::TargetPlayerOrController",
            "PlayerRel::SecondTarget",
            "PlayerRel::Recipient",
            "PlayerRel::EventPlayer",
            "PlayerRel::DamagedPlayer",
            "PlayerRel::ControllerOfEvent",
            "PlayerRel::OwnerOfEvent",
        ];
        !RESOLUTION_ONLY.iter().any(|needle| expr.contains(needle))
    }

    fn search_library_then_untap_found(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if p.take("RememberChanged").as_deref() != Some("True") {
            return None;
        }
        if let Some(forget) = p.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        if p.take("Origin").as_deref() != Some("Library")
            || p.take("Destination").as_deref() != Some("Battlefield")
        {
            return None;
        }
        p.claim_label("ChangeTypeDesc", "ChangeType");
        let mut out = self.search_library(p, "Battlefield", target, false)?;
        let sub_name = sub.take()?;
        let body = self.svars.get(sub_name.trim())?.clone();
        let (s_api, mut sp) = Params::parse(&body)?;
        sp.drop_prose();
        if s_api != "Untap"
            || sp.take("Defined").as_deref() != Some("Remembered")
            || sp.has("ValidTgts")
            || sp.has("ReplaceDyingDefined")
            || sp.has("AtEOT")
        {
            return None;
        }
        let mut next_sub = sp.take("SubAbility");
        let untap_effects = if sp.has("UnlessCost") {
            let cost = sp.take("UnlessCost")?;
            if sp.take("UnlessPayer").as_deref() != Some("You")
                || sp.take("UnlessSwitched").as_deref() != Some("True")
                || !cost.starts_with("Behold<")
                || !sp.exhausted()
            {
                return None;
            }
            let part = self.parse_behold_cost_token(&cost)?;
            let filter = part.strip_prefix("Behold(")?.strip_suffix(')')?;
            vec![format!(
                "Effect::MayBehold {{ filter: {filter}, then: &[Effect::UntapFound] }}"
            )]
        } else {
            let effs = self.wrap_line_condition(
                "Untap",
                &mut sp,
                &mut next_sub,
                target,
                vec!["Effect::UntapFound".to_string()],
            )?;
            if !sp.exhausted() {
                return None;
            }
            effs
        };
        out.extend(untap_effects);
        if let Some(clean_name) = next_sub.as_deref()
            && let Some(clean_body) = self.svars.get(clean_name.trim()).cloned()
            && let Some((c_api, mut cp)) = Params::parse(&clean_body)
        {
            cp.drop_prose();
            if c_api == "Cleanup" && cp.take("ClearRemembered").as_deref() == Some("True") {
                let after_clean = cp.take("SubAbility");
                if !cp.exhausted() {
                    return None;
                }
                next_sub = after_clean;
            }
        }
        *sub = next_sub;
        Some(out)
    }

    // -------------------------------------------------------------------------
    // Wave 24a: Branch, Excess/Divided chains, and RememberMilled/RememberChanged
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_lines)]
    fn wave24a_branch_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        single_target: bool,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if chain.target.as_deref().is_some_and(|t| {
            t == "TargetSpec::AnySpell"
                || t.starts_with("TargetSpec::Spell(")
                || t.starts_with("TargetSpec::AbilityOnStack(")
                || t.starts_with("TargetSpec::SpellOrAbility(")
                || t.starts_with("TargetSpec::ActivatedAbility(")
        }) {
            p.take("TargetType");
        }
        if self.trigger_mode.as_deref() == Some("DamageDone")
            && p.peek("Defined") == Some("TriggeredTarget")
        {
            p.take("Defined");
        }
        let var = p.take("BranchConditionSVar")?;
        let cmp = p
            .take("BranchConditionSVarCompare")
            .unwrap_or_else(|| "GE1".to_string());
        let true_sub = p.take("TrueSubAbility");
        let false_sub = p.take("FalseSubAbility");
        if true_sub.is_none() && false_sub.is_none() {
            return None;
        }
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `Branch.{key}`"));
        }
        let (cond, needs_target_only_else) =
            self.wave24a_branch_condition(&var, &cmp, target, single_target)?;
        if needs_target_only_else
            && chain.target_up_to.is_some()
            && let Some(ref f_name) = false_sub
            && !self.wave24a_sub_only_acts_on_target(f_name)
        {
            return None;
        }
        let mut run_branch = |sub_name: Option<String>| -> Option<Vec<String>> {
            let Some(name) = sub_name else {
                return Some(Vec::new());
            };
            let body = self.svars.get(name.trim())?.clone();
            let mut branch_chain = Chain {
                target: chain.target.clone(),
                target_is_x: chain.target_is_x,
                target_up_to_x: chain.target_up_to_x,
                target_up_to: chain.target_up_to,
                target_exact: chain.target_exact,
                target_range: chain.target_range,
                target_unique: chain.target_unique,
                target_distinct_mana_values: chain.target_distinct_mana_values,
                target_constraint: chain.target_constraint,
                second_target: chain.second_target.clone(),
                second_target_up_to: chain.second_target_up_to,
                second_target_range: chain.second_target_range,
                ..Chain::default()
            };
            self.chain(&body, &mut branch_chain)?;
            if branch_chain.effects.is_empty()
                || branch_chain.target != chain.target
                || branch_chain.second_target != chain.second_target
                || branch_chain.target_up_to != chain.target_up_to
                || branch_chain.target_exact != chain.target_exact
                || branch_chain.target_range != chain.target_range
                || branch_chain.target_is_x != chain.target_is_x
                || branch_chain.target_up_to_x != chain.target_up_to_x
                || branch_chain.target_distinct_mana_values != chain.target_distinct_mana_values
                || branch_chain.target_constraint != chain.target_constraint
            {
                return None;
            }
            chain.could_add_mana |= branch_chain.could_add_mana;
            chain.moves_library |= branch_chain.moves_library;
            Some(branch_chain.effects)
        };
        let then_effects = run_branch(true_sub)?;
        let else_effects = run_branch(false_sub)?;
        Some(vec![format!(
            "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[{}] }}",
            then_effects.join(", "),
            else_effects.join(", ")
        )])
    }

    /// Compares a player's library count against a single targeted player's library
    /// (`Amount::LibrarySize(PlayerRel::Chosen)`), e.g. *Jon Irenicus, the Exile*.
    fn wave24a_player_library_compare(
        &self,
        var: &str,
        cmp: &str,
        target: Option<&str>,
        single_target: bool,
    ) -> Option<String> {
        if !single_target || !target.is_some_and(|t| t.starts_with("TargetSpec::Player(")) {
            return None;
        }
        let cmp = cmp.trim();
        if cmp.len() < 3 {
            return None;
        }
        let (op_code, rhs_var) = cmp.split_at(2);
        let op = match op_code {
            "GE" => "AmountCmp::AtLeast",
            "GT" => "AmountCmp::GreaterThan",
            "LE" => "AmountCmp::AtMost",
            "LT" => "AmountCmp::LessThan",
            "EQ" => "AmountCmp::Equal",
            "NE" => "AmountCmp::NotEqual",
            _ => return None,
        };
        let lib_expr = |svar: &str| -> Option<&'static str> {
            match self.svars.get(svar.trim())?.trim() {
                "Count$CardsInYourLibrary" | "Count$ValidLibrary Card.YouOwn" => {
                    Some("Amount::LibrarySize(PlayerRel::You)")
                }
                "Count$ValidLibrary Card.TargetedPlayerOwn"
                | "Count$ValidLibrary Card.TargetedPlayerCtrl" => {
                    Some("Amount::LibrarySize(PlayerRel::Chosen)")
                }
                _ => None,
            }
        };
        let left = lib_expr(var)?;
        let right = lib_expr(rhs_var)?;
        (left != right).then(|| {
            format!("Condition::AmountCompare {{ left: &{left}, op: {op}, right: &{right} }}")
        })
    }

    /// Checks that a branch arm (`FalseSubAbility$`) only runs `Defined$ Targeted`
    /// effects so that choosing 0 targets on a `TargetMin$ 0` ability is a no-op.
    fn wave24a_sub_only_acts_on_target(&self, start: &str) -> bool {
        let mut cursor = Some(start.trim().to_string());
        let mut steps = 0usize;
        while let Some(name) = cursor.take() {
            steps += 1;
            if steps > 6 {
                return false;
            }
            let Some(body) = self.svars.get(&name) else {
                return false;
            };
            let Some((api, sp)) = Params::parse(body) else {
                return false;
            };
            if api == "Cleanup" {
                cursor = sp.peek("SubAbility").map(|s| s.trim().to_string());
                continue;
            }
            if !matches!(sp.peek("Defined"), Some("Targeted" | "ParentTarget")) {
                return false;
            }
            cursor = sp.peek("SubAbility").map(|s| s.trim().to_string());
        }
        true
    }

    #[allow(clippy::too_many_lines)]
    fn wave24a_branch_condition(
        &mut self,
        var: &str,
        cmp: &str,
        target: Option<&str>,
        single_target: bool,
    ) -> Option<(String, bool)> {
        let raw = self
            .svars
            .get(var.trim())
            .map_or(var.trim(), String::as_str)
            .trim()
            .to_string();
        if !raw.starts_with("Targeted$Valid ")
            && let Some(cond) = self
                .choices_svar_condition(var, cmp)
                .or_else(|| self.svar_condition_clause(var, cmp))
                .or_else(|| self.wave7_svar_condition(var, cmp))
                .or_else(|| Self::wave16_svar_condition(var.trim(), cmp))
                .or_else(|| self.wave11_amount_compare_condition(var, cmp, true))
                .or_else(|| self.wave28_dice_svar_condition(var, cmp))
                .or_else(|| self.wave24a_player_library_compare(var, cmp, target, single_target))
        {
            return Some((cond, false));
        }
        let cmp = cmp.trim();
        let bool_polarity = match cmp {
            "GE1" | "EQ1" | "GT0" => Some(true),
            "EQ0" | "LT1" | "LE0" => Some(false),
            _ => None,
        };
        if let Some(rest) = raw.strip_prefix("Count$Valid Card.Self+counters_GE")
            && let Some((num_raw, code)) = rest.split_once('_')
            && !code.contains(['+', '.', ',', ' ', '!'])
            && let Ok(n) = num_raw.parse::<u8>()
            && n >= 1
            && let Some(kind) = counter_kind(code)
            && let Some(pos) = bool_polarity
        {
            let base = format!("Condition::CountersOnSelf({kind}, {n})");
            return Some((
                if pos {
                    base
                } else {
                    format!("Condition::Not(&{base})")
                },
                false,
            ));
        }
        let obj_target =
            single_target && target.is_some_and(|t| t.starts_with("TargetSpec::Object("));
        if obj_target
            && let Some(valid) = raw.strip_prefix("Targeted$Valid ")
            && let Some(pos) = bool_polarity
        {
            let expr = self.filter_expr(valid.trim())?;
            let filter_name = self.body.filter_static("BRANCH", &expr);
            let base = format!(
                "Condition::ObjectMatches {{ what: &TargetSpec::Object(&Filter::Any), \
                 filter: &{filter_name} }}"
            );
            return Some((
                if pos {
                    base
                } else {
                    format!("Condition::Not(&{base})")
                },
                true,
            ));
        }
        if obj_target && let Some(code) = raw.strip_prefix("Targeted$CardCounters.") {
            let code = code.trim();
            if matches!(code, "ENERGY" | "POISON" | "RAD" | "Experience") {
                return None;
            }
            let kind = counter_kind(code)?;
            let min_opt: Option<(u16, bool)> = if let Some(n_raw) = cmp.strip_prefix("GE") {
                let n = n_raw.parse::<u16>().ok()?;
                (n >= 1).then_some((n, true))
            } else if let Some(n_raw) = cmp.strip_prefix("GT") {
                let n = n_raw.parse::<u16>().ok()?.checked_add(1)?;
                Some((n, true))
            } else if matches!(cmp, "EQ0" | "LT1" | "LE0") {
                Some((1, false))
            } else {
                None
            };
            let (min_n, pos) = min_opt?;
            let filter_expr = format!("Filter::CountersAtLeast({kind}, {min_n})");
            let filter_name = self.body.filter_static("BRANCH", &filter_expr);
            let base = format!(
                "Condition::ObjectMatches {{ what: &TargetSpec::Object(&Filter::Any), \
                 filter: &{filter_name} }}"
            );
            return Some((
                if pos {
                    base
                } else {
                    format!("Condition::Not(&{base})")
                },
                true,
            ));
        }
        let event_valid = if self.trigger_mode.as_deref() == Some("ChangesZone") {
            raw.strip_prefix("TriggeredCard$Valid ")
        } else if matches!(
            self.trigger_mode.as_deref(),
            Some("Attacks" | "AttackerUnblocked" | "AttackerBlocked")
        ) || (self.trigger_mode.as_deref() == Some("AttackerBlockedByCreature")
            && self
                .block_line
                .as_ref()
                .is_some_and(|(r, _, _)| *r == BlockRole::Blocks))
        {
            raw.strip_prefix("TriggeredAttacker$Valid ")
        } else if self.trigger_mode.as_deref() == Some("Blocks")
            || (self.trigger_mode.as_deref() == Some("AttackerBlockedByCreature")
                && self
                    .block_line
                    .as_ref()
                    .is_some_and(|(r, _, _)| *r == BlockRole::Blocked))
        {
            raw.strip_prefix("TriggeredBlocker$Valid ")
        } else {
            None
        };
        if let Some(valid) = event_valid
            && let Some(pos) = bool_polarity
        {
            let expr = self.filter_expr(valid.trim())?;
            let filter_name = self.body.filter_static("BRANCH", &expr);
            let base = format!(
                "Condition::ObjectMatches {{ what: &TargetSpec::EventObject, \
                 filter: &{filter_name} }}"
            );
            return Some((
                if pos {
                    base
                } else {
                    format!("Condition::Not(&{base})")
                },
                false,
            ));
        }
        if raw == "TriggerCount$Result" && self.trigger_mode.as_deref() == Some("RolledDie") {
            let cond = if let Some(n_raw) = cmp.strip_prefix("GE") {
                let n = n_raw.parse::<u32>().ok()?;
                (n >= 1).then(|| format!("Condition::AmountAtLeast(Amount::EventAmount, {n})"))?
            } else if let Some(n_raw) = cmp.strip_prefix("GT") {
                let n = n_raw.parse::<u32>().ok()?.checked_add(1)?;
                format!("Condition::AmountAtLeast(Amount::EventAmount, {n})")
            } else if let Some(n_raw) = cmp.strip_prefix("LE") {
                let n = n_raw.parse::<u32>().ok()?.checked_add(1)?;
                format!("Condition::Not(&Condition::AmountAtLeast(Amount::EventAmount, {n}))")
            } else if let Some(n_raw) = cmp.strip_prefix("LT") {
                let n = n_raw.parse::<u32>().ok()?;
                (n >= 1).then(|| {
                    format!("Condition::Not(&Condition::AmountAtLeast(Amount::EventAmount, {n}))")
                })?
            } else {
                let n = cmp.strip_prefix("EQ")?.parse::<u32>().ok()?;
                format!(
                    "Condition::AmountCompare {{ left: &Amount::EventAmount, \
                     op: AmountCmp::Equal, right: &Amount::Fixed({n}) }}"
                )
            };
            return Some((cond, false));
        }
        None
    }

    #[allow(clippy::too_many_lines)]
    fn wave24a_divided_counters_chain(&mut self, mut p: Params, chain: &mut Chain) -> Option<()> {
        if self.trigger_mode.is_some()
            && self
                .oracle
                .to_ascii_lowercase()
                .contains("you may distribute")
        {
            return self.deny("optional triggered divided counter distribution".to_string());
        }
        p.claim_label("ValidTgtsDesc", "ValidTgts");
        let Some(valid) = p.take("ValidTgts") else {
            return self.deny("`PutCounter` `DividedAsYouChoose$` without `ValidTgts$`".into());
        };
        let spec = self.target_spec(&valid, "PutCounter")?;
        if !spec.starts_with("TargetSpec::Object(") {
            return self.deny("a non-object divided counter target requirement".into());
        }
        let Some(code) = p.take("CounterType") else {
            return self.deny("`PutCounter` `DividedAsYouChoose$` without `CounterType$`".into());
        };
        if matches!(code.as_str(), "ENERGY" | "POISON" | "RAD" | "Experience") {
            return self.deny(format!("divided player counter `{code}`"));
        }
        let Some(kind) = counter_kind(&code) else {
            return self.deny(format!("counter `{code}`"));
        };
        let Some(raw_num) = p.take("CounterNum") else {
            return self.deny("`PutCounter` `DividedAsYouChoose$` without `CounterNum$`".into());
        };
        let Some(raw_div) = p.take("DividedAsYouChoose") else {
            return self.deny("missing `DividedAsYouChoose$`".into());
        };
        let Some(amount) = self.wave24a_divided_counter_amount(&raw_num) else {
            return self.deny(format!("divided counter count `{raw_num}`"));
        };
        if self.wave24a_divided_counter_amount(&raw_div).as_deref() != Some(amount.as_str()) {
            return self.deny("counter count and announced division have different totals".into());
        }
        let fixed_total = amount
            .strip_prefix("Amount::Fixed(")
            .and_then(|s| s.strip_suffix(')'))
            .and_then(|s| s.parse::<u32>().ok());
        if fixed_total == Some(0) {
            return self.deny("divided counter total of zero".into());
        }
        let target_min = p.take("TargetMin");
        let target_max = p.take("TargetMax");
        let (target_up_to, target_range): (Option<u8>, Option<(u8, u8)>) =
            match (target_min.as_deref(), target_max.as_deref()) {
                (Some(raw_min @ ("0" | "1")), Some(raw_max)) => {
                    let min: u8 = u8::from(raw_min != "0");
                    let max_u8 = if let Ok(n) = raw_max.trim().parse::<u8>() {
                        if n == 0 || n == u8::MAX || n < min {
                            return self.deny(format!(
                                "divided counter distribution with `TargetMax$ {raw_max}`"
                            ));
                        }
                        if let Some(total) = fixed_total
                            && u32::from(n) > total
                        {
                            return self.deny(
                                "divided counter maximum targets exceeds counter total".into(),
                            );
                        }
                        n
                    } else if fixed_total.is_none()
                        && (raw_max.trim() == raw_num.trim() || raw_max.trim() == raw_div.trim())
                    {
                        u8::MAX
                    } else {
                        return self.deny(format!(
                            "divided counter distribution with `TargetMax$ {raw_max}`"
                        ));
                    };
                    match (min, max_u8) {
                        (0, m) => (Some(m), None),
                        (1, 1) => (None, None),
                        (1, m) => (None, Some((1, m))),
                        _ => unreachable!(),
                    }
                }
                _ => {
                    return self.deny(
                        "triggered divided counter distribution with unsupported target bounds"
                            .into(),
                    );
                }
            };
        p.take("IsCurse");
        let next = p.take("SubAbility");
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `PutCounter.{key}`"));
        }
        chain.target = Some(spec.clone());
        chain.target_up_to = target_up_to;
        chain.target_range = target_range;
        chain.effects.push(format!(
            "Effect::PutCountersDivided {{ kind: {kind}, amount: {amount} }}"
        ));
        if let Some(next_name) = next {
            self.chain_sub_ability(Some(next_name), chain)?;
            if chain.target.as_deref() != Some(spec.as_str())
                || chain.second_target.is_some()
                || chain.target_is_x
                || chain.target_up_to_x
                || chain.has_times_kicked_target()
                || chain.target_up_to != target_up_to
                || chain.target_exact.is_some()
                || chain.target_range != target_range
                || chain.could_add_mana
                || chain
                    .effects
                    .iter()
                    .skip(1)
                    .any(|e| e.contains("DealDamageDivided") || e.contains("PutCountersDivided"))
            {
                return self.deny("an unsupported continuation after divided counters".into());
            }
        }
        Some(())
    }

    fn wave24a_divided_counter_amount(&mut self, raw: &str) -> Option<String> {
        const RESOLUTION_ONLY: &[&str] = &[
            "ThisWay",
            "TargetPower",
            "TargetToughness",
            "TargetCmc",
            "Sacrificed",
            "TappedPower",
            "EventAmount",
            "EventPower",
            "EventLastToughness",
            "EventManaValue",
            "LastDieRoll",
            "CoinsWonThisResolution",
            "Amount::Neg",
            "TargetsPutIntoGraveyard",
        ];
        let trimmed = raw.trim();
        if self.trigger_is_self
            && self.trigger_mode.as_deref() == Some("ChangesZone")
            && let Some(def) = self.svars.get(trimmed).map(|s| s.trim())
            && let Some(code) = def.strip_prefix("TriggeredCard$CardCounters.")
            && !matches!(code.trim(), "ENERGY" | "POISON" | "RAD" | "Experience")
            && let Some(kind) = counter_kind(code.trim())
        {
            return Some(format!("Amount::CountersOnSource({kind})"));
        }
        let expr = self.amount_or_count_ext(trimmed)?;
        if RESOLUTION_ONLY.iter().any(|bad| expr.contains(bad)) {
            return None;
        }
        Some(expr)
    }

    #[allow(clippy::too_many_lines)]
    fn wave24a_single_excess_damage_chain(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(spec)?;
        if api != "DealDamage" {
            return None;
        }
        p.drop_prose();
        let excess_var = p.take("ExcessSVar")?.trim().to_string();
        if excess_var.is_empty() || self.svars.contains_key(&excess_var) {
            return None;
        }
        let require_creature_target = match p.take("ExcessSVarCondition").as_deref() {
            None | Some("Card.targetedBy") => false,
            Some("Creature") => true,
            Some(_) => return None,
        };
        let sub_name = p.take("SubAbility")?;
        p.claim_label("ValidTgtsDesc", "ValidTgts");
        let valid = p.take("ValidTgts")?;
        let target_spec = self.target_spec(&valid, "DealDamage")?;
        if matches!(
            target_spec.as_str(),
            "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent"
        ) {
            return None;
        }
        match (
            p.take("TargetMin").as_deref(),
            p.take("TargetMax").as_deref(),
        ) {
            (None, None) | (Some("1"), None | Some("1")) => {}
            (Some("0"), None | Some("1")) => {
                chain.target_up_to = Some(1);
            }
            _ => return None,
        }
        let raw_dmg = p.take("NumDmg")?;
        let dmg = self.amount_or_count_ext(&raw_dmg)?;
        let may = match p.take("OptionalDecider").as_deref() {
            None => false,
            Some("You") => true,
            Some(_) => return None,
        };
        if p.take("DamageMap").is_some_and(|v| v != "True") || !p.exhausted() {
            return None;
        }
        let dmg_eff = format!("Effect::DealDamage {{ amount: {dmg}, target: {target_spec} }}");
        let first_eff = if may {
            format!("Effect::MayDo {{ effects: &[{dmg_eff}] }}")
        } else {
            dmg_eff
        };
        chain.target = Some(target_spec);
        let follow = self.wave24a_excess_damage_followup(
            &sub_name,
            &excess_var,
            "Amount::ThisWay(ThisWay::ExcessDamage)",
            require_creature_target,
            chain,
        )?;
        chain.effects.push(first_eff);
        chain.effects.extend(follow);
        Some(())
    }

    fn wave24a_bite_excess_damage_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let excess_var = p.take("ExcessSVar")?.trim().to_string();
        if excess_var.is_empty() || self.svars.contains_key(&excess_var) {
            return None;
        }
        if !matches!(
            p.take("ExcessSVarCondition").as_deref(),
            None | Some("Card.targetedBy")
        ) {
            return None;
        }
        if p.take("DamageMap").is_some_and(|v| v != "True") {
            return None;
        }
        let mut out = self.bite_effect(p)?;
        if !p.exhausted() {
            return None;
        }
        let sub_name = sub.take()?;
        let follow = self.wave24a_excess_damage_followup(
            &sub_name,
            &excess_var,
            "Amount::ThisWay(ThisWay::ExcessDamage)",
            false,
            chain,
        )?;
        out.extend(follow);
        Some(out)
    }

    fn wave24a_fight_excess_damage_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let excess_var = p.take("ExcessSVar")?.trim().to_string();
        if excess_var.is_empty() || self.svars.contains_key(&excess_var) {
            return None;
        }
        let excess_amt = match p.take("ExcessSVarCondition").as_deref() {
            None => "Amount::ThisWay(ThisWay::ExcessDamage)",
            Some("Creature.targetedBy+OppCtrl")
                if chain
                    .second_target
                    .as_deref()
                    .is_some_and(|t| t.starts_with("TargetSpec::Object(")) =>
            {
                "Amount::ThisWayBy { what: ThisWay::ExcessDamage, \
                 who: PlayerRel::SecondTargetPlayerOrController }"
            }
            Some(_) => return None,
        };
        let mut out = self.fight_effect(p, true, false)?;
        if !p.exhausted() {
            return None;
        }
        let sub_name = sub.take()?;
        let follow =
            self.wave24a_excess_damage_followup(&sub_name, &excess_var, excess_amt, false, chain)?;
        out.extend(follow);
        Some(out)
    }

    #[allow(clippy::too_many_lines)]
    fn wave24a_excess_damage_followup(
        &mut self,
        sub_name: &str,
        excess_var: &str,
        excess_amt: &str,
        require_creature_target: bool,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let body = self.svars.get(sub_name.trim())?.clone();
        let (sub_api, mut sp) = Params::parse(&body)?;
        sp.drop_prose();
        sp.take("IfDesc");
        if sp.has("ValidTgts") || sp.has("UnlessCost") || sp.has("AtEOT") {
            return None;
        }
        let cond = if let Some(check_var) = sp.take("ConditionCheckSVar") {
            if check_var.trim() != excess_var {
                return None;
            }
            let min_excess: u32 = match sp.take("ConditionSVarCompare").as_deref() {
                None | Some("GE1" | "GT0") => 1,
                Some(cmp) => {
                    if let Some(n) = cmp.strip_prefix("GE").and_then(|s| s.parse::<u32>().ok())
                        && n >= 1
                    {
                        n
                    } else {
                        let n = cmp.strip_prefix("GT").and_then(|s| s.parse::<u32>().ok())?;
                        n.checked_add(1)?
                    }
                }
            };
            let base = format!("Condition::AmountAtLeast({excess_amt}, {min_excess})");
            Some(if require_creature_target {
                format!(
                    "Condition::All(&[Condition::ObjectMatches {{ \
                     what: &TargetSpec::Object(&Filter::Any), filter: &Filter::CREATURE }}, \
                     {base}])"
                )
            } else {
                base
            })
        } else {
            if sp.has("ConditionSVarCompare") || require_creature_target {
                return None;
            }
            None
        };
        let mut used_excess = cond.is_some();
        let resolve_amt = |tx: &mut Self, raw: &str, used: &mut bool| -> Option<String> {
            if raw.trim() == excess_var {
                *used = true;
                Some(excess_amt.to_string())
            } else {
                tx.amount_or_count_ext(raw)
            }
        };
        let next_sub = sp.take("SubAbility");
        if next_sub.is_some() {
            return None;
        }
        let effects = match sub_api.as_str() {
            "GainLife" => {
                if !matches!(sp.take("Defined").as_deref(), None | Some("You")) {
                    return None;
                }
                let raw = sp.take("LifeAmount")?;
                let amt = resolve_amt(self, &raw, &mut used_excess)?;
                vec![format!("Effect::GainLife {{ amount: {amt} }}")]
            }
            "LoseLife" => {
                let who = self.wave11_player_of_line(
                    sp.take("Defined").as_deref(),
                    chain.target.as_deref(),
                    false,
                )?;
                let raw = sp.take("LifeAmount")?;
                let amt = resolve_amt(self, &raw, &mut used_excess)?;
                vec![format!(
                    "Effect::LoseLife {{ amount: {amt}, target: {who} }}"
                )]
            }
            "Draw" => {
                let who = self.wave11_player_of_line(
                    sp.take("Defined").as_deref(),
                    chain.target.as_deref(),
                    false,
                )?;
                let raw = sp.take("NumCards").unwrap_or_else(|| "1".to_string());
                let amt = resolve_amt(self, &raw, &mut used_excess)?;
                chain.moves_library = true;
                if who == "PlayerRel::You" {
                    if let Some(n) = amt
                        .strip_prefix("Amount::Fixed(")
                        .and_then(|s| s.strip_suffix(')'))
                    {
                        vec![format!("Effect::draw({n})")]
                    } else {
                        vec![format!("Effect::DrawCards {{ amount: {amt} }}")]
                    }
                } else {
                    vec![format!(
                        "Effect::DrawCardsFor {{ amount: {amt}, who: {who} }}"
                    )]
                }
            }
            "Investigate" => {
                let who = match (sp.take("Defined"), sp.take("ValidPlayer")) {
                    (Some(_), Some(_)) => return None,
                    (Some(d), None) | (None, Some(d)) => self.player_rel(Some(&d)),
                    (None, None) => Some("PlayerRel::You"),
                };
                if who != Some("PlayerRel::You") {
                    return None;
                }
                let raw = sp.take("Num").unwrap_or_else(|| "1".to_string());
                let amt = resolve_amt(self, &raw, &mut used_excess)?;
                let tokens = self.tokens?;
                let tok = tokens.body_fixed(CLUE_TOKEN_SCRIPT, self.cats)?;
                let token = format!("&generated_tokens::{}", tok.constant);
                if amt == "Amount::Fixed(1)" {
                    vec![format!("Effect::CreateToken {{ token: {token} }}")]
                } else {
                    vec![format!(
                        "Effect::CreateTokenN {{ token: {token}, amount: {amt} }}"
                    )]
                }
            }
            "Token" => {
                if !matches!(sp.take("TokenOwner").as_deref(), None | Some("You")) {
                    return None;
                }
                let tapped = match sp.take("TokenTapped").as_deref() {
                    None => false,
                    Some("True") => true,
                    Some(_) => return None,
                };
                let raw = sp.take("TokenAmount").unwrap_or_else(|| "1".to_string());
                let amt = resolve_amt(self, &raw, &mut used_excess)?;
                let stem = sp.take("TokenScript")?;
                let tokens = self.tokens?;
                let tok = tokens.body_fixed(&stem, self.cats)?;
                let token = format!("&generated_tokens::{}", tok.constant);
                if tapped {
                    vec![format!(
                        "Effect::CreateTokenModified {{ token: {token}, amount: {amt}, \
                         tapped: true, haste: false }}"
                    )]
                } else if amt == "Amount::Fixed(1)" {
                    vec![format!("Effect::CreateToken {{ token: {token} }}")]
                } else {
                    vec![format!(
                        "Effect::CreateTokenN {{ token: {token}, amount: {amt} }}"
                    )]
                }
            }
            "Discover" => {
                if !matches!(sp.take("Defined").as_deref(), None | Some("You")) {
                    return None;
                }
                let raw = sp.take("Num")?;
                let amt = resolve_amt(self, &raw, &mut used_excess)?;
                chain.moves_library = true;
                if let Some(n) = amt
                    .strip_prefix("Amount::Fixed(")
                    .and_then(|s| s.strip_suffix(')'))
                {
                    vec![format!("Effect::Discover {{ mana_value: {n} }}")]
                } else {
                    vec![format!("Effect::DiscoverAmount {{ mana_value: {amt} }}")]
                }
            }
            "Amass" => {
                if !matches!(sp.take("Defined").as_deref(), None | Some("You")) {
                    return None;
                }
                let raw_type = sp.take("Type")?;
                let subtype = self
                    .cats
                    .const_path_of(SubtypeKind::Creature, raw_type.trim())?;
                let stem = format!("b_0_0_{}_army", raw_type.trim().to_ascii_lowercase());
                let tokens = self.tokens?;
                let tok = tokens.body_fixed(&stem, self.cats)?;
                let raw_num = sp.take("Num")?;
                let amt = resolve_amt(self, &raw_num, &mut used_excess)?;
                vec![format!(
                    "Effect::Amass {{ token: &generated_tokens::{}, subtype: {subtype}, \
                     amount: {amt} }}",
                    tok.constant
                )]
            }
            "Empower" => {
                if !matches!(sp.take("Defined").as_deref(), None | Some("You"))
                    || sp.take("Type").as_deref() != Some("Jace")
                {
                    return None;
                }
                let raw_num = sp.take("Num")?;
                let amt = resolve_amt(self, &raw_num, &mut used_excess)?;
                vec![format!(
                    "Effect::Empower {{ token: &generated_tokens::JACE_PLANESWALKER_BLUE, amount: {amt} }}"
                )]
            }
            "Scry" => {
                if !matches!(sp.take("Defined").as_deref(), None | Some("You")) {
                    return None;
                }
                let raw = sp.take("ScryNum")?;
                let amt = resolve_amt(self, &raw, &mut used_excess)?;
                vec![format!("Effect::Scry {{ amount: {amt} }}")]
            }
            "Surveil" => {
                if !matches!(sp.take("Defined").as_deref(), None | Some("You")) {
                    return None;
                }
                let raw = sp.take("Amount")?;
                let amt = resolve_amt(self, &raw, &mut used_excess)?;
                chain.moves_library = true;
                vec![format!("Effect::Surveil {{ amount: {amt} }}")]
            }
            _ => return None,
        };
        if !sp.exhausted() || !used_excess {
            return None;
        }
        Some(if let Some(c) = cond {
            vec![format!(
                "Effect::IfCondition {{ condition: {c}, then: &[{}], otherwise: &[] }}",
                effects.join(", ")
            )]
        } else {
            effects
        })
    }

    #[allow(clippy::too_many_lines)]
    fn wave24a_remembered_chain(
        &mut self,
        api: &str,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        flags: LineFlags,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if api == "Mill" && self.sub_is_api(sub.as_deref(), "Branch") {
            return self.wave24a_mill_remembered_branch_chain(p, sub, target, flags, chain);
        }
        if api == "Mill" && self.sub_is_api(sub.as_deref(), "Draw") {
            return self.wave24a_mill_remembered_compare_draw_chain(p, sub, target, flags, chain);
        }
        if api == "ChangeZone"
            && flags.targets_here
            && p.peek("Origin") == Some("Battlefield")
            && p.peek("Destination") == Some("Exile")
            && sub.is_some()
            && !self.sub_is_api(sub.as_deref(), "DelayedTrigger")
            && !self.sub_is_api(sub.as_deref(), "ChangeZone")
        {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effs) =
                self.wave24a_exile_then_sub_return_at_end_step(p, sub, target, chain)
            {
                return Some(effs);
            }
            *p = saved_p;
            *sub = saved_sub;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
        }
        if api == "ChangeZone"
            && !flags.targets_here
            && p.peek("Origin") == Some("Hand")
            && p.peek("Destination") == Some("Battlefield")
            && self.sub_is_api(sub.as_deref(), "Attach")
        {
            return self.wave24a_hand_to_bf_attach_if_equipment(p, sub);
        }
        if api == "ChangeZone"
            && flags.targets_here
            && flags.single_target
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Exile")
            && self.sub_is_api(sub.as_deref(), "CopyPermanent")
        {
            return self.wave24a_exile_gy_and_copy_permanent(p, sub, target);
        }
        if api == "ChangeZone"
            && flags.targets_here
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Battlefield")
            && (self.sub_is_api(sub.as_deref(), "Attach")
                || self.sub_is_api(sub.as_deref(), "Pump")
                || self.sub_is_api(sub.as_deref(), "CopyPermanent")
                || self.sub_is_api(sub.as_deref(), "Explore"))
        {
            return self.wave24a_reanimate_attach_or_temp_pump(p, sub, target, flags.single_target);
        }
        if api == "ChangeZoneAll"
            && !flags.targets_here
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Battlefield")
            && self.sub_is_api(sub.as_deref(), "PumpAll")
        {
            return self.wave24a_reanimate_all_modified(p, sub);
        }
        if api == "ChangeZoneAll"
            && !flags.targets_here
            && matches!(
                (p.peek("Origin"), p.peek("Destination")),
                (Some("Battlefield" | "Graveyard"), Some("Exile"))
            )
            && (self.sub_is_api(sub.as_deref(), "Incubate")
                || self.sub_is_api(sub.as_deref(), "Empower"))
        {
            return self.wave24a_cz_all_remembered_count_chain(p, sub, target, flags);
        }
        if api == "ChangeZone"
            && matches!(
                (p.peek("Origin"), p.peek("Destination")),
                (Some("Graveyard" | "Battlefield"), Some("Exile"))
                    | (Some("Graveyard"), Some("Hand"))
            )
            && sub.is_some()
        {
            let saved_p = p.clone();
            let saved_sub = sub.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effs) = self.wave24a_cz_remembered_followup(p, sub, target, flags, chain) {
                return Some(effs);
            }
            *p = saved_p;
            *sub = saved_sub;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
        }
        if api == "ChangeZone"
            && flags.targets_here
            && flags.single_target
            && p.peek("Origin") == Some("Graveyard")
            && p.peek("Destination") == Some("Exile")
            && self.sub_is_api(sub.as_deref(), "Token")
            && let Some(effs) = self.try_exile_gy_token_counter_chain(p, sub, target)
        {
            return Some(effs);
        }
        if api == "ChangeZone"
            && !flags.targets_here
            && p.peek("Origin") == Some("Library")
            && p.peek("Destination") == Some("Battlefield")
            && p.peek("NoShuffle") == Some("True")
            && sub.is_some()
            && let Some(effs) = self.try_search_library_conditional_repeat_shuffle(
                p,
                sub,
                target,
                flags.targets_here,
            )
        {
            return Some(effs);
        }
        if api == "ChangeZoneAll"
            && !flags.targets_here
            && p.peek("Destination") == Some("Exile")
            && sub.is_some()
            && let Some(effs) = self.try_change_zone_all_remembered_exile_play(p, sub)
        {
            return Some(effs);
        }
        if api == "ChangeZone"
            && flags.targets_here
            && flags.single_target
            && p.peek("Origin") == Some("Graveyard")
            && matches!(
                p.peek("Destination"),
                Some("Hand" | "Battlefield" | "Library" | "Exile")
            )
            && sub.is_some()
        {
            return self.wave24a_cz_gy_remembered_target_stat_chain(p, sub, target, chain);
        }
        None
    }

    fn wave24a_take_optional_cleanup(
        &self,
        cursor: Option<String>,
        sub: &mut Option<String>,
    ) -> Option<()> {
        let Some(name) = cursor else {
            *sub = None;
            return Some(());
        };
        if let Some(body) = self.svars.get(name.trim())
            && let Some((c_api, mut cp)) = Params::parse(body)
        {
            cp.drop_prose();
            if c_api == "Cleanup" && cp.take("ClearRemembered").as_deref() == Some("True") {
                let after = cp.take("SubAbility");
                if !cp.exhausted() {
                    return None;
                }
                *sub = after;
                return Some(());
            }
        }
        *sub = Some(name);
        Some(())
    }

    /// `Mill | RememberMilled$ True | SubAbility$ DBBranch` where `DBBranch`
    /// branches on `Remembered$Valid <filter>` or `Remembered$Amount` (e.g.
    /// Lorehold Excavation).
    #[allow(clippy::too_many_lines)]
    fn wave24a_mill_remembered_branch_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        flags: LineFlags,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let who = self.wave11_player_of_line(p.peek("Defined"), target, flags.targets_a_player)?;
        let is_single_mill =
            Self::is_single_player_rel(who) && matches!(p.peek("NumCards"), None | Some("1"));
        if p.take("RememberMilled").as_deref() != Some("True") {
            return None;
        }
        if let Some(forget) = p.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        let mut out = self.effect_of_with_prior("Mill", p, target, flags)?;
        if !p.exhausted() {
            return None;
        }
        let branch_name = sub.take()?;
        let branch_body = self.svars.get(branch_name.trim())?.clone();
        let (b_api, mut bp) = Params::parse(&branch_body)?;
        bp.drop_prose();
        if b_api != "Branch" || bp.has("ValidTgts") || bp.has("Defined") {
            return None;
        }
        let var = bp.take("BranchConditionSVar")?;
        let cmp = bp
            .take("BranchConditionSVarCompare")
            .unwrap_or_else(|| "GE1".to_string());
        let true_sub = bp.take("TrueSubAbility");
        let false_sub = bp.take("FalseSubAbility");
        let after_branch = bp.take("SubAbility");
        if (true_sub.is_none() && false_sub.is_none()) || !bp.exhausted() {
            return None;
        }
        let raw = self
            .svars
            .get(var.trim())
            .map_or(var.trim(), String::as_str)
            .trim()
            .to_string();
        let filter_ref = if matches!(raw.as_str(), "Remembered$Amount" | "Count$RememberedSize") {
            "&Filter::Any".to_string()
        } else {
            let valid = raw
                .strip_prefix("Remembered$Valid ")
                .or_else(|| raw.strip_prefix("RememberedLKI$Valid "))?;
            self.this_way_filter_ref(valid, true, "MILLED")?
        };
        let amt = format!("Amount::ThisWay(ThisWay::Milled({filter_ref}))");
        let cond = match cmp.trim() {
            "GE1" | "GT0" => format!("Condition::AmountAtLeast({amt}, 1)"),
            "EQ1" if is_single_mill => format!("Condition::AmountAtLeast({amt}, 1)"),
            "EQ0" | "LT1" | "LE0" => format!("Condition::Not(&Condition::AmountAtLeast({amt}, 1))"),
            c if c.starts_with("GE") => {
                let n = c[2..].parse::<u32>().ok().filter(|&n| n >= 1)?;
                format!("Condition::AmountAtLeast({amt}, {n})")
            }
            _ => return None,
        };
        let mut run_arm = |arm: Option<String>| -> Option<Vec<String>> {
            let Some(name) = arm else {
                return Some(Vec::new());
            };
            let body = self.svars.get(name.trim())?.clone();
            if body.contains("Remembered") || body.contains("IsRemembered") {
                return None;
            }
            let mut branch_chain = Chain {
                target: chain.target.clone(),
                target_is_x: chain.target_is_x,
                target_up_to_x: chain.target_up_to_x,
                target_up_to: chain.target_up_to,
                target_exact: chain.target_exact,
                target_unique: chain.target_unique,
                target_distinct_mana_values: chain.target_distinct_mana_values,
                target_constraint: chain.target_constraint,
                second_target: chain.second_target.clone(),
                second_target_up_to: chain.second_target_up_to,
                ..Chain::default()
            };
            self.chain(&body, &mut branch_chain)?;
            if branch_chain.effects.is_empty()
                || branch_chain.target != chain.target
                || branch_chain.target_constraint != chain.target_constraint
                || branch_chain.second_target != chain.second_target
            {
                return None;
            }
            chain.could_add_mana |= branch_chain.could_add_mana;
            chain.moves_library |= branch_chain.moves_library;
            Some(branch_chain.effects)
        };
        let then_effs = run_arm(true_sub)?;
        let else_effs = run_arm(false_sub)?;
        self.wave24a_take_optional_cleanup(after_branch, sub)?;
        out.push(format!(
            "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[{}] }}",
            then_effs.join(", "),
            else_effs.join(", ")
        ));
        Some(out)
    }

    /// "You may put an [filter] card from your hand onto the battlefield. If
    /// it's an Equipment, attach it to [this]" (The Invincible Iron Man).
    fn wave24a_hand_to_bf_attach_if_equipment(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || p.take("Origin").as_deref() != Some("Hand")
            || p.take("Destination").as_deref() != Some("Battlefield")
            || p.take("RememberChanged").as_deref() != Some("True")
            || !matches!(p.take("DefinedPlayer").as_deref(), None | Some("You"))
            || !matches!(p.take("Hidden").as_deref(), None | Some("True"))
            || !matches!(p.take("Tapped").as_deref(), None | Some("False"))
            || !matches!(p.take("Mandatory").as_deref(), None | Some("False"))
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        p.take("SelectPrompt");
        p.claim_label("ChangeTypeDesc", "ChangeType");
        let optional = match p.take("Optional").as_deref() {
            Some("You" | "True") => true,
            None => self.oracle.to_ascii_lowercase().contains("you may put"),
            Some(_) => return None,
        };
        if !optional {
            return None;
        }
        let raw_valid = p.take("ChangeType")?;
        if !p.exhausted() {
            return None;
        }
        let cleaned = Self::strip_your_graveyard_owner(&raw_valid).unwrap_or(raw_valid);
        let filter_expr = self.filter_expr_in_zone(&cleaned, true)?;
        let attach_name = sub.take()?;
        let attach_body = self.svars.get(attach_name.trim())?.clone();
        let (a_api, mut ap) = Params::parse(&attach_body)?;
        ap.drop_prose();
        if a_api != "Attach"
            || ap.take("Object").as_deref() != Some("Remembered")
            || ap.take("Defined").as_deref() != Some("Self")
            || ap.take("ConditionDefined").as_deref() != Some("Remembered")
            || !matches!(
                ap.take("ConditionPresent").as_deref(),
                Some("Equipment" | "Card.Equipment" | "Artifact.Equipment")
            )
            || !matches!(
                ap.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "EQ1" | "GT0")
            )
        {
            return None;
        }
        let after = ap.take("SubAbility");
        if !ap.exhausted() {
            return None;
        }
        self.wave24a_take_optional_cleanup(after, sub)?;
        let name = self.body.filter_static("PUT_FROM_HAND", &filter_expr);
        Some(vec![format!(
            "Effect::MayPutFromHandOntoBattlefieldAttachIfEquipment {{ filter: &{name} }}"
        )])
    }

    fn wave24a_take_copy_riders(p: &mut Params) -> Option<(bool, bool, CopyHaste, &'static str)> {
        let tapped = match p
            .take("TokenTapped")
            .or_else(|| p.take("Tapped"))
            .as_deref()
        {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let attacking = match p.take("TokenAttacking").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let haste_until_eot = CopyHaste::take(p)?;
        let cleanup = match p.take("AtEOT").as_deref() {
            None => "CopyCleanup::None",
            Some("Sacrifice") => "CopyCleanup::SacrificeAtNextEndStep",
            Some("Exile") => "CopyCleanup::ExileAtNextEndStep",
            Some("SacrificeCombat") => "CopyCleanup::SacrificeAtEndOfCombat",
            Some("ExileCombat") => "CopyCleanup::ExileAtEndOfCombat",
            Some(_) => return None,
        };
        Some((tapped, attacking, haste_until_eot, cleanup))
    }

    /// "Exile [up to one] target card from a graveyard. [If you do,] create a
    /// token that's a copy of that card / this creature" (Anikthea, Ardyn,
    /// Blastoneuron, Séance, Uchuulon).
    #[allow(clippy::too_many_lines)]
    fn wave24a_exile_gy_and_copy_permanent(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let target = target.filter(|t| t.starts_with("TargetSpec::CardInGraveyard("))?;
        if self.overload_cost.is_some()
            || p.has("Hidden")
            || self.has_linked_exile_reader()
            || p.take("Origin").as_deref() != Some("Graveyard")
            || p.take("Destination").as_deref() != Some("Exile")
            || p.take("RememberChanged").as_deref() != Some("True")
            || !matches!(
                p.take("ForgetOtherRemembered").as_deref(),
                None | Some("True")
            )
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
            || !p.exhausted()
        {
            return None;
        }
        let copy_name = sub.take()?;
        let copy_body = self.svars.get(copy_name.trim())?.clone();
        let (c_api, mut cp) = Params::parse(&copy_body)?;
        cp.drop_prose();
        if c_api != "CopyPermanent"
            || cp.has("Populate")
            || cp.has("Choices")
            || cp.has("RememberTokens")
            || cp.has("AtEOTCondition")
            || cp.has("ConditionDefined")
            || cp.has("ConditionCheckSVar")
            || cp.has("ConditionPresent")
        {
            return None;
        }
        let defined = cp.take("Defined")?;
        let (tapped, attacking, haste_until_eot, cleanup) =
            Self::wave24a_take_copy_riders(&mut cp)?;
        let mods = self.copy_mods(&mut cp, false)?;
        let mods_list = mods.join(", ");
        let controller =
            self.player_of_line(cp.take("Controller").as_deref(), Some(target), false)?;
        let (copy_target, amount) = match defined.as_str() {
            "Remembered" => {
                let amt = match cp.take("NumCopies") {
                    None => "Amount::Fixed(1)".to_string(),
                    Some(raw) => self.amount_or_count_ext(&raw)?,
                };
                (target.to_string(), amt)
            }
            "Self" if !self.on_a_spell => {
                let raw = cp.take("NumCopies")?;
                let def = self
                    .svars
                    .get(raw.trim())
                    .map_or(raw.trim(), String::as_str)
                    .trim();
                if !matches!(def, "Remembered$Amount" | "Count$RememberedSize") {
                    return None;
                }
                (
                    "TargetSpec::ThisObject".to_string(),
                    "Amount::ThisWay(ThisWay::ExiledFromGraveyard(&Filter::Any))".to_string(),
                )
            }
            _ => return None,
        };
        let after = cp.take("SubAbility");
        if !cp.exhausted() {
            return None;
        }
        self.wave24a_take_optional_cleanup(after, sub)?;
        let copy = haste_until_eot.on(&format!(
            "Effect::CreateTokenCopy {{ target: {copy_target}, controller: {controller}, \
             amount: {amount}, mods: &[{mods_list}], tapped: {tapped}, attacking: {attacking}, \
             haste_until_eot: {haste_until_eot}, cleanup: {cleanup} }}"
        ));
        Some(vec![
            format!("Effect::exile({target})"),
            format!(
                "Effect::IfCondition {{ \
                 condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ExiledFromGraveyard(&Filter::Any)), 1), \
                 then: &[{copy}], otherwise: &[] }}"
            ),
        ])
    }

    fn wave24a_pump_kw_bits(raw: &str) -> Option<String> {
        let mut bits = Vec::new();
        for part in raw.split('&').map(str::trim).filter(|s| !s.is_empty()) {
            let bit = keyword_const(part)?;
            bits.push(bit);
        }
        if bits.is_empty() {
            return None;
        }
        bits.into_iter()
            .map(str::to_string)
            .reduce(|acc, k| format!("{acc}.union({k})"))
    }

    /// Reanimate from graveyard with Equipment attachment (`Pre-War Formalwear`)
    /// or temporary keyword/P&T pump (`Rydia, Summoner of Mist`).
    #[allow(clippy::too_many_lines)]
    fn wave24a_reanimate_attach_or_temp_pump(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        single_target: bool,
    ) -> Option<Vec<String>> {
        let target = target.filter(|t| t.starts_with("TargetSpec::CardInGraveyard("))?;
        if p.has("Hidden")
            || p.take("Origin").as_deref() != Some("Graveyard")
            || p.take("Destination").as_deref() != Some("Battlefield")
            || p.take("RememberChanged").as_deref() != Some("True")
            || !matches!(
                p.take("ForgetOtherRemembered").as_deref(),
                None | Some("True")
            )
            || !matches!(p.take("GainControl").as_deref(), None | Some("True"))
            || !matches!(p.take("ChangeNum").as_deref(), None | Some("1"))
        {
            return None;
        }
        let tapped = match p.take("Tapped").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let counters = match p.take("WithCountersType") {
            None => {
                if p.has("WithCountersAmount") {
                    return None;
                }
                None
            }
            Some(code) => {
                let kind = counter_kind(&code)?;
                let raw_n = p
                    .take("WithCountersAmount")
                    .unwrap_or_else(|| "1".to_string());
                let amt = self.amount_or_count_ext(&raw_n)?;
                Some((kind, amt))
            }
        };
        if !p.exhausted() {
            return None;
        }
        let next_name = sub.take()?;
        let next_body = self.svars.get(next_name.trim())?.clone();
        let (s_api, mut sp) = Params::parse(&next_body)?;
        sp.drop_prose();
        if s_api == "Attach" {
            if !single_target
                || self.on_a_spell
                || tapped
                || !self.type_line.split_whitespace().any(|w| w == "Equipment")
                || sp.take("Defined").as_deref() != Some("Remembered")
            {
                return None;
            }
            let after = sp.take("SubAbility");
            if !sp.exhausted() {
                return None;
            }
            self.wave24a_take_optional_cleanup(after, sub)?;
            let ctr_expr = match counters {
                None => "None".to_string(),
                Some((kind, amt)) => {
                    let fixed = amt
                        .strip_prefix("Amount::Fixed(")
                        .and_then(|s| s.strip_suffix(')'))
                        .and_then(|s| s.parse::<u16>().ok())?;
                    format!("Some(({kind}, {fixed}))")
                }
            };
            return Some(vec![
                format!(
                    "Effect::GraveyardToBattlefield {{ target: {target}, \
                     owner_control: false, counters: {ctr_expr} }}"
                ),
                format!("Effect::AttachSelf {{ target: {target} }}"),
            ]);
        }
        if s_api == "Pump" {
            if sp.take("Defined").as_deref() != Some("Remembered")
                || sp.has("ValidTgts")
                || sp.has("AtEOT")
                || sp.has("UnlessCost")
                || sp.has("PumpZone")
            {
                return None;
            }
            let duration = match sp.take("Duration").as_deref() {
                None | Some("UntilEndOfTurn") => "Duration::UntilEndOfTurn",
                Some("UntilEndOfCombat") => "Duration::UntilEndOfCombat",
                Some("UntilYourNextTurn") => "Duration::UntilYourNextTurn",
                Some(_) => return None,
            };
            let mut mods = Vec::new();
            if let Some(kws) = sp.take("KW") {
                let bits = Self::wave24a_pump_kw_bits(&kws)?;
                mods.push(format!("Modifier::AddKeyword({bits})"));
            }
            match (sp.take("NumAtt"), sp.take("NumDef")) {
                (None, None) => {}
                (a, d) => {
                    let pa = self.plain_num(a.as_deref().unwrap_or("0"))?;
                    let pd = self.plain_num(d.as_deref().unwrap_or("0"))?;
                    let pa = i8::try_from(pa).ok()?;
                    let pd = i8::try_from(pd).ok()?;
                    if pa != 0 || pd != 0 {
                        mods.push(format!("Modifier::ModifyPT({pa}, {pd})"));
                    }
                }
            }
            let after = sp.take("SubAbility");
            if mods.is_empty() || !sp.exhausted() {
                return None;
            }
            self.wave24a_take_optional_cleanup(after, sub)?;
            let ctr_expr = match counters {
                None => "None".to_string(),
                Some((kind, amt)) => format!("Some(({kind}, {amt}))"),
            };
            return Some(vec![format!(
                "Effect::MoveAndModify {{ subject: MoveSubject::Target({target}), \
                 expected_origin: Some(ZoneRef::Graveyard), blink: false, owner_control: false, \
                 tapped: {tapped}, face: None, counters: {ctr_expr}, modifiers: &[{}], \
                 duration: {duration}, attach_source: false, when_source_leaves: None }}",
                mods.join(", ")
            )]);
        }
        if s_api == "CopyPermanent" {
            if !single_target
                || tapped
                || sp.take("Defined").as_deref() != Some("Remembered")
                || sp.has("Populate")
                || sp.has("Choices")
                || sp.has("RememberTokens")
                || sp.has("AtEOTCondition")
                || sp.has("ValidTgts")
            {
                return None;
            }
            let mut clauses = Vec::new();
            if let Some(var) = sp.take("ConditionCheckSVar") {
                let cmp = sp
                    .take("ConditionSVarCompare")
                    .unwrap_or_else(|| "GE1".to_string());
                let clause = self
                    .svar_condition_clause(&var, &cmp)
                    .or_else(|| self.wave7_svar_condition(&var, &cmp))
                    .or_else(|| self.wave11_amount_compare_condition(&var, &cmp, true))?;
                clauses.push(clause);
            } else if sp.has("ConditionSVarCompare") {
                return None;
            }
            let on_bf_filter_expr = if let Some(cdef) = sp.take("ConditionDefined") {
                if cdef != "Remembered"
                    || !matches!(
                        sp.take("ConditionCompare").as_deref(),
                        None | Some("GE1" | "EQ1" | "GT0")
                    )
                {
                    return None;
                }
                let present = sp.take("ConditionPresent")?;
                sp.take("ConditionDescription");
                if matches!(present.trim(), "Card" | "Permanent") {
                    "Filter::InZone(ZoneRef::Battlefield)".to_string()
                } else {
                    let inner = self.filter_expr(present.trim())?;
                    format!("Filter::And(&[Filter::InZone(ZoneRef::Battlefield), {inner}])")
                }
            } else {
                if sp.has("ConditionPresent") || sp.has("ConditionCompare") {
                    return None;
                }
                "Filter::InZone(ZoneRef::Battlefield)".to_string()
            };
            let bf_filter = self
                .body
                .filter_static("REANIMATE_COPY", &on_bf_filter_expr);
            clauses.push(format!(
                "Condition::ObjectMatches {{ what: &TargetSpec::Object(&Filter::Any), \
                 filter: &{bf_filter} }}"
            ));
            let (cp_tapped, attacking, haste_until_eot, cleanup) =
                Self::wave24a_take_copy_riders(&mut sp)?;
            let mods = self.copy_mods(&mut sp, false)?;
            let mods_list = mods.join(", ");
            let controller =
                self.player_of_line(sp.take("Controller").as_deref(), Some(target), false)?;
            let amount = match sp.take("NumCopies") {
                None => "Amount::Fixed(1)".to_string(),
                Some(raw) => self.amount_or_count_ext(&raw)?,
            };
            let after = sp.take("SubAbility");
            if !sp.exhausted() {
                return None;
            }
            self.wave24a_take_optional_cleanup(after, sub)?;
            let ctr_expr = match counters {
                None => "None".to_string(),
                Some((kind, amt)) => {
                    let fixed = amt
                        .strip_prefix("Amount::Fixed(")
                        .and_then(|s| s.strip_suffix(')'))
                        .and_then(|s| s.parse::<u16>().ok())?;
                    format!("Some(({kind}, {fixed}))")
                }
            };
            let full_cond = if clauses.len() == 1 {
                clauses.pop()?
            } else {
                format!("Condition::All(&[{}])", clauses.join(", "))
            };
            let copy = haste_until_eot.on(&format!(
                "Effect::CreateTokenCopy {{ target: {target}, controller: {controller}, \
                 amount: {amount}, mods: &[{mods_list}], tapped: {cp_tapped}, \
                 attacking: {attacking}, haste_until_eot: {haste_until_eot}, \
                 cleanup: {cleanup} }}"
            ));
            return Some(vec![
                format!(
                    "Effect::GraveyardToBattlefield {{ target: {target}, \
                     owner_control: false, counters: {ctr_expr} }}"
                ),
                format!(
                    "Effect::IfCondition {{ condition: {full_cond}, \
                     then: &[{copy}], otherwise: &[] }}"
                ),
            ]);
        }
        if s_api == "Explore" {
            if !single_target
                || tapped
                || sp.take("Defined").as_deref() != Some("Remembered")
                || sp.has("ValidTgts")
                || sp.has("AtEOT")
                || sp.has("UnlessCost")
                || sp.has("Condition")
                || sp.has("ConditionDefined")
                || sp.has("ConditionPresent")
                || sp.has("ConditionCheckSVar")
            {
                return None;
            }
            let num: usize = match sp.take("Num").as_deref().map(str::trim) {
                None => 1,
                Some(raw) => raw
                    .parse::<usize>()
                    .ok()
                    .filter(|&n| (1..=10).contains(&n))?,
            };
            let after = sp.take("SubAbility");
            if !sp.exhausted() {
                return None;
            }
            self.wave24a_take_optional_cleanup(after, sub)?;
            let ctr_expr = match counters {
                None => "None".to_string(),
                Some((kind, amt)) => {
                    let fixed = amt
                        .strip_prefix("Amount::Fixed(")
                        .and_then(|s| s.strip_suffix(')'))
                        .and_then(|s| s.parse::<u16>().ok())?;
                    format!("Some(({kind}, {fixed}))")
                }
            };
            let bf_filter = self
                .body
                .filter_static("REANIMATE_BF", "Filter::InZone(ZoneRef::Battlefield)");
            let explores: Vec<String> =
                vec![format!("Effect::Explore {{ target: {target} }}"); num];
            return Some(vec![
                format!(
                    "Effect::GraveyardToBattlefield {{ target: {target}, \
                     owner_control: false, counters: {ctr_expr} }}"
                ),
                format!(
                    "Effect::IfCondition {{ \
                     condition: Condition::ObjectMatches {{ what: &TargetSpec::Object(&Filter::Any), \
                     filter: &{bf_filter} }}, \
                     then: &[{}], otherwise: &[] }}",
                    explores.join(", ")
                ),
            ]);
        }
        None
    }

    /// `ChangeZoneAll | Origin$ Graveyard | Destination$ Battlefield | RememberChanged$ True`
    /// followed by `PumpAll | ValidCards$ Card.IsRemembered | KW$ ...` (Wake the Past).
    fn wave24a_reanimate_all_modified(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if p.take("Origin").as_deref() != Some("Graveyard")
            || p.take("Destination").as_deref() != Some("Battlefield")
            || p.take("RememberChanged").as_deref() != Some("True")
            || !matches!(
                p.take("ForgetOtherRemembered").as_deref(),
                None | Some("True")
            )
            || !matches!(p.take("GainControl").as_deref(), None | Some("True"))
        {
            return None;
        }
        let tapped = match p.take("Tapped").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let raw_type = p.take("ChangeType")?;
        if !p.exhausted() {
            return None;
        }
        let cleaned = Self::strip_your_graveyard_owner(&raw_type)?;
        let filter_expr = self.filter_expr_in_zone(&cleaned, true)?;
        let next_name = sub.take()?;
        let next_body = self.svars.get(next_name.trim())?.clone();
        let (s_api, mut sp) = Params::parse(&next_body)?;
        sp.drop_prose();
        if s_api != "PumpAll"
            || !matches!(
                sp.take("ValidCards").as_deref(),
                Some("Card.IsRemembered" | "Permanent.IsRemembered")
            )
            || sp.has("Defined")
            || sp.has("AtEOT")
            || sp.has("UnlessCost")
        {
            return None;
        }
        let duration = match sp.take("Duration").as_deref() {
            None | Some("UntilEndOfTurn") => "Duration::UntilEndOfTurn",
            Some("Permanent") => "Duration::Indefinitely",
            Some("UntilEndOfCombat") => "Duration::UntilEndOfCombat",
            Some("UntilYourNextTurn") => "Duration::UntilYourNextTurn",
            Some(_) => return None,
        };
        let mut mods = Vec::new();
        if let Some(kws) = sp.take("KW") {
            let bits = Self::wave24a_pump_kw_bits(&kws)?;
            mods.push(format!("Modifier::AddKeyword({bits})"));
        }
        match (sp.take("NumAtt"), sp.take("NumDef")) {
            (None, None) => {}
            (a, d) => {
                let pa = self.plain_num(a.as_deref().unwrap_or("0"))?;
                let pd = self.plain_num(d.as_deref().unwrap_or("0"))?;
                let pa = i8::try_from(pa).ok()?;
                let pd = i8::try_from(pd).ok()?;
                if pa != 0 || pd != 0 {
                    mods.push(format!("Modifier::ModifyPT({pa}, {pd})"));
                }
            }
        }
        let after = sp.take("SubAbility");
        if mods.is_empty() || !sp.exhausted() {
            return None;
        }
        self.wave24a_take_optional_cleanup(after, sub)?;
        let filter_name = self.body.filter_static("REANIMATE", &filter_expr);
        Some(vec![format!(
            "Effect::MoveAndModify {{ \
             subject: MoveSubject::AllInZone {{ zone: ZoneSel::GraveyardYou, filter: &{filter_name} }}, \
             expected_origin: Some(ZoneRef::Graveyard), blink: false, owner_control: false, \
             tapped: {tapped}, face: None, counters: None, modifiers: &[{}], \
             duration: {duration}, attach_source: false, when_source_leaves: None }}",
            mods.join(", ")
        )])
    }

    /// Handles `ChangeZone | RememberChanged$ True` follow-ups missed by
    /// `remembered_this_way_chain`:
    /// - `ConditionZone$ Exile` on `Graveyard/Battlefield -> Exile` (Corpse Appraiser)
    /// - Combined `ConditionDefined$ Remembered` + `Remembered$Valid` amount on
    ///   `Graveyard -> Exile` (Graveyard Trespasser // Graveyard Glutton)
    /// - `Defined$ TargetedOwner` on `Graveyard -> Exile` `LoseLife` (Carrion Locust)
    /// - `Graveyard -> Hand` single-target `ConditionDefined$ Remembered | ConditionPresent$`
    ///   (Innistrad Charm)
    #[allow(clippy::too_many_lines)]
    fn wave24a_cz_remembered_followup(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        flags: LineFlags,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let origin = p.peek("Origin")?.to_string();
        let dest = p.peek("Destination")?.to_string();
        let is_gy_hand = origin == "Graveyard" && dest == "Hand";
        let is_exile = dest == "Exile" && matches!(origin.as_str(), "Graveyard" | "Battlefield");
        if !is_gy_hand && !is_exile {
            return None;
        }
        if is_gy_hand
            && (!flags.targets_here
                || !flags.single_target
                || chain.target_up_to.is_some()
                || p.has("Hidden")
                || !target.is_some_and(|t| t.starts_with("TargetSpec::CardInGraveyard(")))
        {
            return None;
        }
        if p.take("RememberChanged").as_deref() != Some("True") {
            return None;
        }
        if let Some(forget) = p.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        let mut out = self.effect_of_with_prior("ChangeZone", p, target, flags)?;
        if !p.exhausted() {
            return None;
        }
        let this_way_variant = if origin == "Graveyard" {
            ("ExiledFromGraveyard", true, "EXILED_GY")
        } else {
            ("ExiledFromBattlefield", false, "EXILED")
        };
        let is_single_action = flags.single_target
            && !p.has("Hidden")
            && matches!(p.peek("ChangeNum"), None | Some("1"));
        let mut cursor = sub.take();
        let mut consumed = false;
        let mut used_imprint = false;
        let mut pending_cond: Option<String> = None;
        let mut pending_body: Vec<String> = Vec::new();
        let mut steps = 0usize;
        while let Some(name) = cursor.take() {
            steps += 1;
            if steps > 6 {
                return None;
            }
            let body = self.svars.get(name.trim())?.clone();
            let (s_api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if s_api == "Cleanup" && sp.take("ClearRemembered").as_deref() == Some("True") {
                if used_imprint {
                    sp.take("ClearImprinted");
                }
                *sub = sp.take("SubAbility");
                if !sp.exhausted() {
                    return None;
                }
                break;
            }
            if sp.peek("ConditionDefined") != Some("Remembered")
                || sp.peek("ConditionPresent").is_none()
                || sp.has("ValidTgts")
                || sp.has("UnlessCost")
                || sp.has("AtEOT")
            {
                *sub = Some(name);
                break;
            }
            if is_exile
                && let Some(cz) = sp.take("ConditionZone")
                && cz != "Exile"
            {
                return None;
            }
            let cmp = sp.take("ConditionCompare");
            let positive_n = match cmp.as_deref() {
                None | Some("GE1" | "GT0") => Some(1u32),
                Some("EQ1") if is_single_action => Some(1u32),
                Some("EQ0" | "LT1" | "LE0") if is_exile => Some(0u32),
                Some(c) if is_exile && c.starts_with("GE") => {
                    c[2..].parse::<u32>().ok().filter(|&n| n >= 1)
                }
                _ => None,
            }?;
            sp.take("ConditionDefined");
            let present = sp.take("ConditionPresent")?;
            sp.take("ConditionDescription");
            let cond = if is_gy_hand {
                let expr = self.filter_expr_in_zone(present.trim(), true)?;
                let filter_name = self.body.filter_static("RETURNED_GY", &expr);
                format!(
                    "Condition::ObjectMatches {{ what: &TargetSpec::Object(&Filter::Any), \
                     filter: &{filter_name} }}"
                )
            } else {
                let (variant, card_zone, prefix) = this_way_variant;
                let filter_ref = self.this_way_filter_ref(&present, card_zone, prefix)?;
                let amt = format!("Amount::ThisWay(ThisWay::{variant}({filter_ref}))");
                if positive_n == 0 {
                    format!("Condition::Not(&Condition::AmountAtLeast({amt}, 1))")
                } else {
                    format!("Condition::AmountAtLeast({amt}, {positive_n})")
                }
            };
            let mut next = sp.take("SubAbility");
            let step_effects = if is_exile
                && s_api == "Token"
                && let Some((effs, paired)) = self.try_cz_remembered_token_imprint_counter(
                    &mut sp,
                    &mut next,
                    target,
                    this_way_variant,
                    flags,
                ) {
                used_imprint |= paired;
                effs
            } else if is_exile
                && matches!(s_api.as_str(), "LoseLife" | "GainLife")
                && (sp.peek("Defined") == Some("TargetedOwner")
                    || sp.peek("LifeAmount").is_some_and(|raw| {
                        self.wave24a_resolve_exiled_count_amount(raw, this_way_variant)
                            .is_some()
                    }))
            {
                let who = match sp.take("Defined").as_deref() {
                    Some("TargetedOwner")
                        if origin == "Graveyard"
                            && flags.single_target
                            && target
                                .is_some_and(|t| t.starts_with("TargetSpec::CardInGraveyard(")) =>
                    {
                        "PlayerRel::ControllerOfTarget"
                    }
                    other => self.wave11_player_of_line(other, target, false)?,
                };
                let raw_amt = sp.take("LifeAmount")?;
                let amt = self
                    .wave24a_resolve_exiled_count_amount(&raw_amt, this_way_variant)
                    .or_else(|| self.amount_or_count_ext(&raw_amt))?;
                if !sp.exhausted() {
                    return None;
                }
                if s_api == "LoseLife" {
                    vec![format!(
                        "Effect::LoseLife {{ amount: {amt}, target: {who} }}"
                    )]
                } else if who == "PlayerRel::You" {
                    vec![format!("Effect::GainLife {{ amount: {amt} }}")]
                } else {
                    vec![format!(
                        "Effect::GainLifeFor {{ amount: {amt}, who: {who} }}"
                    )]
                }
            } else {
                if sp
                    .entries
                    .iter()
                    .any(|(_, v)| v.contains("Remembered") || v.contains("IsRemembered"))
                {
                    return None;
                }
                chain.could_add_mana |= s_api == "Mana";
                chain.moves_library |= matches!(
                    s_api.as_str(),
                    "Draw" | "Mill" | "Surveil" | "Dig" | "DigUntil"
                );
                let effs = self.effect_of_followup(&s_api, &mut sp, target)?;
                if !sp.exhausted() {
                    return None;
                }
                effs
            };
            if step_effects.is_empty() {
                return None;
            }
            if pending_cond.as_deref() == Some(cond.as_str()) {
                pending_body.extend(step_effects);
            } else {
                if let Some(prev) = pending_cond.take() {
                    out.push(format!(
                        "Effect::IfCondition {{ condition: {prev}, then: &[{}], otherwise: &[] }}",
                        pending_body.join(", ")
                    ));
                    pending_body.clear();
                }
                pending_cond = Some(cond);
                pending_body.extend(step_effects);
            }
            consumed = true;
            cursor = next;
        }
        if let Some(prev) = pending_cond.take() {
            out.push(format!(
                "Effect::IfCondition {{ condition: {prev}, then: &[{}], otherwise: &[] }}",
                pending_body.join(", ")
            ));
        }
        consumed.then_some(out)
    }

    fn wave24a_resolve_exiled_count_amount(
        &mut self,
        raw: &str,
        this_way_variant: (&'static str, bool, &'static str),
    ) -> Option<String> {
        let def = self
            .svars
            .get(raw.trim())
            .map_or(raw.trim(), String::as_str)
            .trim()
            .to_string();
        let (variant, card_zone, prefix) = this_way_variant;
        let filter_ref = if matches!(def.as_str(), "Remembered$Amount" | "Count$RememberedSize") {
            "&Filter::Any".to_string()
        } else {
            let valid = def
                .strip_prefix("Remembered$Valid ")
                .or_else(|| def.strip_prefix("RememberedLKI$Valid "))?;
            self.this_way_filter_ref(valid, card_zone, prefix)?
        };
        Some(format!("Amount::ThisWay(ThisWay::{variant}({filter_ref}))"))
    }

    /// Single-target `ChangeZone` from Graveyard (`RememberChanged$ True`)
    /// followed by effects reading the target's power/toughness/mana value
    /// (`Remembered$CardPower` / `CardToughness` / `CardManaCost`) via CR 608.2h
    /// `Amount::TargetPower` / `TargetToughness` / `TargetCmc` (Mirkwood Elk,
    /// Queen's Bay Paladin, Volcanic Vision, Golbez, Lagonna-Band Storyteller).
    #[allow(clippy::too_many_lines)]
    fn wave24a_cz_gy_remembered_target_stat_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let target = target.filter(|t| t.starts_with("TargetSpec::CardInGraveyard("))?;
        if p.has("Hidden") || p.take("RememberChanged").as_deref() != Some("True") {
            return None;
        }
        if let Some(forget) = p.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        let dest = p.peek("Destination")?.to_string();
        let mut out = self.change_zone(p, Some(target), true, true)?;
        if !p.exhausted() {
            return None;
        }
        let mut cursor = sub.take();
        let mut consumed = false;
        let mut steps = 0usize;
        while let Some(name) = cursor.take() {
            steps += 1;
            if steps > 4 {
                return None;
            }
            let body = self.svars.get(name.trim())?.clone();
            let (s_api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if s_api == "Cleanup" && sp.take("ClearRemembered").as_deref() == Some("True") {
                *sub = sp.take("SubAbility");
                if !sp.exhausted() {
                    return None;
                }
                break;
            }
            if sp.has("ValidTgts")
                || sp.has("UnlessCost")
                || sp.has("AtEOT")
                || sp.has("ConditionDefined")
                || sp.has("ConditionPresent")
            {
                *sub = Some(name);
                break;
            }
            let cond = if let Some(var) = sp.take("ConditionCheckSVar") {
                let cmp = sp
                    .take("ConditionSVarCompare")
                    .unwrap_or_else(|| "GE1".to_string());
                Some(
                    self.svar_condition_clause(&var, &cmp)
                        .or_else(|| self.wave7_svar_condition(&var, &cmp))
                        .or_else(|| self.wave11_amount_compare_condition(&var, &cmp, true))?,
                )
            } else {
                if sp.has("ConditionSVarCompare") {
                    return None;
                }
                None
            };
            let next = sp.take("SubAbility");
            let step_eff = match s_api.as_str() {
                "GainLife" => {
                    let who = self.wave11_player_of_line(
                        sp.take("Defined").as_deref(),
                        Some(target),
                        false,
                    )?;
                    let amt = self.wave24a_remembered_target_stat(&sp.take("LifeAmount")?)?;
                    if !sp.exhausted() {
                        return None;
                    }
                    if who == "PlayerRel::You" {
                        format!("Effect::GainLife {{ amount: {amt} }}")
                    } else {
                        format!("Effect::GainLifeFor {{ amount: {amt}, who: {who} }}")
                    }
                }
                "LoseLife" => {
                    let who = self.wave11_player_of_line(
                        sp.take("Defined").as_deref(),
                        Some(target),
                        false,
                    )?;
                    let amt = self.wave24a_remembered_target_stat(&sp.take("LifeAmount")?)?;
                    if !sp.exhausted() {
                        return None;
                    }
                    format!("Effect::LoseLife {{ amount: {amt}, target: {who} }}")
                }
                "DamageAll" => {
                    if sp.has("ValidPlayers") || sp.has("Defined") {
                        return None;
                    }
                    sp.claim_label("ValidDescription", "ValidCards");
                    let valid = sp.take("ValidCards")?;
                    let amt = self.wave24a_remembered_target_stat(&sp.take("NumDmg")?)?;
                    if !sp.exhausted() {
                        return None;
                    }
                    let expr = self.filter_expr(&valid)?;
                    let filter_name = self.body.filter_static("DAMAGE_ALL", &expr);
                    format!("Effect::DealDamageEach {{ amount: {amt}, filter: &{filter_name} }}")
                }
                "Draw" => {
                    let who = self.wave11_player_of_line(
                        sp.take("Defined").as_deref(),
                        Some(target),
                        false,
                    )?;
                    let amt = self.wave24a_remembered_target_stat(&sp.take("NumCards")?)?;
                    if !sp.exhausted() {
                        return None;
                    }
                    chain.moves_library = true;
                    if who == "PlayerRel::You" {
                        format!("Effect::DrawCards {{ amount: {amt} }}")
                    } else {
                        format!("Effect::DrawCardsFor {{ amount: {amt}, who: {who} }}")
                    }
                }
                _ => {
                    *sub = Some(name);
                    break;
                }
            };
            let gated = if let Some(c) = cond {
                format!(
                    "Effect::IfCondition {{ condition: {c}, then: &[{step_eff}], otherwise: &[] }}"
                )
            } else if dest == "Exile" && chain.target_up_to.is_some() {
                format!(
                    "Effect::IfCondition {{ \
                     condition: Condition::AmountAtLeast(Amount::ThisWay(ThisWay::ExiledFromGraveyard(&Filter::Any)), 1), \
                     then: &[{step_eff}], otherwise: &[] }}"
                )
            } else {
                step_eff
            };
            out.push(gated);
            consumed = true;
            cursor = next;
        }
        consumed.then_some(out)
    }

    fn wave24a_remembered_target_stat(&self, raw: &str) -> Option<&'static str> {
        let def = self
            .svars
            .get(raw.trim())
            .map_or(raw.trim(), String::as_str)
            .trim();
        match def {
            "Remembered$CardPower" | "RememberedLKI$CardPower" => Some("Amount::TargetPower"),
            "Remembered$CardToughness" | "RememberedLKI$CardToughness" => {
                Some("Amount::TargetToughness")
            }
            "Remembered$CardManaCost" | "RememberedLKI$CardManaCost" => Some("Amount::TargetCmc"),
            _ => None,
        }
    }

    /// `Mill | RememberMilled$ True | SubAbility$ DBDraw` where `DBDraw`'s
    /// `NumCards$` is `Count$Compare <Y> <CMP>.<A>.<B>` against
    /// `Y:Remembered$Valid <filter>` (e.g. Predict).
    #[allow(clippy::too_many_lines)]
    fn wave24a_mill_remembered_compare_draw_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        flags: LineFlags,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let who_mill =
            self.wave11_player_of_line(p.peek("Defined"), target, flags.targets_a_player)?;
        let is_single_mill =
            Self::is_single_player_rel(who_mill) && matches!(p.peek("NumCards"), None | Some("1"));
        if p.take("RememberMilled").as_deref() != Some("True") {
            return None;
        }
        if let Some(forget) = p.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        let mut out = self.effect_of_with_prior("Mill", p, target, flags)?;
        if !p.exhausted() {
            return None;
        }
        let draw_name = sub.take()?;
        let draw_body = self.svars.get(draw_name.trim())?.clone();
        let (s_api, mut sp) = Params::parse(&draw_body)?;
        sp.drop_prose();
        if s_api != "Draw"
            || sp.has("ValidTgts")
            || sp.has("UnlessCost")
            || sp.has("AtEOT")
            || sp.has("Optional")
            || sp.has("OptionalDecider")
            || sp.has("Condition")
            || sp.has("ConditionDefined")
            || sp.has("ConditionPresent")
            || sp.has("ConditionCheckSVar")
        {
            return None;
        }
        let who_draw = self.wave11_player_of_line(sp.take("Defined").as_deref(), target, false)?;
        let raw_num = sp.take("NumCards")?;
        let def = self
            .svars
            .get(raw_num.trim())
            .map_or(raw_num.trim(), String::as_str)
            .trim()
            .to_string();
        let rest = def.strip_prefix("Count$Compare ")?;
        let (lhs_var, rhs_part) = rest.split_once(' ')?;
        let (cmp_raw, pair) = rhs_part.split_once('.')?;
        let (a_raw, b_raw) = pair.split_once('.')?;
        if a_raw.is_empty() || b_raw.is_empty() || b_raw.contains('.') {
            return None;
        }
        let lhs_def = self
            .svars
            .get(lhs_var.trim())
            .map_or(lhs_var.trim(), String::as_str)
            .trim()
            .to_string();
        let filter_ref = if matches!(
            lhs_def.as_str(),
            "Remembered$Amount" | "Count$RememberedSize"
        ) {
            "&Filter::Any".to_string()
        } else {
            let valid = lhs_def
                .strip_prefix("Remembered$Valid ")
                .or_else(|| lhs_def.strip_prefix("RememberedLKI$Valid "))?;
            let v = valid.trim();
            if Self::valid_is_unrestricted(v, true) {
                "&Filter::Any".to_string()
            } else if matches!(v, "Card.NamedCard" | "NamedCard") {
                "&Filter::NamedBySource".to_string()
            } else {
                let expr = self.filter_expr_in_zone(v, true)?;
                format!("&{}", self.body.filter_static("MILLED", &expr))
            }
        };
        let amt_milled = format!("Amount::ThisWay(ThisWay::Milled({filter_ref}))");
        let cond = match cmp_raw.trim() {
            "GE1" | "GT0" => format!("Condition::AmountAtLeast({amt_milled}, 1)"),
            "EQ1" if is_single_mill => format!("Condition::AmountAtLeast({amt_milled}, 1)"),
            "EQ0" | "LT1" | "LE0" => {
                format!("Condition::Not(&Condition::AmountAtLeast({amt_milled}, 1))")
            }
            c if c.starts_with("GE") => {
                let n = c[2..].parse::<u32>().ok().filter(|&n| n >= 1)?;
                format!("Condition::AmountAtLeast({amt_milled}, {n})")
            }
            _ => return None,
        };
        let mut draw_arm = |raw_val: &str| -> Option<String> {
            let trimmed = raw_val.trim();
            if trimmed == "0" {
                return Some(String::new());
            }
            let n = self.amount_or_count_ext(trimmed)?;
            if who_draw == "PlayerRel::You" {
                if let Some(fixed) = n
                    .strip_prefix("Amount::Fixed(")
                    .and_then(|s| s.strip_suffix(')'))
                {
                    return Some(format!("Effect::draw({fixed})"));
                }
                return Some(format!("Effect::DrawCards {{ amount: {n} }}"));
            }
            Some(format!(
                "Effect::DrawCardsFor {{ amount: {n}, who: {who_draw} }}"
            ))
        };
        let then_draw = draw_arm(a_raw)?;
        let else_draw = draw_arm(b_raw)?;
        let after = sp.take("SubAbility");
        if !sp.exhausted() {
            return None;
        }
        self.wave24a_take_optional_cleanup(after, sub)?;
        chain.moves_library = true;
        out.push(format!(
            "Effect::IfCondition {{ condition: {cond}, then: &[{then_draw}], \
             otherwise: &[{else_draw}] }}"
        ));
        Some(out)
    }

    /// `ChangeZone | ValidTgts$ ... | Origin$ Battlefield | Destination$ Exile | RememberChanged$ True`
    /// followed by one non-Remembered sub-ability (e.g. `Investigate`) and an
    /// end-step `DelayedTrigger` returning `DelayTriggerRememberedLKI` to the
    /// battlefield under owners' control (Disorder in the Court).
    #[allow(clippy::too_many_lines)]
    fn wave24a_exile_then_sub_return_at_end_step(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || self.has_linked_exile_reader()
            || p.has("Hidden")
            || p.take("Origin").as_deref() != Some("Battlefield")
            || p.take("Destination").as_deref() != Some("Exile")
            || p.take("RememberChanged").as_deref() != Some("True")
            || !matches!(
                p.take("ForgetOtherRemembered").as_deref(),
                None | Some("True")
            )
            || !p.exhausted()
        {
            return None;
        }
        let mid_name = sub.take()?;
        let mid_body = self.svars.get(mid_name.trim())?.clone();
        if mid_body.contains("Remembered") || mid_body.contains("IsRemembered") {
            return None;
        }
        let (m_api, mut mp) = Params::parse(&mid_body)?;
        mp.drop_prose();
        if mp.has("ValidTgts") || mp.has("UnlessCost") || mp.has("AtEOT") {
            return None;
        }
        let del_name = mp.take("SubAbility")?;
        let del_body = self.svars.get(del_name.trim())?.clone();
        let (d_api, mut dp) = Params::parse(&del_body)?;
        dp.drop_prose();
        if d_api != "DelayedTrigger"
            || dp.take("Mode").as_deref() != Some("Phase")
            || !dp
                .take("Phase")
                .is_some_and(|ph| ph.eq_ignore_ascii_case("End of Turn"))
            || !matches!(dp.take("ValidPlayer").as_deref(), None | Some("Player"))
            || !matches!(
                dp.take("RememberObjects").as_deref(),
                Some("RememberedLKI" | "Remembered")
            )
        {
            return None;
        }
        if dp.peek("ConditionDefined") == Some("Remembered")
            && dp.peek("ConditionPresent") == Some("Card")
        {
            dp.take("ConditionDefined");
            dp.take("ConditionPresent");
        }
        let ret_name = dp.take("Execute")?;
        let after_del = dp.take("SubAbility");
        if !dp.exhausted() {
            return None;
        }
        let ret_body = self.svars.get(ret_name.trim())?.clone();
        let (r_api, mut rp) = Params::parse(&ret_body)?;
        rp.drop_prose();
        if r_api != "ChangeZone"
            || !matches!(
                rp.take("Defined").as_deref(),
                Some("DelayTriggerRememberedLKI" | "DelayTriggerRemembered")
            )
            || !matches!(rp.take("Origin").as_deref(), Some("Exile" | "All"))
            || rp.take("Destination").as_deref() != Some("Battlefield")
        {
            return None;
        }
        let tapped = match rp.take("Tapped").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if !rp.exhausted() {
            return None;
        }
        let mid_effects = self.effect_of_followup(&m_api, &mut mp, target)?;
        if mid_effects.is_empty() || !mp.exhausted() {
            return None;
        }
        self.wave24a_take_optional_cleanup(after_del, sub)?;
        chain.could_add_mana |= m_api == "Mana";
        chain.moves_library |= matches!(
            m_api.as_str(),
            "Draw" | "Mill" | "Surveil" | "Dig" | "DigUntil"
        );
        let mut out = vec![if tapped {
            "Effect::ExileAndReturnTappedAtEndStep".to_string()
        } else {
            "Effect::ExileAndReturnAtEndStep".to_string()
        }];
        out.extend(mid_effects);
        Some(out)
    }

    /// `ChangeZoneAll | Origin$ Battlefield/Graveyard | Destination$ Exile | RememberChanged$ True`
    /// followed by `Incubate | Amount$ X` where `X: Remembered$Amount` (Sunfall).
    fn wave24a_cz_all_remembered_count_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<Vec<String>> {
        let origin = p.peek("Origin")?.to_string();
        if p.take("RememberChanged").as_deref() != Some("True") {
            return None;
        }
        if let Some(forget) = p.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        let mut out = self.shuffle_into_library_with_prior(
            p,
            target,
            flags.targets_a_player,
            flags.prior_target_used,
        )?;
        if !p.exhausted() {
            return None;
        }
        let next_name = sub.take()?;
        let next_body = self.svars.get(next_name.trim())?.clone();
        let (s_api, mut sp) = Params::parse(&next_body)?;
        sp.drop_prose();
        if !matches!(s_api.as_str(), "Incubate" | "Empower")
            || sp.has("ValidTgts")
            || sp.has("UnlessCost")
            || sp.has("AtEOT")
            || sp.has("Condition")
            || sp.has("ConditionDefined")
            || sp.has("ConditionPresent")
            || sp.has("ConditionCheckSVar")
        {
            return None;
        }
        let this_way_variant = if origin == "Graveyard" {
            ("ExiledFromGraveyard", true, "EXILED_GY")
        } else {
            ("ExiledFromBattlefield", false, "EXILED")
        };
        if s_api == "Empower" {
            if sp.take("Type").as_deref() != Some("Jace") {
                return None;
            }
            let raw_num = sp.take("Num").or_else(|| sp.take("Amount"))?;
            let count = self.wave24a_resolve_exiled_count_amount(&raw_num, this_way_variant)?;
            let who = self.wave11_player_of_line(sp.take("Defined").as_deref(), target, false)?;
            if who != "PlayerRel::You" {
                return None;
            }
            let after = sp.take("SubAbility");
            if !sp.exhausted() {
                return None;
            }
            self.wave24a_take_optional_cleanup(after, sub)?;
            out.push(format!(
                "Effect::Empower {{ token: &generated_tokens::JACE_PLANESWALKER_BLUE, amount: {count} }}"
            ));
            return Some(out);
        }
        let raw_amt = sp.take("Amount")?;
        let count = self.wave24a_resolve_exiled_count_amount(&raw_amt, this_way_variant)?;
        let who = self.wave11_player_of_line(sp.take("Defined").as_deref(), target, false)?;
        let times: usize = match sp.take("Times").as_deref().map(str::trim) {
            None => 1,
            Some(raw) => raw
                .parse::<usize>()
                .ok()
                .filter(|&n| (1..=10).contains(&n))?,
        };
        let after = sp.take("SubAbility");
        if !sp.exhausted() {
            return None;
        }
        self.wave24a_take_optional_cleanup(after, sub)?;
        let one = format!("Effect::Incubate {{ who: {who}, count: {count} }}");
        out.extend(std::iter::repeat_n(one, times));
        Some(out)
    }

    /// True when a card uses `Defined$ ExiledWith` ONLY to return linked-exile
    /// cards to the battlefield (The Princess Takes Flight, The Measure of a Man)
    /// and no `SVar` reads `Remembered`/`IsRemembered`.
    fn wave24a_unused_linked_exile_remember(&self) -> bool {
        if self.oracle.to_ascii_lowercase().contains("exiled with ") {
            return false;
        }
        let mut readers = 0usize;
        for body in self.svars.values() {
            if body.contains("Remembered") || body.contains("IsRemembered") {
                let is_cleanup = Params::parse(body).is_some_and(|(api, mut cp)| {
                    cp.drop_prose();
                    api == "Cleanup"
                        && cp.take("ClearRemembered").as_deref() == Some("True")
                        && cp.exhausted()
                });
                if !is_cleanup {
                    return false;
                }
            }
            if !body.contains("ExiledWith") {
                continue;
            }
            readers += 1;
            let Some((api, mut rp)) = Params::parse(body) else {
                return false;
            };
            rp.drop_prose();
            rp.take("SubAbility");
            if api != "ChangeZone"
                || rp.take("Defined").as_deref() != Some("ExiledWith")
                || rp.take("Origin").as_deref() != Some("Exile")
                || rp.take("Destination").as_deref() != Some("Battlefield")
                || !rp.exhausted()
            {
                return false;
            }
        }
        readers > 0
    }

    fn wave24a_no_svar_mentions_remembered(&self) -> bool {
        !self.svars.values().any(|s| {
            s.contains("Remembered") || s.contains("IsRemembered") || s.contains("ClearRemembered")
        })
    }

    /// Wave 26c: true when a 2nd-target line can lower through `effect_of_inner`
    /// and run inside `Effect::WithSecondTarget(&[...])`.
    fn wave26c_general_second_target_allowed(
        &self,
        api: &str,
        p: &Params,
        chain: &Chain,
        second_spec: &str,
    ) -> bool {
        if second_spec.starts_with("TargetSpec::CardInFirstTargetsGraveyard(")
            && !matches!(
                chain.target.as_deref(),
                Some("TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
            )
        {
            return false;
        }
        if self.later_line_targets(p.peek("SubAbility"))
            || p.has("UnlessResolveSubs")
            || !matches!(p.peek("Defined"), None | Some("Targeted"))
            || p.has("DamageSource")
            || p.has("Source")
            || p.has("CloneTarget")
            || p.has("Object")
            || p.has("TargetsWithDefinedController")
            || p.peek("ConditionDefined")
                .is_some_and(|d| d.contains("ParentTarget"))
        {
            return false;
        }
        if api != "GainControl" && p.has("NewController") {
            return false;
        }
        match api {
            "ChangeZone" => {
                !p.has("RememberChanged")
                    && !p.has("RememberTargets")
                    && !p.has("RememberLKI")
                    && !p.has("Imprint")
                    && !p.has("ThisDefinedAndTgts")
            }
            "PutCounter" => !p.has("DividedAsYouChoose") && !p.has("Support"),
            "GainControl" => {
                p.peek("NewController").is_none_or(|v| v == "You") && !p.has("AllValid")
            }
            "Phases" => !p.has("WontPhaseInNormal"),
            "DealDamage" => !p.has("DividedAsYouChoose") && !p.has("ExcessSVar"),
            "Effect" => Self::slot_remembered_effect_ok(second_spec, p),
            "Destroy" | "Pump" | "RemoveCounter" | "Tap" | "Untap" | "TapOrUntap" | "Detain"
            | "Goad" | "Animate" | "Regenerate" | "SetState" | "MustBlock" | "Connive"
            | "Explore" | "Suspect" | "CopyPermanent" | "Counter" | "PreventDamage" | "Draw"
            | "Discard" | "Mill" | "GainLife" | "LoseLife" | "Poison" | "Sacrifice" | "SetLife"
            | "SkipPhase" | "TakeInitiative" => true,
            _ => false,
        }
    }

    /// Wave 26c: true when a 2nd-target line safely handles `TargetReq::up_to(..., max)`
    /// with `max > 1` (multiple objects chosen in `second_targets`).
    pub(super) fn wave26c_second_target_multi_ok(api: &str, p: &Params) -> bool {
        matches!(
            api,
            "Destroy"
                | "Tap"
                | "Untap"
                | "Pump"
                | "PutCounter"
                | "Phases"
                | "Goad"
                | "Detain"
                | "Animate"
        ) || (api == "GainControl"
            && p.peek("NewController").is_none_or(|v| v == "You")
            && !p.has("Defined")
            && !p.has("AllValid"))
            || (api == "DealDamage"
                && !p.has("DividedAsYouChoose")
                && matches!(p.peek("DamageSource"), None | Some("ParentTarget"))
                && !p.has("ExcessSVar"))
            || (api == "SetState" && p.peek("Mode") == Some("TurnFaceUp"))
            || (api == "Attach"
                && p.peek("Object") == Some("Targeted")
                && p.peek("Defined") == Some("ParentTarget"))
            || (api == "ChangeZone"
                && (matches!(
                    (p.peek("Origin"), p.peek("Destination")),
                    (
                        Some(
                            "Battlefield"
                                | "Graveyard"
                                | "Stack"
                                | "Battlefield,Stack"
                                | "Stack,Battlefield"
                        ),
                        Some("Hand" | "Exile")
                    ) | (Some("Graveyard"), Some("Battlefield"))
                ) || (matches!(p.peek("Origin"), Some("Battlefield" | "Graveyard"))
                    && p.peek("Destination") == Some("Library")
                    && p.peek("Shuffle") == Some("True"))
                    || (p.peek("Origin") == Some("Battlefield")
                        && p.peek("Destination") == Some("Library")
                        && !p.has("DestinationAlternative")
                        && p.peek("LibraryPosition")
                            .is_some_and(|pos| pos == "-1" || !pos.starts_with('-')))
                    || (p.peek("Origin") == Some("Graveyard")
                        && p.peek("Destination") == Some("Library")
                        && !p.has("Shuffle")
                        && matches!(p.peek("LibraryPosition"), None | Some("0" | "-1")))))
    }

    /// Wave 26c: true when every effect emitted so far leaves Slot 1 on the
    /// battlefield (CR 400.7), so `AttachSlot` can still reference Slot 1.
    fn prior_chain_preserves_first_target_on_battlefield(chain: &Chain) -> bool {
        chain.effects.iter().all(|e| {
            e == "Effect::TapTarget"
                || e == "Effect::UntapTarget"
                || e.starts_with("Effect::PumpTarget")
                || e.starts_with("Effect::AddCounter")
                || e.starts_with("Effect::ModifyTargets")
                || e.starts_with("Effect::continuous(&Filter::This, ")
                || e.starts_with("Effect::GainControlEx")
                || e.starts_with("Effect::Goad")
                || e.starts_with("Effect::Detain")
        })
    }

    /// Wave 26c: 2nd-target `Attach` lowered directly to `Effect::AttachSlot`.
    fn wave26c_attach_slot_second_target(
        &self,
        p: &mut Params,
        chain: &Chain,
        second_spec: &str,
    ) -> Option<Vec<String>> {
        if !second_spec.starts_with("TargetSpec::Object(") {
            return None;
        }
        let optional = match p.take("Optional").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let second_single =
            chain.second_target_up_to.is_none_or(|n| n <= 1) && chain.second_target_range.is_none();
        let first_is_obj = chain
            .target
            .as_deref()
            .is_some_and(|t| t.starts_with("TargetSpec::Object("));
        let first_single = first_is_obj
            && chain.target_exact.is_none()
            && chain.target_range.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && !chain.has_times_kicked_target()
            && chain.target_constraint.is_none()
            && chain.target_up_to.is_none_or(|n| n <= 1);
        match (p.take("Object").as_deref(), p.take("Defined").as_deref()) {
            (Some("ParentTarget"), None)
                if first_is_obj
                    && second_single
                    && Self::prior_chain_preserves_first_target_on_battlefield(chain) =>
            {
                Some(vec![format!(
                    "Effect::AttachSlot {{ object: TargetSlot::First, to: TargetSlot::Second, optional: {optional} }}"
                )])
            }
            (Some("Targeted"), Some("ParentTarget"))
                if first_single
                    && Self::prior_chain_preserves_first_target_on_battlefield(chain) =>
            {
                Some(vec![format!(
                    "Effect::AttachSlot {{ object: TargetSlot::Second, to: TargetSlot::First, optional: {optional} }}"
                )])
            }
            (None | Some("Self"), None) if !self.on_a_spell && second_single => {
                Some(vec![format!(
                    "Effect::AttachSlot {{ object: TargetSlot::This, to: TargetSlot::Second, optional: {optional} }}"
                )])
            }
            _ => None,
        }
    }

    /// Wave 26c: 2nd-target `ChangeZone` acting on `TargetSpec::CardInFirstTargetsGraveyard`
    /// (`TargetOnly | ValidTgts$ Player` -> `ChangeZone | TargetsWithDefinedController$ ParentTarget`).
    /// Handles Exile, Hand, and non-shuffling Library moves (refuses `Shuffle$ True` since
    /// 0-target `up_to` must still shuffle the targeted player's library per CR 701.20).
    fn wave26c_first_target_graveyard_change_zone(
        p: &mut Params,
        target: &str,
    ) -> Option<Vec<String>> {
        if p.take("Origin").as_deref() != Some("Graveyard") {
            return None;
        }
        p.take("IsCurse");
        if p.peek("Mandatory") == Some("True") {
            p.take("Mandatory");
        }
        let dest = p.take("Destination")?;
        let out = match dest.as_str() {
            "Exile" => match p.take("Imprint").as_deref() {
                None => vec![format!("Effect::exile({target})")],
                Some("True") => vec!["Effect::ExileTargetsWithSource".to_string()],
                Some(_) => return None,
            },
            "Hand" => {
                if p.take("ChangeNum").is_some_and(|n| n != "1") {
                    return None;
                }
                vec![format!("Effect::GraveyardToHand {{ target: {target} }}")]
            }
            "Library" => {
                if p.has("Shuffle") {
                    return None;
                }
                match p.take("LibraryPosition").as_deref() {
                    None | Some("0") => {
                        vec![format!("Effect::GraveyardToTop {{ target: {target} }}")]
                    }
                    Some("-1") => vec![format!(
                        "Effect::PutOnBottomOfLibraryFromGraveyard {{ target: {target} }}"
                    )],
                    Some(_) => return None,
                }
            }
            _ => return None,
        };
        if !p.exhausted() {
            return None;
        }
        Some(out)
    }

    /// `Mana Clash`: `Repeat | ValidTgts$ Opponent | RepeatCheckSVar$ V |
    /// RepeatSVarCompare$ GT0 | RepeatSubAbility$ Reset` -> Reset (`StoreSVar` 0)
    /// -> `RepeatEach` (`TargetedAndYou`) -> `FlipCoin` (`Flipper$ Remembered |
    /// NoCall$ True | RememberResult$ True | TailsSubAbility$ Inc`) -> `DamageAll`
    /// (`ValidPlayers$ FlippedTails | NumDmg$ N`) -> Cleanup (`ClearCoinFlips$
    /// True`) -> `Effect::FlipCoinsDamageTailsRepeatUntilBothHeads`.
    fn try_mana_clash_chain(
        &self,
        p: &Params,
        sub: Option<&str>,
        targets_here: bool,
        chain: &Chain,
    ) -> Option<String> {
        if sub.is_some()
            || !targets_here
            || chain.target.as_deref() != Some("TargetSpec::AnyOpponent")
            || !chain.effects.is_empty()
            || chain.second_target.is_some()
            || chain.target_is_x
            || chain.target_up_to_x
            || chain.has_times_kicked_target()
            || chain.target_up_to.is_some()
            || chain.target_exact.is_some()
        {
            return None;
        }
        let mut rp = p.clone();
        let var = rp.take("RepeatCheckSVar")?;
        if rp.take("RepeatSVarCompare").as_deref() != Some("GT0") {
            return None;
        }
        let reset_name = rp.take("RepeatSubAbility")?;
        if !rp.exhausted() {
            return None;
        }
        if !matches!(
            self.svars
                .get(var.trim())
                .map(String::as_str)
                .map(str::trim),
            Some("Number$0" | "Number$ 0")
        ) {
            return None;
        }
        let parse_sub = |name: &str, expected_api: &str| -> Option<Params> {
            let (api, mut sp) = Params::parse(self.svars.get(name.trim())?)?;
            sp.drop_prose();
            (api == expected_api).then_some(sp)
        };
        let mut reset = parse_sub(&reset_name, "StoreSVar")?;
        if reset.take("SVar").as_deref() != Some(var.trim())
            || reset.take("Type").as_deref() != Some("Number")
            || reset.take("Expression").as_deref() != Some("0")
        {
            return None;
        }
        let repeat_each_name = reset.take("SubAbility")?;
        if !reset.exhausted() {
            return None;
        }
        let mut repeat_each = parse_sub(&repeat_each_name, "RepeatEach")?;
        if repeat_each.take("RepeatPlayers").as_deref() != Some("TargetedAndYou") {
            return None;
        }
        let flip_name = repeat_each.take("RepeatSubAbility")?;
        let dmg_name = repeat_each.take("SubAbility")?;
        if !repeat_each.exhausted() {
            return None;
        }
        let mut flip = parse_sub(&flip_name, "FlipCoin")?;
        if flip.take("Flipper").as_deref() != Some("Remembered")
            || flip.take("NoCall").as_deref() != Some("True")
            || flip.take("RememberResult").as_deref() != Some("True")
        {
            return None;
        }
        let tails_name = flip.take("TailsSubAbility")?;
        if !flip.exhausted() {
            return None;
        }
        let mut tails = parse_sub(&tails_name, "StoreSVar")?;
        if tails.take("SVar").as_deref() != Some(var.trim())
            || tails.take("Type").as_deref() != Some("CountSVar")
            || tails.take("Expression").as_deref() != Some(&format!("{}/Plus.1", var.trim()))
            || !tails.exhausted()
        {
            return None;
        }
        let mut dmg = parse_sub(&dmg_name, "DamageAll")?;
        if dmg.take("ValidPlayers").as_deref() != Some("FlippedTails") {
            return None;
        }
        let raw_dmg = dmg.take("NumDmg")?;
        let dmg_amt = self.plain_num(&raw_dmg)?;
        let cleanup_name = dmg.take("SubAbility")?;
        if !dmg.exhausted() {
            return None;
        }
        let mut cleanup = parse_sub(&cleanup_name, "Cleanup")?;
        if cleanup.take("ClearCoinFlips").as_deref() != Some("True") || !cleanup.exhausted() {
            return None;
        }
        Some(format!(
            "Effect::FlipCoinsDamageTailsRepeatUntilBothHeads {{ damage: Amount::Fixed({dmg_amt}) }}"
        ))
    }

    fn only_linked_exile_all_returns(&self) -> bool {
        if self.oracle.to_ascii_lowercase().contains("exiled with ") {
            return false;
        }
        let mut readers = 0usize;
        for body in self.svars.values() {
            if !body.contains("ExiledWith") {
                continue;
            }
            readers += 1;
            let Some((api, mut rp)) = Params::parse(body) else {
                return false;
            };
            rp.drop_prose();
            if api != "ChangeZoneAll"
                || rp.take("ChangeType").as_deref() != Some("Card.ExiledWithSource")
                || rp.take("Origin").as_deref() != Some("Exile")
                || rp.take("Destination").as_deref() != Some("Battlefield")
                || !rp.exhausted()
            {
                return false;
            }
        }
        readers > 0
    }

    /// Lowers `TargetOnly -> ChangeZoneAll` same-name sweep spells and triggers
    /// (*Sever the Bloodline*, *Echoing Truth*, *Legions to Ashes*, *Detention Sphere*,
    /// *Echoing Return*, *Rat King, Verminister*) using `Effect::RememberTargetsThen`
    /// and `Filter::SharesNameWithRemembered`.
    #[allow(clippy::too_many_lines)]
    fn try_target_same_name_zone_all_chain(
        &mut self,
        p: &mut Params,
        targets_here: bool,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> bool {
        if !targets_here
            || chain.target_exact.is_some()
            || chain.target_range.is_some()
            || chain.target_is_x
            || chain.target_up_to_x
            || chain.has_times_kicked_target()
            || chain.target_constraint.is_some()
            || chain.target_up_to.is_some_and(|n| n > 1)
            || p.has("Optional")
        {
            return false;
        }
        let Some(target) = chain.target.as_deref() else {
            return false;
        };
        let saved_p = p.clone();
        p.take("IsCurse");
        if !p.exhausted() {
            *p = saved_p;
            return false;
        }
        let Some(sub_name) = sub.as_deref().map(str::trim) else {
            *p = saved_p;
            return false;
        };
        let Some(sub_body) = self.svars.get(sub_name).cloned() else {
            *p = saved_p;
            return false;
        };
        let Some((s_api, mut cp)) = Params::parse(&sub_body) else {
            *p = saved_p;
            return false;
        };
        cp.drop_prose();
        if s_api != "ChangeZoneAll"
            || cp.has("ValidTgts")
            || cp.has("Condition")
            || cp.has("ConditionDefined")
            || cp.has("ConditionPresent")
            || cp.has("ConditionCheckSVar")
            || cp.has("UnlessCost")
            || cp.has("AtEOT")
            || cp.has("RememberChanged")
            || cp.has("UseAllOriginZones")
        {
            *p = saved_p;
            return false;
        }
        cp.take("IsCurse");
        let Some(origin) = cp.take("Origin") else {
            *p = saved_p;
            return false;
        };
        let Some(dest) = cp.take("Destination") else {
            *p = saved_p;
            return false;
        };
        let defined = cp.take("Defined");
        let tapped = match cp.take("Tapped").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => {
                *p = saved_p;
                return false;
            }
        };
        let Some(change_type) = cp.take("ChangeType") else {
            *p = saved_p;
            return false;
        };
        let next_sub = cp.take("SubAbility");
        if !cp.exhausted() {
            *p = saved_p;
            return false;
        }
        let Some((first_alt, rest_alt)) = change_type.split_once(',') else {
            *p = saved_p;
            return false;
        };
        if !matches!(first_alt.trim(), "TargetedCard.Self" | "Targeted.Self")
            || rest_alt.contains(',')
        {
            *p = saved_p;
            return false;
        }
        let Some((base, attrs)) = rest_alt.trim().split_once('.') else {
            *p = saved_p;
            return false;
        };
        let base = base.trim();
        if !matches!(base, "Permanent" | "Creature" | "Card" | "Targeted") {
            *p = saved_p;
            return false;
        }
        let is_card_zone = origin == "Graveyard";
        let mut saw_same_name = false;
        let mut saw_ctrl_tgt = false;
        let mut kept_atoms: Vec<&str> = Vec::new();
        for atom in attrs.split('+').map(str::trim).filter(|a| !a.is_empty()) {
            match atom {
                "sharesNameWith TargetedCard" | "sharesNameWith Targeted" | "sameName" => {
                    saw_same_name = true;
                }
                "NotDefinedTargeted" | "!IsTargeted" => {}
                "ControlledBy TargetedController" => saw_ctrl_tgt = true,
                "YouOwn" if is_card_zone && defined.as_deref() == Some("You") => {}
                other if !other.contains("Targeted") && !other.contains("Remembered") => {
                    kept_atoms.push(other);
                }
                _ => {
                    *p = saved_p;
                    return false;
                }
            }
        }
        if !saw_same_name {
            *p = saved_p;
            return false;
        }
        let normalized_base = if base == "Targeted" {
            if is_card_zone { "Card" } else { "Permanent" }
        } else {
            base
        };
        let mut clauses: Vec<String> = Vec::new();
        if !matches!(normalized_base, "Card" | "Permanent") || !kept_atoms.is_empty() {
            let valid_str = if kept_atoms.is_empty() {
                normalized_base.to_string()
            } else {
                format!("{normalized_base}.{}", kept_atoms.join("+"))
            };
            let Some(expr) = self.filter_expr_in_zone(&valid_str, is_card_zone) else {
                *p = saved_p;
                return false;
            };
            if expr != "Filter::Any" {
                clauses.push(expr);
            }
        }
        if saw_ctrl_tgt {
            clauses.push("Filter::ControlledBy(PlayerRel::ControllerOfTarget)".to_string());
        }
        clauses.push("Filter::SharesNameWithRemembered".to_string());
        let second_expr = if clauses.len() == 1 {
            clauses.pop().expect("len 1")
        } else {
            format!("Filter::And(&[{}])", clauses.join(", "))
        };
        let full_expr = format!("Filter::Or(&[Filter::IsRemembered, {second_expr}])");
        let effect = match (origin.as_str(), dest.as_str()) {
            ("Battlefield", "Exile")
                if defined.is_none() && !tapped && target.starts_with("TargetSpec::Object(") =>
            {
                let linked = if self.linked_exile_readers_only_return()
                    || self.only_linked_exile_all_returns()
                {
                    true
                } else if !self.has_linked_exile_reader() {
                    false
                } else {
                    *p = saved_p;
                    return false;
                };
                let name = self.body.filter_static("SAME_NAME", &full_expr);
                format!("Effect::ExileAll {{ filter: &{name}, linked: {linked} }}")
            }
            ("Battlefield", "Hand")
                if defined.is_none()
                    && !tapped
                    && !saw_ctrl_tgt
                    && target.starts_with("TargetSpec::Object(") =>
            {
                let name = self.body.filter_static("SAME_NAME", &full_expr);
                format!("Effect::ReturnAllToHand {{ filter: &{name}, opponents_only: false }}")
            }
            ("Graveyard", "Hand")
                if matches!(defined.as_deref(), Some("You"))
                    && !tapped
                    && !saw_ctrl_tgt
                    && target.starts_with("TargetSpec::CardInGraveyard(") =>
            {
                let name = self.body.filter_static("SAME_NAME", &full_expr);
                format!("Effect::GraveyardAllToHand {{ filter: &{name} }}")
            }
            ("Graveyard", "Battlefield")
                if matches!(defined.as_deref(), Some("You"))
                    && !saw_ctrl_tgt
                    && target.starts_with("TargetSpec::CardInGraveyard(") =>
            {
                let name = self.body.filter_static("SAME_NAME", &full_expr);
                format!(
                    "Effect::ChooseCardEx {{ chooser: PlayerRel::You,                      zone: ChooseZone::Graveyard(PlayerRel::You), filter: &{name}, min: 0,                      max: Amount::Fixed(0), reveal_chosen: false, movement: ChooseMove::None,                      not_chosen_movement: ChooseMove::Battlefield {{ tapped: {tapped} }},                      then: &[], for_unchosen: &[] }}"
                )
            }
            _ => {
                *p = saved_p;
                return false;
            }
        };
        *sub = next_sub;
        chain.effects.push(format!(
            "Effect::RememberTargetsThen {{ then: &[{effect}] }}"
        ));
        true
    }

    /// Lowers "Exile target creature. If that creature was a <Subtype>, its controller reveals
    /// their hand and exiles all cards from it with the same name as that creature"
    /// (*Hour of Glory*) via `Effect::RememberTargetsThen` + `Condition::CapturedMatches`.
    fn try_exile_and_purge_hand_same_name(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> bool {
        if chain.target_exact.is_some()
            || chain.target_range.is_some()
            || chain.target_is_x
            || chain.target_up_to_x
            || chain.has_times_kicked_target()
            || chain.target_constraint.is_some()
            || chain.target_up_to.is_some_and(|n| n > 1)
            || p.has("Optional")
            || p.has("RememberChanged")
        {
            return false;
        }
        let Some(target) = chain.target.as_deref() else {
            return false;
        };
        if !target.starts_with("TargetSpec::Object(") || self.has_linked_exile_reader() {
            return false;
        }
        let Some(sub_name) = sub.as_deref().map(str::trim) else {
            return false;
        };
        let Some(sub_body) = self.svars.get(sub_name).cloned() else {
            return false;
        };
        let Some((s_api, mut cp)) = Params::parse(&sub_body) else {
            return false;
        };
        cp.drop_prose();
        if s_api != "ChangeZoneAll"
            || cp.take("Origin").as_deref() != Some("Hand")
            || cp.take("Destination").as_deref() != Some("Exile")
            || cp.take("ConditionDefined").as_deref() != Some("Targeted")
            || cp.take("Defined").as_deref() != Some("TargetedController")
            || !matches!(
                cp.take("ChangeType").as_deref(),
                Some("TargetedCard.sameName" | "Targeted.sameName")
            )
            || cp.has("ConditionCheckSVar")
            || cp.has("UnlessCost")
            || cp.has("AtEOT")
        {
            return false;
        }
        let Some(present) = cp.take("ConditionPresent") else {
            return false;
        };
        let next_sub = cp.take("SubAbility");
        if !cp.exhausted() {
            return false;
        }
        let Some(cond_expr) = self.filter_expr(present.trim()) else {
            return false;
        };
        let mut p_clone = p.clone();
        let Some(first_effs) = self.effect_of_with_prior(
            "ChangeZone",
            &mut p_clone,
            Some(target),
            LineFlags {
                targets_here: true,
                targets_a_player: false,
                single_target: true,
                prior_target_used: false,
            },
        ) else {
            return false;
        };
        if !p_clone.exhausted() || first_effs.len() != 1 {
            return false;
        }
        let cond_filter = self.body.filter_static("COND", &cond_expr);
        *p = p_clone;
        *sub = next_sub;
        let purge = "Effect::RevealHand { who: PlayerRel::ControllerOfTarget }, ".to_string()
            + "Effect::ChooseCardEx { chooser: PlayerRel::You, "
            + "zone: ChooseZone::Hand(PlayerRel::ControllerOfTarget), "
            + "filter: &Filter::SharesNameWithRemembered, min: 0, max: Amount::Fixed(0), "
            + "reveal_chosen: false, movement: ChooseMove::None, "
            + "not_chosen_movement: ChooseMove::Exile, then: &[], for_unchosen: &[] }";
        chain.effects.push(format!(
            "Effect::RememberTargetsThen {{ then: &[Effect::IfTargetMatchesElse {{ filter: &{cond_filter}, then: &[{}, {purge}], otherwise: &[{}] }}] }}",
            first_effs[0], first_effs[0]
        ));
        true
    }

    /// Lowers `ChangeZoneAll | RememberChanged$ True` followed by either:
    /// - `DB$ Effect` (`MayPlay$ True`) granting cast/play permission on all exiled
    ///   cards (*Heartless Conscription*), or
    /// - `DB$ ChooseCard(ChoiceZone$ Exile) -> DB$ Effect` granting permission on one
    ///   chosen nonland card (*Author of Shadows*).
    fn try_change_zone_all_remembered_exile_play(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let mut probe = p.clone();
        if probe.take("RememberChanged").as_deref() != Some("True") {
            return None;
        }
        if let Some(forget) = probe.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        let origin = probe.peek("Origin").map(str::to_string);
        let sub_name = sub.as_deref()?.trim().to_string();
        let sub_body = self.svars.get(&sub_name)?.clone();
        let (s_api, mut sp) = Params::parse(&sub_body)?;
        sp.drop_prose();

        if s_api == "Effect" && sp.peek("Duration") == Some("Permanent") {
            let (perm_spec, trailing) =
                self.consume_remembered_exile_play_effect(&sub_name, false, "exile-all")?;
            let first = self.effect_of_with_prior(
                "ChangeZoneAll",
                &mut probe,
                None,
                LineFlags {
                    targets_here: false,
                    targets_a_player: false,
                    single_target: false,
                    prior_target_used: false,
                },
            )?;
            if !probe.exhausted() || first.len() != 1 || !first[0].starts_with("Effect::ExileAll") {
                return None;
            }
            let perm = perm_spec.to_expr();
            *p = probe;
            self.wave24a_take_optional_cleanup(trailing, sub)?;
            return Some(vec![format!(
                "Effect::CaptureAffected {{ first: &[{}], then: &[Effect::GrantRememberedExilePermission {{                  filter: &Filter::Any, permission: {perm} }}] }}",
                first[0]
            )]);
        }

        if s_api == "ChooseCard" && origin.as_deref() == Some("Graveyard") {
            return self.try_exile_gy_all_choose_one_exile_play(p, &mut probe, &mut sp, sub);
        }

        None
    }

    /// Lowers `ChangeZoneAll(Graveyard -> Exile | RememberChanged$ True)` ->
    /// `ChooseCard(ChoiceZone$ Exile, IsRemembered)` -> `DB$ Effect(MayPlay)`
    /// (*Author of Shadows*).
    fn try_exile_gy_all_choose_one_exile_play(
        &mut self,
        p: &mut Params,
        probe: &mut Params,
        sp: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        if sp.take("Defined").as_deref() != Some("You")
            || sp.take("ChoiceZone").as_deref() != Some("Exile")
            || sp.take("Mandatory").as_deref() != Some("True")
            || sp.has("Amount")
            || sp.has("RememberChosen")
        {
            return None;
        }
        sp.take("ChoiceTitle");
        let choices_raw = sp.take("Choices")?;
        let eff_name = sp.take("SubAbility")?;
        if !sp.exhausted() {
            return None;
        }
        let (perm_spec, trailing) = self.consume_chosen_card_exile_play_effect(&eff_name, false)?;
        let mut kept_atoms: Vec<&str> = Vec::new();
        let mut saw_rem = false;
        let (base, rest) = choices_raw.trim().split_once('.')?;
        if base.trim() != "Card" {
            kept_atoms.push(base.trim());
        }
        for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
            if atom == "IsRemembered" {
                saw_rem = true;
            } else {
                kept_atoms.push(atom);
            }
        }
        if !saw_rem {
            return None;
        }
        let filter_ref = if kept_atoms.is_empty() {
            "&Filter::Any".to_string()
        } else {
            let valid = if kept_atoms[0] == base.trim() {
                if kept_atoms.len() == 1 {
                    kept_atoms[0].to_string()
                } else {
                    format!("{}.{}", kept_atoms[0], kept_atoms[1..].join("+"))
                }
            } else {
                format!("Card.{}", kept_atoms.join("+"))
            };
            let expr = self.filter_expr_in_zone(&valid, true)?;
            format!("&{}", self.body.filter_static("CHOOSE_EXILED", &expr))
        };
        let first = self.effect_of_with_prior(
            "ChangeZoneAll",
            probe,
            None,
            LineFlags {
                targets_here: false,
                targets_a_player: false,
                single_target: false,
                prior_target_used: false,
            },
        )?;
        if !probe.exhausted()
            || first.len() != 1
            || !first[0].starts_with("Effect::ExileGraveyard")
            || self.has_linked_exile_reader()
        {
            return None;
        }
        let perm = perm_spec.to_expr();
        *p = probe.clone();
        self.wave24a_take_optional_cleanup(trailing, sub)?;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{}], then: &[Effect::ChooseCardEx {{              chooser: PlayerRel::You, zone: ChooseZone::Remembered, filter: {filter_ref},              min: 1, max: Amount::Fixed(1), reveal_chosen: false, movement: ChooseMove::None,              not_chosen_movement: ChooseMove::None, then: &[Effect::ExileWithPermission {{              target: TargetSpec::EventObject, until: None, permission: {perm} }}],              for_unchosen: &[] }}] }}",
            first[0]
        )])
    }

    /// Lowers `ChangeZone(Graveyard->Exile | RememberChanged$ True)` followed by
    /// `Token(ConditionDefined$ Remembered, ImprintTokens$ True)` and optional
    /// `PutCounter(Defined$ Imprinted, ConditionDefined$ Remembered)` (*Summoner's Sending*).
    fn try_exile_gy_token_counter_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let mut probe = p.clone();
        if probe.take("RememberChanged").as_deref() != Some("True") {
            return None;
        }
        if let Some(forget) = probe.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        let first = self.effect_of_with_prior(
            "ChangeZone",
            &mut probe,
            target,
            LineFlags {
                targets_here: true,
                targets_a_player: false,
                single_target: true,
                prior_target_used: false,
            },
        )?;
        if !probe.exhausted() || first.len() != 1 {
            return None;
        }
        let tok_name = sub.as_deref()?.trim().to_string();
        let tok_body = self.svars.get(&tok_name)?.clone();
        let (t_api, mut tp) = Params::parse(&tok_body)?;
        tp.drop_prose();
        if t_api != "Token"
            || tp.take("ConditionDefined").as_deref() != Some("Remembered")
            || tp.take("ImprintTokens").as_deref() != Some("True")
        {
            return None;
        }
        let tok_cond_raw = tp.take("ConditionPresent")?;
        let tok_cmp = tp.take("ConditionCompare");
        if !matches!(tok_cmp.as_deref(), None | Some("GE1" | "EQ1" | "GT0")) {
            return None;
        }
        let cnt_name = tp.take("SubAbility")?;
        let plain_tok_effs = self.token_effect(&mut tp, target, false)?;
        if !tp.exhausted() || plain_tok_effs.len() != 1 {
            return None;
        }

        let cnt_body = self.svars.get(cnt_name.trim())?.clone();
        let (c_api, mut cp) = Params::parse(&cnt_body)?;
        cp.drop_prose();
        if c_api != "PutCounter"
            || cp.take("Defined").as_deref() != Some("Imprinted")
            || cp.take("ConditionDefined").as_deref() != Some("Remembered")
            || !matches!(
                cp.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "EQ1" | "GT0")
            )
        {
            return None;
        }
        let cnt_cond_raw = cp.take("ConditionPresent")?;
        let code = cp.take("CounterType")?;
        let kind = super::counter_kind(&code)?;
        let cnt_amt = self.amount_or_count_ext(cp.take("CounterNum").as_deref().unwrap_or("1"))?;
        let trailing = cp.take("SubAbility");
        if !cp.exhausted() {
            return None;
        }
        let tok_cond_expr = self.filter_expr_in_zone(tok_cond_raw.trim(), true)?;
        let tok_cond_filter = self.body.filter_static("CAPTURED", &tok_cond_expr);
        let cnt_cond_expr = self.filter_expr_in_zone(cnt_cond_raw.trim(), true)?;
        let cnt_cond_filter = self.body.filter_static("CAPTURED", &cnt_cond_expr);

        let tok_expr = plain_tok_effs[0]
            .strip_prefix("Effect::CreateToken { token: ")
            .and_then(|s| s.strip_suffix(" }"))?;
        let with_counters_eff = format!(
            "Effect::CreateTokenThenCounters {{ token: {tok_expr}, kind: {kind}, amount: {cnt_amt} }}"
        );
        if let Some(ref cname) = trailing
            && let Some(cbody) = self.svars.get(cname.trim())
            && let Some((c_api, mut ccp)) = Params::parse(cbody)
            && c_api == "Cleanup"
            && ccp.take("ClearRemembered").as_deref() == Some("True")
        {
            ccp.drop_prose();
            if ccp.peek("ClearImprinted") == Some("True") {
                ccp.take("ClearImprinted");
            }
            let after = ccp.take("SubAbility");
            if !ccp.exhausted() {
                return None;
            }
            *sub = after;
        } else {
            self.wave24a_take_optional_cleanup(trailing, sub)?;
        }
        *p = probe;
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[{}], then: &[Effect::IfCondition {{              condition: Condition::CapturedMatches(&{tok_cond_filter}),              then: &[Effect::IfCondition {{              condition: Condition::CapturedMatches(&{cnt_cond_filter}),              then: &[{with_counters_eff}], otherwise: &[{}] }}],              otherwise: &[] }}] }}",
            first[0], plain_tok_effs[0]
        )])
    }

    /// Whether a shuffle asks for the search before it, in the words that go
    /// with what that search remembered: a card found, or its searcher.
    fn shuffles_if_you_searched(p: &mut Params, remembers: &str) -> bool {
        let shuffler = p.take("Defined");
        if remembers == "RememberSearcher" {
            return shuffler.as_deref() == Some("Player.IsRemembered");
        }
        shuffler.as_deref() == Some("You")
            && p.take("ConditionDefined").as_deref() == Some("Remembered")
            && p.take("ConditionPresent").as_deref() == Some("Card")
            && matches!(
                p.take("ConditionCompare").as_deref(),
                None | Some("GE1" | "GT0")
            )
    }

    /// Lowers "search your library ... don't shuffle, then if <cond>, you may repeat
    /// this process once; if you searched your library this way, shuffle" (*Claim Jumper*)
    /// using `Effect::SearchLibraryBeforeShuffle` + `Effect::ShuffleLibrary`.
    fn try_search_library_conditional_repeat_shuffle(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let mut p1 = p.clone();
        // What the shuffle asks about: a card found, or who searched at all.
        let remembers = if p1.has("RememberSearcher") {
            "RememberSearcher"
        } else {
            "RememberChanged"
        };
        if p1.take("NoShuffle").as_deref() != Some("True")
            || p1.take(remembers).as_deref() != Some("True")
        {
            return None;
        }
        if let Some(forget) = p1.take("ForgetOtherRemembered")
            && forget != "True"
        {
            return None;
        }
        let s2_name = sub.as_deref()?.trim().to_string();
        let s2_body = self.svars.get(&s2_name)?.clone();
        let (s2_api, mut p2) = Params::parse(&s2_body)?;
        p2.drop_prose();
        if s2_api != "ChangeZone"
            || p2.peek("Origin") != Some("Library")
            || p2.peek("Destination") != Some("Battlefield")
            || p2.take("NoShuffle").as_deref() != Some("True")
            || p2.take(remembers).as_deref() != Some("True")
            || p2.take("Optional").as_deref() != Some("True")
        {
            return None;
        }
        let cond_var = p2.take("ConditionCheckSVar")?;
        let cond_cmp = p2
            .take("ConditionSVarCompare")
            .unwrap_or_else(|| "GE1".to_string());
        let cond = self
            .svar_condition(&cond_var, &cond_cmp)
            .or_else(|| self.extra_svar_condition_clause(&cond_var, &cond_cmp))
            .or_else(|| self.wave7_svar_condition(&cond_var, &cond_cmp))?;
        let s3_name = p2.take("SubAbility")?;

        let s3_body = self.svars.get(s3_name.trim())?.clone();
        let (s3_api, mut p3) = Params::parse(&s3_body)?;
        p3.drop_prose();
        if s3_api != "Shuffle" || !Self::shuffles_if_you_searched(&mut p3, remembers) {
            return None;
        }
        let trailing = p3.take("SubAbility");
        if !p3.exhausted() {
            return None;
        }

        let p1_constrained = p1
            .peek("ChangeType")
            .is_some_and(|ct| !matches!(ct.trim(), "Card" | "Card.YouOwn"));
        if !p1.has("Optional") && !p1_constrained {
            return None;
        }
        p1.entries.push(("Shuffle".to_string(), "True".to_string()));
        if !p1.has("Optional") && p1_constrained {
            p1.entries
                .push(("Optional".to_string(), "True".to_string()));
        }
        let mut e1 = self.change_zone_with_prior(&mut p1, target, targets_here, false, false)?;
        if !p1.exhausted() || e1.len() != 1 || !e1[0].starts_with("Effect::SearchLibrary {") {
            return None;
        }
        e1[0] = e1[0].replacen(
            "Effect::SearchLibrary {",
            "Effect::SearchLibraryBeforeShuffle {",
            1,
        );

        p2.entries.push(("Shuffle".to_string(), "True".to_string()));
        p2.entries
            .push(("Optional".to_string(), "True".to_string()));
        let mut e2 = self.change_zone_with_prior(&mut p2, target, false, false, false)?;
        if !p2.exhausted() || e2.len() != 1 || !e2[0].starts_with("Effect::SearchLibrary {") {
            return None;
        }
        e2[0] = e2[0].replacen(
            "Effect::SearchLibrary {",
            "Effect::SearchLibraryBeforeShuffle {",
            1,
        );

        *p = p1;
        self.wave24a_take_optional_cleanup(trailing, sub)?;
        Some(vec![
            e1[0].clone(),
            format!(
                "Effect::IfCondition {{ condition: {cond}, then: &[Effect::MayDo {{ effects: &[{}] }}], otherwise: &[] }}",
                e2[0]
            ),
            "Effect::ShuffleLibrary { who: PlayerRel::You }".to_string(),
        ])
    }

    fn try_choose_number_repeat_chain(
        &mut self,
        p: &Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<()> {
        let mut cp = p.clone();
        cp.drop_prose();
        if cp.take("Defined").as_deref() != Some("Targeted")
            || !matches!(
                chain.target.as_deref(),
                Some("TargetSpec::Opponent" | "TargetSpec::AnyOpponent")
            )
        {
            return None;
        }
        cp.take("ListTitle");
        cp.take("AILogic");
        if !cp.exhausted() {
            return None;
        }
        let repeat_sub = sub.as_deref()?.trim().to_string();
        let repeat_body = self.svars.get(&repeat_sub)?.clone();
        let (r_api, mut rp) = Params::parse(&repeat_body)?;
        rp.drop_prose();
        if r_api != "Repeat" || rp.has("RepeatOptional") || rp.has("RepeatOptionalDecider") {
            return None;
        }
        let max_var = rp.take("MaxRepeat")?;
        if self.svars.get(max_var.trim()).map(String::as_str) != Some("Count$ChosenNumber") {
            return None;
        }
        let body_sub = rp.take("RepeatSubAbility")?;
        let trailing_sub = rp.take("SubAbility");
        if !rp.exhausted() {
            return None;
        }
        let mut body_chain = Chain {
            target: chain.target.clone(),
            target_up_to: chain.target_up_to,
            target_exact: chain.target_exact,
            target_range: chain.target_range,
            target_is_x: chain.target_is_x,
            target_up_to_x: chain.target_up_to_x,
            target_constraint: chain.target_constraint,
            second_target: chain.second_target.clone(),
            ..Chain::default()
        };
        let saved_player = self.current_single_player_rel;
        let saved_obj = self.current_object_target;
        let saved_opponent = self.current_opponent_target;
        self.chain_sub_ability(Some(body_sub), &mut body_chain)?;
        self.current_single_player_rel = saved_player;
        self.current_object_target = saved_obj;
        self.current_opponent_target = saved_opponent;
        let count = body_chain.effects.len();
        if count == 0 || !chain.effects.ends_with(&body_chain.effects) {
            return None;
        }
        chain.effects.truncate(chain.effects.len() - count);
        chain.effects.push(format!(
            "Effect::RepeatProcessFor {{ decider: PlayerRel::Chosen, effects: &[{}], \
             max_times: None, pre_condition: None, post_condition: None, \
             optional_before_first: false, per_pass_this_way: false }}",
            body_chain.effects.join(", ")
        ));
        *sub = trailing_sub;
        Some(())
    }

    fn try_search_library_each_chain(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let mut step_p = p.clone();
        step_p.drop_prose();
        let dest = step_p.take("Destination")?;
        let tapped = matches!(step_p.take("Tapped").as_deref(), Some("True"));
        let find_expr = match (dest.as_str(), tapped) {
            ("Battlefield", false) => "Find::BATTLEFIELD",
            ("Battlefield", true) => "Find::BATTLEFIELD_TAPPED",
            ("Hand", false) => "Find::HAND",
            ("Graveyard", false) => "Find::GRAVEYARD",
            ("Exile", false) => "Find::EXILE",
            _ => return None,
        };
        let first_ct = step_p.take("ChangeType")?;
        if step_p.take("Origin").as_deref() != Some("Library")
            || step_p.take("Shuffle").as_deref() != Some("False")
            || !matches!(step_p.take("ChangeNum").as_deref(), None | Some("1"))
            || !step_p.exhausted()
        {
            return None;
        }
        let mut filters = vec![format!("&{}", self.filter_expr(&first_ct)?)];
        let mut cursor = sub.clone()?;
        let trailing_sub = loop {
            let body = self.svars.get(cursor.trim())?.clone();
            let (api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if api == "Shuffle" {
                if !matches!(sp.take("Defined").as_deref(), None | Some("You")) {
                    return None;
                }
                let next = sp.take("SubAbility");
                if !sp.exhausted() {
                    return None;
                }
                break next;
            }
            if api != "ChangeZone"
                || sp.take("Origin").as_deref() != Some("Library")
                || sp.take("Destination").as_deref() != Some(dest.as_str())
                || matches!(sp.take("Tapped").as_deref(), Some("True")) != tapped
                || sp.take("Shuffle").as_deref() != Some("False")
                || !matches!(sp.take("ChangeNum").as_deref(), None | Some("1"))
                || filters.len() >= 10
            {
                return None;
            }
            let ct = sp.take("ChangeType")?;
            let next = sp.take("SubAbility")?;
            if !sp.exhausted() {
                return None;
            }
            filters.push(format!("&{}", self.filter_expr(&ct)?));
            cursor = next;
        };
        if filters.len() < 3 {
            return None;
        }
        p.entries.clear();
        *sub = trailing_sub;
        Some(vec![format!(
            "Effect::SearchLibraryEach {{ filters: &[{}], find: &{find_expr}, optional: false }}",
            filters.join(", ")
        )])
    }
}
