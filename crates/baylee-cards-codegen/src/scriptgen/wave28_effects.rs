//! Wave 28 Lane-1 scriptgen rules for `Phase.CheckSVar` amounts, independent
//! multi-target chains, and `Effect` API lowerings.
//!
//! Every rule here targets an existing, engine-verified `baylee-cards-dsl`
//! construct with strict refusal boundaries and zero silent parameter drops.

use super::effects::ExileAffectedMarker;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    // =========================================================================
    // 1. Active-player amount extensions (`Phase.CheckSVar` & general counts)
    // =========================================================================

    pub(super) fn wave28_effects_amount_ext(&mut self, resolved: &str) -> Option<String> {
        let s = resolved.trim();
        if s == "Count$DomainActivePlayer" {
            return Some("Amount::Domain(PlayerRel::ActivePlayer)".to_string());
        }
        if let Some(valid) = s.strip_prefix("Count$ValidHand ") {
            let valid = valid.trim();
            if matches!(valid, "Card.ActivePlayerCtrl" | "Card.ActivePlayerOwn")
                || (self.trigger_mode.as_deref() == Some("Phase")
                    && matches!(
                        valid,
                        "Card.OwnedBy TriggeredPlayer" | "Card.ControlledBy TriggeredPlayer"
                    ))
            {
                return Some("Amount::HandSize(PlayerRel::ActivePlayer)".to_string());
            }
            if !valid.contains(' ')
                && !valid.contains('$')
                && !valid.contains('/')
                && let Some(stripped) =
                    Self::strip_remembered_ctrl_or_own(valid, "ActivePlayerOwn", "ActivePlayerCtrl")
            {
                let expr = self.filter_expr_in_zone(&stripped, true)?;
                let name = self.body.filter_static("COUNT", &expr);
                return Some(format!(
                    "Amount::CountOf {{ filter: &{name}, zone: ZoneSel::HandActivePlayer }}"
                ));
            }
        }
        if let Some(valid) = s.strip_prefix("Count$ValidGraveyard ") {
            let valid = valid.trim();
            if valid == "Card.ActivePlayerOwn" {
                return Some(
                    "Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::GraveyardOf(PlayerRel::ActivePlayer) }"
                        .to_string(),
                );
            }
            if !valid.contains(' ')
                && !valid.contains('$')
                && !valid.contains('/')
                && let Some(stripped) =
                    Self::strip_remembered_ctrl_or_own(valid, "ActivePlayerOwn", "ActivePlayerCtrl")
            {
                let expr = self.filter_expr_in_zone(&stripped, true)?;
                let name = self.body.filter_static("COUNT", &expr);
                return Some(format!(
                    "Amount::CountOf {{ filter: &{name}, zone: ZoneSel::GraveyardOf(PlayerRel::ActivePlayer) }}"
                ));
            }
        }
        if let Some(rest) = s.strip_prefix("Count$ThisTurnCast_") {
            let rest = rest.trim();
            if rest == "Card.ActivePlayerCtrl" {
                return Some("Amount::SpellsCastThisTurn(PlayerRel::ActivePlayer)".to_string());
            }
            if !rest.contains(',')
                && !rest.contains('/')
                && !rest.contains('$')
                && !rest.contains(' ')
                && !rest.contains("CastSa")
                && !rest.contains("wasCastFrom")
                && let Some(stripped) =
                    Self::strip_remembered_ctrl_or_own(rest, "ActivePlayerOwn", "ActivePlayerCtrl")
            {
                let expr = self.filter_expr_in_zone(&stripped, true)?;
                let name = self.body.filter_static("CAST", &expr);
                return Some(format!(
                    "Amount::SpellsCastMatchingThisTurn {{ filter: &{name}, caster: PlayerRel::ActivePlayer }}"
                ));
            }
        }
        None
    }

    // =========================================================================
    // 2. Independent target chains & targeting-only placeholder normalization
    // =========================================================================

    /// True when a `Pump` line carries only targeting/chaining/remembering keys
    /// and no power/toughness/keyword/duration modifiers (upstream placeholder
    /// form of `TargetOnly`).
    pub(super) fn is_bare_target_only_pump(p: &Params) -> bool {
        if !p.has("ValidTgts") || !p.has("SubAbility") {
            return false;
        }
        p.entries.iter().all(|(k, _)| {
            matches!(
                k.as_str(),
                "ValidTgts"
                    | "ValidTgtsDesc"
                    | "TargetMin"
                    | "TargetMax"
                    | "TargetUnique"
                    | "TgtZone"
                    | "TargetType"
                    | "TargetsWithDefinedController"
                    | "TargetsWithSharedCardType"
                    | "TargetsWithSharedTypes"
                    | "TargetsWithoutSameController"
                    | "TargetsAtRandom"
                    | "TargetsForEachPlayer"
                    | "SubAbility"
                    | "IsCurse"
                    | "RememberObjects"
                    | "RememberTargets"
                    | "ImprintCards"
            )
        })
    }

    fn slot1_effects_preserve_battlefield_targets(chain: &Chain) -> bool {
        !chain.effects.is_empty()
            && chain.effects.iter().all(|e| {
                e == "Effect::TapTarget"
                    || e == "Effect::UntapTarget"
                    || e.starts_with("Effect::PumpTarget {")
                    || e.starts_with("Effect::AddCounter {")
                    || e.starts_with("Effect::ModifyTargets {")
            })
    }

    pub(super) fn resolves_to_card_power(&self, raw: &str) -> bool {
        let trimmed = raw.trim();
        trimmed == "Count$CardPower"
            || self
                .svars
                .get(trimmed)
                .is_some_and(|v| v.trim() == "Count$CardPower")
    }

    /// Additional Slot-2 admissions for `EachDamage` (after battlefield-preserving
    /// Slot-1 effects or with `DefinedDamagers$ Valid <F>` / `ValidCards$ <F>`)
    /// and paired Slot-1 creature + Slot-2 opponent `Effect` (`MustAttackPlayer`).
    pub(super) fn wave28_effects_second_target_allowed(
        &self,
        api: &str,
        p: &Params,
        chain: &Chain,
        second_spec: &str,
    ) -> bool {
        if api == "Effect"
            && second_spec == "TargetSpec::AnyOpponent"
            && chain.effects.is_empty()
            && chain
                .target
                .as_deref()
                .is_some_and(|t| t.starts_with("TargetSpec::Object("))
            && chain.target_up_to.is_none()
            && chain.target_exact.is_none()
            && chain.target_range.is_none()
            && !chain.target_is_x
            && !chain.target_up_to_x
            && p.peek("RememberObjects") == Some("ParentTarget & Targeted")
            && p.peek("StaticAbilities").is_some()
            && !self.later_line_targets(p.peek("SubAbility"))
            && ["UnlessCost", "ReplaceDyingDefined", "AtEOT"]
                .iter()
                .all(|k| p.peek(k).is_none())
        {
            return true;
        }
        if api != "EachDamage"
            || p.peek("Defined").is_some()
            || p.peek("NumDmg").is_none()
            || p.has("DividedAsYouChoose")
            || p.has("ExcessSVar")
            || self.later_line_targets(p.peek("SubAbility"))
            || ["UnlessCost", "ReplaceDyingDefined", "AtEOT"]
                .iter()
                .any(|k| p.peek(k).is_some())
        {
            return false;
        }
        if p.peek("DefinedDamagers") == Some("ParentTarget") {
            return chain
                .target
                .as_deref()
                .is_some_and(|t| t.starts_with("TargetSpec::Object("))
                && Self::slot1_effects_preserve_battlefield_targets(chain);
        }
        let has_matching_damagers = p
            .peek("DefinedDamagers")
            .and_then(|d| d.strip_prefix("Valid "))
            .is_some()
            || (p.peek("DefinedDamagers").is_none() && p.peek("ValidCards").is_some());
        has_matching_damagers
            && p.peek("NumDmg")
                .is_some_and(|n| self.resolves_to_card_power(n))
            && second_spec.starts_with("TargetSpec::Object(")
            && !p.has("TargetUnique")
    }

    /// Lower Slot-2 `EachDamage | (DefinedDamagers$ Valid <Filter> | ValidCards$ <Filter>) | NumDmg$ Count$CardPower`
    /// to `Effect::ForEachMatching` iterating each matching permanent onto Slot 2.
    pub(super) fn wave28_effects_each_damage_valid_effect(
        &mut self,
        p: &mut Params,
        second_target: Option<&str>,
    ) -> Option<Vec<String>> {
        if p.peek("Defined").is_some() {
            return None;
        }
        let (used_valid_cards, raw_damagers) = if let Some(raw) = p.peek("DefinedDamagers") {
            (false, raw.strip_prefix("Valid ")?.trim().to_string())
        } else {
            let raw = p.peek("ValidCards")?;
            (true, raw.trim().to_string())
        };
        if !p
            .peek("NumDmg")
            .is_some_and(|n| self.resolves_to_card_power(n))
        {
            return None;
        }
        let mut probe = p.clone();
        if used_valid_cards {
            probe.claim_label("ValidDescription", "ValidCards");
            probe.take("ValidCards");
        } else {
            probe.claim_label("ValidDescription", "DefinedDamagers");
            probe.take("DefinedDamagers");
        }
        probe.claim_label("DamageDesc", "NumDmg");
        probe.take("NumDmg");
        if probe.take("DamageMap").is_some_and(|v| v != "True") {
            return None;
        }
        let may = match probe.take("OptionalDecider").as_deref() {
            None => false,
            Some("You") => true,
            Some(_) => return None,
        };
        if !probe
            .entries
            .iter()
            .all(|(k, _)| k.starts_with("Condition"))
        {
            return None;
        }
        let filter_expr = self.filter_expr(&raw_damagers)?;
        let filter_name = self.body.filter_static("DAMAGERS", &filter_expr);
        let eff_tgt = Self::effect_target_of(second_target?);
        let wrapped = format!(
            "Effect::ForEachMatching {{ filter: &{filter_name}, effects: &[Effect::WithSecondTarget(&[Effect::EventObjectDealsDamageEqualToPower {{ target: {eff_tgt} }}])] }}"
        );
        *p = probe;
        Some(if may {
            vec![format!("Effect::MayDo {{ effects: &[{wrapped}] }}")]
        } else {
            vec![wrapped]
        })
    }

    // =========================================================================
    // 3. `Effect` API rules (`Blinding Beam`, `Silhouette`, `Reverberation`,
    //    `Shimian Night Stalker`, `Telekinesis`, `Teferi` emblem)
    // =========================================================================

    pub(super) fn wave28_effects_effect_api(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        for probe in [
            Self::wave28_effect_blinding_beam,
            Self::wave28_effect_silhouette,
            Self::wave28_effect_reverberation,
            Self::wave28_effect_shimian_redirect,
            Self::wave28_effect_suppress_two_untaps,
            Self::wave28_effect_phase_static_emblem,
            Self::wave28_effect_special_action,
            Self::wave28_effect_dealt_damage_this_turn,
            Self::wave28_effect_unblocked_this_turn,
            Self::wave28_effect_runesword,
            Self::wave28_effect_watched_combat_damage_trigger,
            Self::wave28_effect_sea_devils_combat_damage,
        ] {
            let snap = p.clone();
            let saved_unclaimed = self.unclaimed.borrow().clone();
            let saved_statics_len = self.body.statics.len();
            if let Some(effects) = probe(self, p, target) {
                return Some(effects);
            }
            *p = snap;
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
        }
        None
    }

    /// `Effect | ValidTgts$ Player | RememberObjects$ Targeted | Duration$ Permanent |
    /// ReplacementEffects$ <DontUntap Creature> | Triggers$ <Untap -> ExileSelf>`
    /// -> `Effect::TargetPlayersCreaturesDontUntapNextUntap`.
    fn wave28_effect_blinding_beam(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if !matches!(
            target,
            Some(
                "TargetSpec::AnyPlayer"
                    | "TargetSpec::AnyOpponent"
                    | "TargetSpec::Player(PlayerRel::Chosen)"
            )
        ) {
            return None;
        }
        if p.take("Duration").as_deref() != Some("Permanent")
            || p.take("RememberObjects").as_deref() != Some("Targeted")
        {
            return None;
        }
        p.take("IsCurse");
        let repl_name = p.take("ReplacementEffects")?;
        let trig_name = p.take("Triggers")?;
        if repl_name.contains(',') || trig_name.contains(',') || !p.exhausted() {
            return None;
        }
        let repl_body = self.svars.get(repl_name.trim())?.clone();
        let (r_ev, mut rp) = Params::parse(&repl_body)?;
        rp.drop_prose();
        if r_ev != "Untap"
            || rp.take("ValidCard").as_deref() != Some("Creature")
            || rp.take("ValidStepTurnToController").as_deref() != Some("Player.IsRemembered")
            || rp.take("Layer").as_deref() != Some("CantHappen")
            || !rp.exhausted()
        {
            return None;
        }
        let trig_body = self.svars.get(trig_name.trim())?.clone();
        let (t_mode, mut tp) = Params::parse(&trig_body)?;
        tp.drop_prose();
        if t_mode != "Phase"
            || tp.take("Phase").as_deref() != Some("Untap")
            || tp.take("ValidPlayer").as_deref() != Some("Player.IsRemembered")
            || !matches!(tp.take("TriggerZones").as_deref(), None | Some("Command"))
            || tp.take("Static").as_deref() != Some("True")
        {
            return None;
        }
        let exec_name = tp.take("Execute")?;
        if !tp.exhausted() || !self.wave28_is_exile_self_command(&exec_name) {
            return None;
        }
        Some(vec![
            "Effect::TargetPlayersCreaturesDontUntapNextUntap".to_string(),
        ])
    }

    /// `Effect | RememberObjects$ Targeted | ReplacementEffects$ <RPrevent>` where
    /// `<RPrevent>` prevents damage to `Card.IsRemembered` caused by
    /// `SpellAbility.IsTargeting Remembered` -> `Effect::PreventDamageFromTargetingCausesThisTurn`.
    fn wave28_effect_silhouette(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let tgt = target.filter(|t| t.starts_with("TargetSpec::Object("))?;
        if !matches!(p.take("Duration").as_deref(), None | Some("UntilEndOfTurn"))
            || p.take("RememberObjects").as_deref() != Some("Targeted")
        {
            return None;
        }
        if !matches!(
            p.take("ExileOnMoved")
                .or_else(|| p.take("ForgetOnMoved"))
                .as_deref(),
            None | Some("Battlefield")
        ) {
            return None;
        }
        let repl_name = p.take("ReplacementEffects")?;
        if repl_name.contains(',') || !p.exhausted() {
            return None;
        }
        let repl_body = self.svars.get(repl_name.trim())?.clone();
        let (ev, mut rp) = Params::parse(&repl_body)?;
        rp.drop_prose();
        if ev != "DamageDone"
            || rp.take("Prevent").as_deref() != Some("True")
            || !matches!(rp.take("ActiveZones").as_deref(), None | Some("Command"))
            || rp.take("ValidCause").as_deref() != Some("SpellAbility.IsTargeting Remembered")
            || !matches!(
                rp.take("ValidTarget").as_deref(),
                Some("Card.IsRemembered" | "Creature.IsRemembered")
            )
            || !rp.exhausted()
        {
            return None;
        }
        Some(vec![format!(
            "Effect::PreventDamageFromTargetingCausesThisTurn {{ target: {tgt} }}"
        )])
    }

    /// `Effect | TgtZone$ Stack | RememberObjects$ TargetedSource | ReplacementEffects$ <R>`
    /// redirecting all damage this turn from the targeted spell to that spell's controller
    /// -> `Effect::RedirectTargetSourceDamageThisTurn { source, only_to_you: false, to: DamagingSourceController }`.
    fn wave28_effect_reverberation(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let tgt = target.filter(|t| t.starts_with("TargetSpec::Spell("))?;
        if p.peek("TargetType") == Some("Spell") {
            p.take("TargetType");
        }
        if !matches!(p.take("Duration").as_deref(), None | Some("UntilEndOfTurn"))
            || p.take("RememberObjects").as_deref() != Some("TargetedSource")
            || !matches!(
                p.take("ExileOnMoved")
                    .or_else(|| p.take("ForgetOnMoved"))
                    .as_deref(),
                None | Some("Stack")
            )
        {
            return None;
        }
        let repl_name = p.take("ReplacementEffects")?;
        if repl_name.contains(',') || !p.exhausted() {
            return None;
        }
        let repl_body = self.svars.get(repl_name.trim())?.clone();
        let (ev, mut rp) = Params::parse(&repl_body)?;
        rp.drop_prose();
        if ev != "DamageDone"
            || !matches!(rp.take("ActiveZones").as_deref(), None | Some("Command"))
            || rp.take("ValidSource").as_deref() != Some("Card.IsRemembered")
            || rp.take("DamageTarget").as_deref() != Some("ReplacedSourceController")
        {
            return None;
        }
        let rw_name = rp.take("ReplaceWith")?;
        if !rp.exhausted() {
            return None;
        }
        let rw_body = self.svars.get(rw_name.trim())?.clone();
        let (rw_api, mut rwp) = Params::parse(&rw_body)?;
        rwp.drop_prose();
        if rw_api != "ReplaceEffect"
            || rwp.take("VarName").as_deref() != Some("Affected")
            || rwp.take("VarValue").as_deref() != Some("ReplacedSourceController")
            || rwp.take("VarType").as_deref() != Some("Player")
            || !rwp.exhausted()
        {
            return None;
        }
        Some(vec![format!(
            "Effect::RedirectTargetSourceDamageThisTurn {{ source: {tgt}, only_to_you: false, to: DamageRedirectTo::DamagingSourceController }}"
        )])
    }

    /// `Effect | ValidTgts$ <Object> | ImprintCards$/RememberObjects$ Targeted | ReplacementEffects$ <R>`
    /// redirecting all damage that would be dealt to you this turn by target creature to source
    /// -> `Effect::RedirectTargetSourceDamageThisTurn { source, only_to_you: true, to: ThisObject }`.
    fn wave28_effect_shimian_redirect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell {
            return None;
        }
        let tgt = target.filter(|t| t.starts_with("TargetSpec::Object("))?;
        if !matches!(p.take("Duration").as_deref(), None | Some("UntilEndOfTurn")) {
            return None;
        }
        if !matches!(
            p.take("ExileOnMoved")
                .or_else(|| p.take("ForgetOnMoved"))
                .as_deref(),
            None | Some("Battlefield")
        ) {
            return None;
        }
        let is_imprint = match (
            p.take("ImprintCards").as_deref(),
            p.take("RememberObjects").as_deref(),
        ) {
            (Some("Targeted"), None) => true,
            (None, Some("Targeted")) => false,
            _ => return None,
        };
        let repl_name = p.take("ReplacementEffects")?;
        if repl_name.contains(',') || !p.exhausted() {
            return None;
        }
        let repl_body = self.svars.get(repl_name.trim())?.clone();
        let (ev, mut rp) = Params::parse(&repl_body)?;
        rp.drop_prose();
        let valid_src = rp.take("ValidSource")?;
        let src_ok = if is_imprint {
            matches!(
                valid_src.as_str(),
                "Creature.IsImprinted" | "Card.IsImprinted"
            )
        } else {
            matches!(
                valid_src.as_str(),
                "Creature.IsRemembered" | "Card.IsRemembered"
            )
        };
        if ev != "DamageDone"
            || !src_ok
            || !matches!(rp.take("ActiveZones").as_deref(), None | Some("Command"))
            || rp.take("ValidTarget").as_deref() != Some("You")
            || rp.take("DamageTarget").as_deref() != Some("EffectSource")
        {
            return None;
        }
        let rw_name = rp.take("ReplaceWith")?;
        if !rp.exhausted() {
            return None;
        }
        let rw_body = self.svars.get(rw_name.trim())?.clone();
        let (rw_api, mut rwp) = Params::parse(&rw_body)?;
        rwp.drop_prose();
        if rw_api != "ReplaceEffect"
            || rwp.take("VarName").as_deref() != Some("Affected")
            || rwp.take("VarValue").as_deref() != Some("EffectSource")
            || rwp.take("VarType").as_deref() != Some("Card")
            || !rwp.exhausted()
        {
            return None;
        }
        Some(vec![format!(
            "Effect::RedirectTargetSourceDamageThisTurn {{ source: {tgt}, only_to_you: true, to: DamageRedirectTo::ThisObject }}"
        )])
    }

    /// `Effect | RememberObjects$ Targeted | Duration$ Permanent | ReplacementEffects$ <RUntap> |
    /// Triggers$ <ExileEff>` skipping the target's controller's next two untap steps
    /// -> `Effect::SuppressUntap { target, steps: 2 }`.
    fn wave28_effect_suppress_two_untaps(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let tgt = target.filter(|t| t.starts_with("TargetSpec::Object("))?;
        if p.take("Duration").as_deref() != Some("Permanent")
            || p.take("RememberObjects").as_deref() != Some("Targeted")
            || !matches!(
                p.take("ExileOnMoved")
                    .or_else(|| p.take("ForgetOnMoved"))
                    .as_deref(),
                None | Some("Battlefield")
            )
        {
            return None;
        }
        p.take("IsCurse");
        let repl_name = p.take("ReplacementEffects")?;
        let trig_name = p.take("Triggers")?;
        if repl_name.contains(',') || trig_name.contains(',') || !p.exhausted() {
            return None;
        }
        let repl_body = self.svars.get(repl_name.trim())?.clone();
        let (r_ev, mut rp) = Params::parse(&repl_body)?;
        rp.drop_prose();
        if r_ev != "Untap"
            || !matches!(
                rp.take("ValidCard").as_deref(),
                Some("Creature.IsRemembered" | "Card.IsRemembered")
            )
            || rp.take("ValidStepTurnToController").as_deref() != Some("You")
            || rp.take("Layer").as_deref() != Some("CantHappen")
            || !rp.exhausted()
        {
            return None;
        }
        let trig_body = self.svars.get(trig_name.trim())?.clone();
        let (t_mode, mut tp) = Params::parse(&trig_body)?;
        tp.drop_prose();
        if t_mode != "Phase"
            || tp.take("Phase").as_deref() != Some("Untap")
            || tp.take("ValidPlayer").as_deref() != Some("Player.controlsCard.IsRemembered")
            || tp.take("Static").as_deref() != Some("True")
            || !matches!(tp.take("TriggerZones").as_deref(), None | Some("Command"))
        {
            return None;
        }
        let exec_name = tp.take("Execute")?;
        if !tp.exhausted() {
            return None;
        }
        let exec_body = self.svars.get(exec_name.trim())?.clone();
        let (e_api, mut ep) = Params::parse(&exec_body)?;
        ep.drop_prose();
        if e_api != "ChangeZone"
            || ep.take("Defined").as_deref() != Some("Self")
            || ep.take("Origin").as_deref() != Some("Command")
            || ep.take("Destination").as_deref() != Some("Exile")
            || ep.take("ConditionCheckSVar").as_deref() != Some("Count$ActivatedThisGame")
            || !matches!(
                ep.take("ConditionSVarCompare").as_deref(),
                None | Some("GE1" | "EQ1")
            )
            || !ep.exhausted()
        {
            return None;
        }
        Some(vec![format!(
            "Effect::SuppressUntap {{ target: {tgt}, steps: 2 }}"
        )])
    }

    fn wave28_is_exile_self_command(&self, svar_name: &str) -> bool {
        let Some(body) = self.svars.get(svar_name.trim()) else {
            return false;
        };
        let Some((api, mut p)) = Params::parse(body) else {
            return false;
        };
        p.drop_prose();
        api == "ChangeZone"
            && p.take("Defined").as_deref() == Some("Self")
            && p.take("Origin").as_deref() == Some("Command")
            && p.take("Destination").as_deref() == Some("Exile")
            && p.exhausted()
    }

    /// Permanent emblems carrying a `Mode$ Phase` trigger annotated with `Static$ True`
    /// (which Forge uses for display-only trigger metadata, e.g. Teferi's emblem draw trigger).
    #[allow(clippy::too_many_lines)]
    fn wave28_effect_phase_static_emblem(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if target.is_some()
            || p.has("RememberObjects")
            || p.has("ReplacementEffects")
            || p.has("Planeswalker")
            || p.has("Boon")
            || p.has("EffectOwner")
            || p.has("Abilities")
            || p.take("Duration").as_deref() != Some("Permanent")
        {
            return None;
        }
        let name = p.take("Name")?;
        if !name.trim_start().starts_with("Emblem") {
            return None;
        }
        p.take("Image");
        p.take("Ultimate");
        if let Some(s) = p.take("Stackable")
            && !matches!(s.as_str(), "True" | "False")
        {
            return None;
        }
        if let Some(ns) = p.take("NonStackingEffect")
            && ns != "True"
        {
            return None;
        }
        let statics = p.take("StaticAbilities");
        let triggers = p.take("Triggers")?;
        if !p.exhausted() {
            return None;
        }
        // Only activate when at least one trigger is a `Mode$ Phase` carrying `Static$ True`.
        let trig_names: Vec<&str> = triggers
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        let has_phase_static = trig_names.iter().any(|tn| {
            self.svars
                .get(*tn)
                .is_some_and(|b| b.contains("Mode$ Phase") && b.contains("Static$ True"))
        });
        if !has_phase_static {
            return None;
        }
        let mut emblem_abilities = Vec::new();
        let saved_enter_len = self.body.enter_modifiers.len();
        if let Some(statics) = statics {
            for sname in statics.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let body = self.svars.get(sname)?.clone();
                if body.contains("Card.Self")
                    || body.contains("EffectSource")
                    || body.contains("IsRemembered")
                    || body.contains("Enchanted")
                    || body.contains("Equipped")
                {
                    return None;
                }
                let prev_len = self.body.abilities.len();
                let saved_on_spell = std::mem::replace(&mut self.on_a_spell, false);
                let ok = self.static_ability(&body);
                self.on_a_spell = saved_on_spell;
                ok?;
                if self.body.enter_modifiers.len() != saved_enter_len
                    || self.body.abilities.len() <= prev_len
                {
                    self.body.abilities.truncate(prev_len);
                    self.body.enter_modifiers.truncate(saved_enter_len);
                    return None;
                }
                let emitted: Vec<String> = self.body.abilities.drain(prev_len..).collect();
                if emitted
                    .iter()
                    .any(|a| a.contains("Filter::This") || a.contains("ThisObject"))
                {
                    return None;
                }
                emblem_abilities.extend(emitted);
            }
        }
        for tname in trig_names {
            let body = self.svars.get(tname)?.clone();
            if body.contains("Card.Self")
                || body.contains("EffectSource")
                || body.contains("IsRemembered")
                || body.contains("Enchanted")
                || body.contains("Equipped")
            {
                return None;
            }
            let parts: Vec<&str> = body
                .split('|')
                .map(str::trim)
                .filter(|part| !(body.contains("Mode$ Phase") && *part == "Static$ True"))
                .map(|part| {
                    if part == "TriggerZones$ Battlefield" {
                        "TriggerZones$ Command"
                    } else {
                        part
                    }
                })
                .collect();
            let mut normalized = parts.join(" | ");
            if !normalized.contains("TriggerZones$") {
                normalized.push_str(" | TriggerZones$ Command");
            }
            let prev_len = self.body.abilities.len();
            let saved_on_spell = std::mem::replace(&mut self.on_a_spell, false);
            let saved_mode = self.trigger_mode.take();
            let ok = self.triggered(&normalized);
            self.on_a_spell = saved_on_spell;
            self.trigger_mode = saved_mode;
            ok?;
            if self.body.enter_modifiers.len() != saved_enter_len
                || self.body.abilities.len() <= prev_len
            {
                self.body.abilities.truncate(prev_len);
                self.body.enter_modifiers.truncate(saved_enter_len);
                return None;
            }
            let emitted: Vec<String> = self.body.abilities.drain(prev_len..).collect();
            if emitted
                .iter()
                .any(|a| a.contains("Filter::This") || a.contains("ThisObject"))
            {
                return None;
            }
            emblem_abilities.extend(emitted);
        }
        if emblem_abilities.is_empty() {
            return None;
        }
        Some(vec![format!(
            "Effect::CreateEmblem {{ abilities: &[{}] }}",
            emblem_abilities.join(", ")
        )])
    }

    // =========================================================================
    // 4. `Counter -> Exile + DB$ Effect (MayPlay)` & `ChangeZone -> Exile + DB$ Effect`
    // =========================================================================

    /// `Counter | Destination$ Exile | RememberCountered$ True | SubAbility$ DBEffect`
    /// where `DBEffect` grants a remembered exile play/cast permission
    /// (`Spelljack`, `Kheru Spellsnatcher`).
    pub(super) fn wave28_effects_counter_exile_play(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if p.peek("Destination") != Some("Exile")
            || p.peek("RememberCountered") != Some("True")
            || !target.is_some_and(|t| t.starts_with("TargetSpec::Spell("))
        {
            return None;
        }
        let sub_name = sub.as_deref()?.trim().to_string();
        if !self.sub_is_api(Some(&sub_name), "Effect") {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Destination");
        probe.take("RememberCountered");
        probe.take("TargetType");
        if !probe.exhausted() {
            return None;
        }
        let saved_unclaimed = self.unclaimed.borrow().clone();
        let saved_statics_len = self.body.statics.len();
        let Some((spec, next_sub)) = self.consume_remembered_exile_play_effect(
            &sub_name,
            false,
            "counter-to-exile play permission",
        ) else {
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            return None;
        };
        let mut trailing = None;
        if let Some(cname) = next_sub
            && self
                .consume_optional_remember_cleanup(cname, &mut trailing)
                .is_none()
        {
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            return None;
        }
        *p = probe;
        *sub = trailing;
        let permission = spec.to_expr();
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::CounterTargetSpellToExile],              then: &[Effect::GrantRememberedExilePermission {{ filter: &Filter::Any,              permission: {permission} }}] }}"
        )])
    }

    /// `ChangeZone | Origin$ Battlefield/Graveyard | Destination$ Exile` (without
    /// `RememberChanged$ True`) followed by `DB$ Effect | RememberObjects$ Targeted/Self`
    /// granting exile play/cast permission (`Extraordinary Journey`, `Retrieve Prey`,
    /// `Heaven Sent`).
    #[allow(clippy::too_many_lines)]
    pub(super) fn wave28_effects_change_zone_exile_play(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let origin = p.peek("Origin")?.to_string();
        if !matches!(origin.as_str(), "Battlefield" | "Graveyard")
            || p.peek("Destination") != Some("Exile")
            || p.has("RememberChanged")
            || p.has("Imprint")
        {
            return None;
        }
        let eff_name = sub.as_deref()?.trim().to_string();
        let eff_body = self.svars.get(&eff_name)?.clone();
        let (eff_api, mut ep) = Params::parse(&eff_body)?;
        ep.drop_prose();
        if eff_api != "Effect" {
            return None;
        }
        let rem = ep.take("RememberObjects")?;
        if !matches!(ep.take("EffectOwner").as_deref(), None | Some("You"))
            || !matches!(
                ep.take("ExileOnMoved")
                    .or_else(|| ep.take("ForgetOnMoved"))
                    .as_deref(),
                None | Some("Exile")
            )
        {
            return None;
        }
        let raw_duration = ep.take("Duration");
        let static_name = ep.take("StaticAbilities")?;
        if static_name.contains(',') {
            return None;
        }
        ep.take("Name");
        if let Some(ns) = ep.take("NonStackingEffect")
            && ns != "True"
        {
            return None;
        }
        if let Some(st) = ep.take("Stackable")
            && st != "False"
        {
            return None;
        }
        let next_sub = ep.take("SubAbility");
        if !ep.exhausted() {
            return None;
        }

        let mut probe = p.clone();
        probe.take("Origin");
        probe.take("Destination");
        probe.take("IsCurse");
        let until = match probe.take("Duration").as_deref() {
            None => "None",
            Some("UntilHostLeavesPlay") if origin == "Battlefield" && !self.on_a_spell => {
                "Some(ExileUntil::SourceLeavesBattlefield)"
            }
            Some(_) => return None,
        };
        let defined = probe.take("Defined");
        let target_spec = match (origin.as_str(), defined.as_deref(), rem.as_str()) {
            ("Battlefield", None, "Targeted" | "ParentTarget") if targets_here => target
                .filter(|t| {
                    t.starts_with("TargetSpec::Object(")
                        || t.starts_with("TargetSpec::ObjectOfEventPlayer(")
                })?
                .to_string(),
            ("Battlefield", Some("Self"), "Self")
                if !targets_here && !self.on_a_spell && target.is_none() =>
            {
                "TargetSpec::ThisObject".to_string()
            }
            ("Graveyard", None, "Targeted" | "ParentTarget") if targets_here => target
                .filter(|t| t.starts_with("TargetSpec::CardInGraveyard("))?
                .to_string(),
            _ => return None,
        };
        if !probe.exhausted() {
            return None;
        }

        let saved_unclaimed = self.unclaimed.borrow().clone();
        let saved_statics_len = self.body.statics.len();
        let Some(spec) = self.parse_exile_play_static(
            &static_name,
            ExileAffectedMarker::Remembered,
            false,
            raw_duration.as_deref(),
        ) else {
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            return None;
        };
        if spec.has_extra_filter() {
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            return None;
        }
        let mut trailing = None;
        if let Some(cname) = next_sub
            && self
                .consume_optional_remember_cleanup(cname, &mut trailing)
                .is_none()
        {
            *self.unclaimed.borrow_mut() = saved_unclaimed;
            self.body.statics.truncate(saved_statics_len);
            return None;
        }
        *p = probe;
        *sub = trailing;
        let permission = spec.to_expr();
        Some(vec![format!(
            "Effect::ExileWithPermission {{ target: {target_spec}, until: {until},              permission: {permission} }}"
        )])
    }

    // =========================================================================
    // 4. Step 4b: Special actions, combat/damage delayed watches, countered
    //    source ability loss, paired MustAttackPlayer, and 3-slot TargetOnly
    // =========================================================================

    /// `Effect | Abilities$ <AB>` granting a turn-long reusable special action
    /// (`Effect::GrantSpecialActionUntilEndOfTurn`):
    /// - Life-to-mana (`AB$ Mana | Cost$ PayLife<N> | ActivationZone$ Command`)
    /// - Mana-to-prevent-1-damage (`RememberObjects$ Targeted` +
    ///   `AB$ PreventDamage | ActivationZone$ Command | InstantSpeed$ True`).
    fn wave28_effect_special_action(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if !matches!(
            p.peek("Duration"),
            None | Some("UntilEndOfTurn" | "EndOfTurn" | "End of Turn")
        ) || p.has("StaticAbilities")
            || p.has("Triggers")
            || p.has("ReplacementEffects")
            || p.has("Planeswalker")
            || p.has("EffectOwner")
        {
            return None;
        }
        let ab_name = p.take("Abilities")?;
        if ab_name.contains(',') {
            return None;
        }
        p.take("Duration");
        let rem = p.take("RememberObjects");
        p.take("ForgetOnMoved");
        p.take("ExileOnMoved");
        if !p.exhausted() {
            return None;
        }
        let ab_body = self.svars.get(ab_name.trim())?.clone();
        let (ab_api, mut ap) = Params::parse(&ab_body)?;
        ap.drop_prose();
        if ap.take("ActivationZone").as_deref() != Some("Command") {
            return None;
        }
        match ab_api.as_str() {
            "Mana" if rem.is_none() && target.is_none() => {
                ap.take("AILifeThreshold");
                let cost_raw = ap.take("Cost")?;
                let life_n: u32 = cost_raw
                    .trim()
                    .strip_prefix("PayLife<")
                    .and_then(|s| s.strip_suffix('>'))?
                    .trim()
                    .parse()
                    .ok()
                    .filter(|&n| n > 0)?;
                let color = match ap.take("Produced")?.trim() {
                    "W" => "ManaColor::White",
                    "U" => "ManaColor::Blue",
                    "B" => "ManaColor::Black",
                    "R" => "ManaColor::Red",
                    "G" => "ManaColor::Green",
                    "C" => "ManaColor::Colorless",
                    _ => return None,
                };
                let amount: u16 = match ap.take("Amount").as_deref() {
                    None => 1,
                    Some(s) => s.trim().parse().ok().filter(|&n| n > 0)?,
                };
                if !ap.exhausted() {
                    return None;
                }
                Some(vec![format!(
                    "Effect::GrantSpecialActionUntilEndOfTurn {{ \
                     timing: SpecialActionTiming::ManaAbility, \
                     cost: SpecialActionCost::Life({life_n}), \
                     effect: SpecialActionEffect::AddMana {{ color: {color}, amount: {amount} }} }}"
                )])
            }
            "PreventDamage"
                if rem.as_deref() == Some("Targeted")
                    && target.is_some()
                    && ap.take("InstantSpeed").as_deref() == Some("True")
                    && ap.take("Defined").as_deref() == Some("Remembered") =>
            {
                let cost_raw = ap.take("Cost")?;
                let mana_braced = Self::format_mana_cost_braced(cost_raw.trim())?;
                let amt: u32 = ap.take("Amount")?.trim().parse().ok().filter(|&n| n > 0)?;
                if !ap.exhausted() {
                    return None;
                }
                let tgt = target?;
                Some(vec![format!(
                    "Effect::GrantSpecialActionUntilEndOfTurn {{ \
                     timing: SpecialActionTiming::Priority, \
                     cost: SpecialActionCost::Mana(mana!(\"{mana_braced}\")), \
                     effect: SpecialActionEffect::PreventNextDamage {{ \
                     target: {tgt}, amount: Amount::Fixed({amt}) }} }}"
                )])
            }
            _ => None,
        }
    }

    /// `Effect | RememberObjects$ Targeted | Triggers$ <DamageDone to target>`
    /// -> `Effect::WheneverTargetDealtDamageThisTurn`.
    fn wave28_effect_dealt_damage_this_turn(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || !matches!(
                p.peek("Duration"),
                None | Some("UntilEndOfTurn" | "EndOfTurn" | "End of Turn")
            )
            || p.has("StaticAbilities")
            || p.has("ReplacementEffects")
            || p.has("Abilities")
            || p.has("Planeswalker")
            || p.has("EffectOwner")
        {
            return None;
        }
        if !matches!(
            p.take("RememberObjects").as_deref(),
            Some("Targeted" | "ParentTarget")
        ) {
            return None;
        }
        p.take("Duration");
        if let Some(m) = p.take("ExileOnMoved")
            && m != "Battlefield"
        {
            return None;
        }
        if let Some(m) = p.take("ForgetOnMoved")
            && m != "Battlefield"
        {
            return None;
        }
        let trig_name = p.take("Triggers")?;
        if trig_name.contains(',') || !p.exhausted() {
            return None;
        }
        let trig_body = self.svars.get(trig_name.trim())?.clone();
        let (mode, mut tp) = Params::parse(&trig_body)?;
        tp.drop_prose();
        if mode != "DamageDone"
            || !matches!(
                tp.take("ValidTarget").as_deref(),
                Some("Creature.IsRemembered" | "Card.IsRemembered")
            )
            || tp.has("CombatDamage")
            || tp.has("OptionalDecider")
        {
            return None;
        }
        if let Some(z) = tp.take("TriggerZones")
            && !matches!(z.as_str(), "Command" | "Battlefield")
        {
            return None;
        }
        let raw_src = tp.take("ValidSource")?;
        if raw_src.contains("Remembered") || raw_src.contains("EffectSource") {
            return None;
        }
        let exec = tp.take("Execute")?;
        if !tp.exhausted() {
            return None;
        }
        let exec_body = self.svars.get(exec.trim())?.clone();
        let (eapi, mut ep) = Params::parse(&exec_body)?;
        ep.drop_prose();
        if eapi != "GainLife" || !matches!(ep.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let amt_var = ep.take("LifeAmount")?;
        if !ep.exhausted() {
            return None;
        }
        let resolved_amt = self
            .svars
            .get(amt_var.trim())
            .map_or(amt_var.trim(), String::as_str);
        if resolved_amt != "TriggerCount$DamageAmount" {
            return None;
        }
        let by_expr = self.filter_expr(&raw_src)?;
        let by_static = self.body.filter_static("DAMAGE_BY", &by_expr);
        Some(vec![format!(
            "Effect::WheneverTargetDealtDamageThisTurn {{ \
             by: &{by_static}, effects: &[Effect::GainLife {{ amount: Amount::EventAmount }}] }}"
        )])
    }

    /// `Effect | RememberObjects$ Targeted | Triggers$ <AttackerUnblocked>`
    /// -> `Effect::WhenTargetAttacksAndIsntBlockedThisTurn`.
    #[allow(clippy::too_many_lines)]
    fn wave28_effect_unblocked_this_turn(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || !matches!(
                p.peek("Duration"),
                None | Some("UntilEndOfTurn" | "EndOfTurn" | "End of Turn")
            )
            || p.has("StaticAbilities")
            || p.has("ReplacementEffects")
            || p.has("Abilities")
            || p.has("Planeswalker")
            || p.has("EffectOwner")
        {
            return None;
        }
        if !matches!(
            p.take("RememberObjects").as_deref(),
            Some("Targeted" | "ParentTarget")
        ) {
            return None;
        }
        p.take("Duration");
        if let Some(m) = p.take("ExileOnMoved")
            && m != "Battlefield"
        {
            return None;
        }
        if let Some(m) = p.take("ForgetOnMoved")
            && m != "Battlefield"
        {
            return None;
        }
        let trig_name = p.take("Triggers")?;
        if trig_name.contains(',') || !p.exhausted() {
            return None;
        }
        let trig_body = self.svars.get(trig_name.trim())?.clone();
        let (mode, mut tp) = Params::parse(&trig_body)?;
        tp.drop_prose();
        if mode != "AttackerUnblocked"
            || !matches!(
                tp.take("ValidCard").as_deref(),
                Some("Card.IsRemembered" | "Creature.IsRemembered")
            )
        {
            return None;
        }
        if let Some(z) = tp.take("TriggerZones")
            && !matches!(z.as_str(), "Command" | "Battlefield")
        {
            return None;
        }
        let may = match tp.take("OptionalDecider").as_deref() {
            None => false,
            Some("You") => true,
            Some(_) => return None,
        };
        let exec = tp.take("Execute")?;
        if !tp.exhausted() {
            return None;
        }

        // Walk the short subability chain executed on unblocked attack.
        let mut inner_effects = Vec::new();
        let mut cursor = Some(exec.trim().to_string());
        let mut hops = 0usize;
        while let Some(name) = cursor.take() {
            hops += 1;
            if hops > 4 {
                return None;
            }
            let body = self.svars.get(&name)?.clone();
            let (eapi, mut ep) = Params::parse(&body)?;
            ep.drop_prose();
            let next = ep.take("SubAbility").map(|s| s.trim().to_string());
            match eapi.as_str() {
                "GainLife" => {
                    if !matches!(ep.take("Defined").as_deref(), None | Some("You")) {
                        return None;
                    }
                    let raw_amt = ep.take("LifeAmount")?;
                    if !ep.exhausted() {
                        return None;
                    }
                    let resolved = self
                        .svars
                        .get(raw_amt.trim())
                        .map_or(raw_amt.trim(), String::as_str);
                    if resolved != "Remembered$CardPower" {
                        return None;
                    }
                    inner_effects
                        .push("Effect::GainLife { amount: Amount::EventPower }".to_string());
                }
                "Effect" => {
                    if ep.take("RememberObjects").as_deref() != Some("Remembered") {
                        return None;
                    }
                    if let Some(f) = ep.take("ForgetOnMoved")
                        && f != "Battlefield"
                    {
                        return None;
                    }
                    if !matches!(
                        ep.take("Duration").as_deref(),
                        None | Some("UntilEndOfTurn" | "EndOfTurn" | "End of Turn")
                    ) {
                        return None;
                    }
                    let st_name = ep.take("StaticAbilities")?;
                    if st_name.contains(',') || !ep.exhausted() {
                        return None;
                    }
                    let st_body = self.svars.get(st_name.trim())?.clone();
                    let (smode, mut sp) = Params::parse(&st_body)?;
                    sp.drop_prose();
                    if smode != "AssignNoCombatDamage"
                        || !matches!(
                            sp.take("ValidCard").as_deref(),
                            Some("Card.IsRemembered" | "Creature.IsRemembered")
                        )
                        || !sp.exhausted()
                    {
                        return None;
                    }
                    inner_effects.push(
                        "Effect::ModifyEvent { modifier: Modifier::AssignsNoCombatDamage, \
                         duration: Duration::UntilEndOfTurn }"
                            .to_string(),
                    );
                }
                "PutCounter" => {
                    if self.on_a_spell || ep.take("Defined").as_deref() != Some("EffectSource") {
                        return None;
                    }
                    let kind = super::counter_kind(&ep.take("CounterType")?)?;
                    let num: u32 = match ep.take("CounterNum").as_deref() {
                        None => 1,
                        Some(s) => s.trim().parse().ok().filter(|&n| n > 0)?,
                    };
                    if !ep.exhausted() {
                        return None;
                    }
                    inner_effects.push(format!(
                        "Effect::AddCounterSource {{ kind: {kind}, amount: Amount::Fixed({num}) }}"
                    ));
                }
                _ => return None,
            }
            cursor = next;
        }
        if inner_effects.is_empty() {
            return None;
        }
        let body = if may {
            format!(
                "Effect::MayDo {{ effects: &[{}] }}",
                inner_effects.join(", ")
            )
        } else {
            inner_effects.join(", ")
        };
        Some(vec![format!(
            "Effect::WhenTargetAttacksAndIsntBlockedThisTurn {{ effects: &[{body}] }}"
        )])
    }

    /// `Effect | RememberObjects$ Targeted` with `CantRegenerate` and/or
    /// `Moved -> Exile` replacement on `Creature.DamagedBy Remembered`
    /// -> `Effect::TargetDamagedCreaturesCantRegenerateThisTurn` and/or
    /// `Effect::ExileCreaturesDamagedByTargetIfTheyDieThisTurn`.
    fn wave28_effect_runesword(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if !target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
            || !matches!(
                p.peek("Duration"),
                None | Some("UntilEndOfTurn" | "EndOfTurn" | "End of Turn")
            )
            || p.has("Triggers")
            || p.has("Abilities")
            || p.has("Planeswalker")
            || p.has("EffectOwner")
        {
            return None;
        }
        if !matches!(
            p.take("RememberObjects").as_deref(),
            Some("Targeted" | "ParentTarget")
        ) {
            return None;
        }
        p.take("Duration");
        let st_name = p.take("StaticAbilities");
        let rep_name = p.take("ReplacementEffects");
        if (st_name.is_none() && rep_name.is_none()) || !p.exhausted() {
            return None;
        }
        let mut out = Vec::new();
        if let Some(st_name) = st_name {
            if st_name.contains(',') {
                return None;
            }
            let st_body = self.svars.get(st_name.trim())?.clone();
            let (smode, mut sp) = Params::parse(&st_body)?;
            sp.drop_prose();
            if smode != "CantRegenerate"
                || !matches!(
                    sp.take("ValidCard").as_deref(),
                    Some("Creature.DamagedBy Remembered" | "Creature.DamagedBy RememberedLKI")
                )
                || !sp.exhausted()
            {
                return None;
            }
            out.push("Effect::TargetDamagedCreaturesCantRegenerateThisTurn".to_string());
        }
        if let Some(rep_name) = rep_name {
            if rep_name.contains(',') {
                return None;
            }
            let rep_body = self.svars.get(rep_name.trim())?.clone();
            let (rev, mut rp) = Params::parse(&rep_body)?;
            rp.drop_prose();
            if rev != "Moved" || rp.take("Destination").as_deref() != Some("Graveyard") {
                return None;
            }
            if let Some(orig) = rp.take("Origin")
                && orig != "Battlefield"
            {
                return None;
            }
            let valid_dmg = rp.take("ValidLKI").or_else(|| rp.take("ValidCard"))?;
            if !matches!(
                valid_dmg.as_str(),
                "Creature.DamagedBy Remembered" | "Creature.DamagedBy RememberedLKI"
            ) {
                return None;
            }
            let rw_name = rp.take("ReplaceWith")?;
            if !rp.exhausted() {
                return None;
            }
            let rw_body = self.svars.get(rw_name.trim())?.clone();
            let (rw_api, mut rwp) = Params::parse(&rw_body)?;
            rwp.drop_prose();
            if rw_api != "ChangeZone"
                || rwp.take("Defined").as_deref() != Some("ReplacedCard")
                || !matches!(rwp.take("Origin").as_deref(), None | Some("Battlefield"))
                || rwp.take("Destination").as_deref() != Some("Exile")
                || !rwp.exhausted()
            {
                return None;
            }
            out.push("Effect::ExileCreaturesDamagedByTargetIfTheyDieThisTurn".to_string());
        }
        if out.is_empty() {
            return None;
        }
        Some(out)
    }

    /// `Effect | Triggers$ <CombatDamageToPlayer on Card.IsRemembered> | RememberObjects$ Targeted`
    /// -> `Effect::RegisterDelayedTrigger` watching `TriggerRemember::EachTarget`.
    #[allow(clippy::too_many_lines)]
    fn wave28_effect_watched_combat_damage_trigger(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if !target.is_some_and(|t| {
            t.starts_with("TargetSpec::Object(")
                || t.starts_with("TargetSpec::ObjectOfEachOpponent(")
                || t.starts_with("TargetSpec::ObjectOfEachPlayer(")
        }) || p.has("StaticAbilities")
            || p.has("ReplacementEffects")
            || p.has("Abilities")
            || p.has("Planeswalker")
            || p.has("EffectOwner")
        {
            return None;
        }
        if !matches!(
            p.take("RememberObjects").as_deref(),
            Some("Targeted" | "ParentTarget")
        ) {
            return None;
        }
        let delayed_dur = match p.take("Duration").as_deref() {
            None | Some("UntilEndOfTurn" | "EndOfTurn" | "End of Turn") => {
                "DelayedDuration::ThisTurn"
            }
            Some("UntilYourNextTurn") => "DelayedDuration::UntilYourNextTurn",
            Some(_) => return None,
        };
        if let Some(m) = p.take("ForgetOnMoved")
            && m != "Battlefield"
        {
            return None;
        }
        if let Some(m) = p.take("ExileOnMoved")
            && m != "Battlefield"
        {
            return None;
        }
        let trig_name = p.take("Triggers")?;
        if trig_name.contains(',') || !p.exhausted() {
            return None;
        }
        let trig_body = self.svars.get(trig_name.trim())?.clone();
        let (mode, mut tp) = Params::parse(&trig_body)?;
        tp.drop_prose();
        if mode != "DamageDone"
            || tp.take("CombatDamage").as_deref() != Some("True")
            || !matches!(
                tp.take("ValidSource").as_deref(),
                Some("Card.IsRemembered" | "Creature.IsRemembered")
            )
            || tp.has("OptionalDecider")
        {
            return None;
        }
        if let Some(z) = tp.take("TriggerZones")
            && !matches!(z.as_str(), "Command" | "Battlefield")
        {
            return None;
        }
        let trigger_expr = match tp.take("ValidTarget").as_deref() {
            Some("Player") => "Trigger::DealsCombatDamageToPlayer(&Filter::This)",
            Some("Opponent" | "Player.Opponent") => {
                "Trigger::DealsCombatDamageToOpponent(&Filter::This)"
            }
            Some("You") => "Trigger::DealsCombatDamageToYou(&Filter::This)",
            _ => return None,
        };
        let exec = tp.take("Execute")?;
        if !tp.exhausted() {
            return None;
        }
        let ebody = self.svars.get(exec.trim())?.clone();
        if ebody.contains("Remembered") || ebody.contains("EffectSource") {
            return None;
        }
        let mut inner = Chain::default();
        let saved_delayed = std::mem::replace(&mut self.in_delayed, true);
        let saved_mode = self.trigger_mode.replace("DamageDone".to_string());
        let saved_self = std::mem::replace(&mut self.trigger_is_self, false);
        let saved_block = self.block_line.take();
        let saved_dmg_src = std::mem::replace(&mut self.damage_trigger_binds_source, true);
        let read = self.chain(&ebody, &mut inner);
        self.in_delayed = saved_delayed;
        self.trigger_mode = saved_mode;
        self.trigger_is_self = saved_self;
        self.block_line = saved_block;
        self.damage_trigger_binds_source = saved_dmg_src;
        read?;
        if inner.effects.is_empty()
            || inner.target.is_some()
            || inner.second_target.is_some()
            || inner.third_target.is_some()
            || inner.could_add_mana
        {
            return None;
        }
        let effs = inner.effects.join(", ");
        Some(vec![format!(
            "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::OnTrigger {{ \
             trigger: &{trigger_expr}, watch: TriggerRemember::EachTarget, \
             duration: {delayed_dur} }}, condition: None, targets: None, \
             remember: TriggerRemember::None, effects: &[{effs}] }}"
        )])
    }

    /// Unbound `Effect | Triggers$ <DamageDone CombatDamage$ True to Player>`
    /// whose body deals `TriggerCount$DamageAmount` from `TriggeredSource` to
    /// `ValidTgts$ <Base>.ControlledBy TriggeredTarget` -> `RegisterDelayedTrigger`
    /// with `TargetSpec::ObjectOfEventPlayer` + `Effect::EventObjectDealsDamage`.
    fn wave28_effect_sea_devils_combat_damage(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if target.is_some()
            || p.has("RememberObjects")
            || p.has("StaticAbilities")
            || p.has("ReplacementEffects")
            || p.has("Abilities")
            || p.has("Planeswalker")
            || p.has("EffectOwner")
        {
            return None;
        }
        let delayed_dur = match p.take("Duration").as_deref() {
            None | Some("UntilEndOfTurn" | "EndOfTurn" | "End of Turn") => {
                "DelayedDuration::ThisTurn"
            }
            Some("UntilYourNextTurn") => "DelayedDuration::UntilYourNextTurn",
            Some(_) => return None,
        };
        let trig_name = p.take("Triggers")?;
        if trig_name.contains(',') || !p.exhausted() {
            return None;
        }
        let trig_body = self.svars.get(trig_name.trim())?.clone();
        let (mode, mut tp) = Params::parse(&trig_body)?;
        tp.drop_prose();
        if mode != "DamageDone"
            || tp.take("CombatDamage").as_deref() != Some("True")
            || tp.take("ValidTarget").as_deref() != Some("Player")
            || tp.has("OptionalDecider")
        {
            return None;
        }
        if let Some(z) = tp.take("TriggerZones")
            && !matches!(z.as_str(), "Command" | "Battlefield")
        {
            return None;
        }
        let raw_src = tp.take("ValidSource")?;
        if raw_src.contains("Remembered") || raw_src.contains("EffectSource") {
            return None;
        }
        let exec = tp.take("Execute")?;
        if !tp.exhausted() {
            return None;
        }
        let ebody = self.svars.get(exec.trim())?.clone();
        let (eapi, mut ep) = Params::parse(&ebody)?;
        ep.drop_prose();
        if eapi != "DealDamage"
            || !matches!(
                ep.take("DamageSource").as_deref(),
                Some("TriggeredSource" | "TriggeredSourceLKICopy")
            )
        {
            return None;
        }
        let valid_tgts = ep.take("ValidTgts")?;
        let base_tgt = valid_tgts
            .strip_suffix(".ControlledBy TriggeredTarget")?
            .trim();
        let raw_dmg = ep.take("NumDmg")?;
        if !ep.exhausted() {
            return None;
        }
        let resolved_dmg = self
            .svars
            .get(raw_dmg.trim())
            .map_or(raw_dmg.trim(), String::as_str);
        if resolved_dmg != "TriggerCount$DamageAmount" {
            return None;
        }
        let src_expr = self.filter_expr(&raw_src)?;
        let src_static = self.body.filter_static("TRIG_SRC", &src_expr);
        let tgt_expr = self.filter_expr(base_tgt)?;
        let tgt_static = self.body.filter_static("TRIG_TGT", &tgt_expr);
        Some(vec![format!(
            "Effect::RegisterDelayedTrigger {{ when: DelayedTriggerWhen::OnTrigger {{ \
             trigger: &Trigger::DealsCombatDamageToPlayer(&{src_static}), \
             watch: TriggerRemember::None, duration: {delayed_dur} }}, \
             condition: None, targets: Some(TargetReq::one(TargetSpec::ObjectOfEventPlayer(&{tgt_static}))), \
             remember: TriggerRemember::None, \
             effects: &[Effect::EventObjectDealsDamage {{ amount: Amount::EventAmount, target: TargetSpec::ObjectOfEventPlayer(&{tgt_static}) }}] }}"
        )])
    }

    /// `Counter | TargetType$ Activated,Triggered | RememberCountered$ True | SubAbility$ <DBEffect>`
    /// where `<DBEffect>` removes all abilities from the countered ability's battlefield
    /// source while this permanent remains on the battlefield (`Effect::TargetSourceLosesAbilities`).
    pub(super) fn wave28_effects_counter_source_loses_abilities(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || !target.is_some_and(|t| t.starts_with("TargetSpec::AbilityOnStack("))
            || p.peek("RememberCountered") != Some("True")
            || p.peek("Destination").is_some()
            || p.peek("Defined").is_some()
        {
            return None;
        }
        let sub_name = sub.as_deref()?;
        let sub_body = self.svars.get(sub_name.trim())?.clone();
        let (sub_api, mut sp) = Params::parse(&sub_body)?;
        sp.drop_prose();
        if sub_api != "Effect"
            || sp.take("RememberObjects").as_deref() != Some("Remembered")
            || sp.take("Duration").as_deref() != Some("AsLongAsInPlay")
            || sp.take("ConditionDefined").as_deref() != Some("Remembered")
        {
            return None;
        }
        if let Some(f) = sp.take("ForgetOnMoved")
            && f != "Battlefield"
        {
            return None;
        }
        let cond_present = sp.take("ConditionPresent")?;
        let st_name = sp.take("StaticAbilities")?;
        if st_name.contains(',') {
            return None;
        }
        let next_sub = sp.take("SubAbility");
        if !sp.exhausted() {
            return None;
        }
        let st_body = self.svars.get(st_name.trim())?.clone();
        let (smode, mut stp) = Params::parse(&st_body)?;
        stp.drop_prose();
        if smode != "Continuous"
            || stp.take("Affected").as_deref() != Some("Card.IsRemembered")
            || stp.take("RemoveAllAbilities").as_deref() != Some("True")
            || !matches!(
                stp.take("AffectedZone").as_deref(),
                None | Some("Battlefield")
            )
            || !stp.exhausted()
        {
            return None;
        }
        // Every alternative in `ConditionPresent$` must be `<Filter>.inZoneBattlefield`
        // (matching `TargetSourceLosesAbilities`'s battlefield check).
        let mut stripped_parts = Vec::new();
        for alt in cond_present
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let clean = alt.strip_suffix(".inZoneBattlefield")?;
            stripped_parts.push(clean);
        }
        if stripped_parts.is_empty() {
            return None;
        }
        let filter_expr = self.filter_expr(&stripped_parts.join(","))?;
        let filter_static = self.body.filter_static("SRC_LOSES", &filter_expr);

        let mut trailing = None;
        if let Some(cname) = next_sub {
            self.consume_optional_remember_cleanup(cname, &mut trailing)?;
        }
        let mut probe = p.clone();
        probe.take("RememberCountered");
        probe.take("TargetType");
        if !probe.exhausted() {
            return None;
        }
        *p = probe;
        *sub = trailing;
        Some(vec![
            "Effect::CounterTargetAbility".to_string(),
            format!("Effect::TargetSourceLosesAbilities {{ source_filter: &{filter_static} }}"),
        ])
    }

    /// Slot-2 `Effect | ValidTgts$ Opponent | RememberObjects$ ParentTarget & Targeted | StaticAbilities$ MustAttack`
    /// -> `Effect::ModifyTargets { modifier: Modifier::MustAttackPlayer(PlayerRel::SecondTargetPlayerOrController), duration: Duration::UntilEndOfTurn }`.
    pub(super) fn wave28_effects_must_attack_second_target(
        &mut self,
        p: &mut Params,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if chain.second_target.as_deref() != Some("TargetSpec::AnyOpponent")
            || !chain
                .target
                .as_deref()
                .is_some_and(|t| t.starts_with("TargetSpec::Object("))
        {
            return None;
        }
        let mut probe = p.clone();
        if probe.take("RememberObjects").as_deref() != Some("ParentTarget & Targeted") {
            return None;
        }
        if let Some(m) = probe.take("ExileOnMoved")
            && m != "Battlefield"
        {
            return None;
        }
        if let Some(m) = probe.take("ForgetOnMoved")
            && m != "Battlefield"
        {
            return None;
        }
        let duration = match probe.take("Duration").as_deref() {
            None | Some("UntilEndOfTurn" | "EndOfTurn" | "End of Turn") => {
                "Duration::UntilEndOfTurn"
            }
            Some("UntilEndOfCombat") => "Duration::UntilEndOfCombat",
            Some(_) => return None,
        };
        let st_name = probe.take("StaticAbilities")?;
        if st_name.contains(',') || !probe.exhausted() {
            return None;
        }
        let st_body = self.svars.get(st_name.trim())?.clone();
        let (smode, mut stp) = Params::parse(&st_body)?;
        stp.drop_prose();
        if smode != "MustAttack"
            || !matches!(
                stp.take("ValidCreature").as_deref(),
                Some("Creature.IsRemembered" | "Card.IsRemembered")
            )
            || !matches!(
                stp.take("MustAttack").as_deref(),
                Some("Remembered" | "Player.IsRemembered")
            )
            || !stp.exhausted()
        {
            return None;
        }
        *p = probe;
        Some(vec![format!(
            "Effect::ModifyTargets {{ \
             modifier: Modifier::MustAttackPlayer(PlayerRel::SecondTargetPlayerOrController), \
             duration: {duration} }}"
        )])
    }

    /// Companion to `wave27c_is_chained_target_only_slot2` recognizing bare
    /// targeting-only `DB$ Pump` subabilities as `TargetOnly`.
    pub(super) fn wave28_effects_is_chained_target_only_slot2(&self, sub: Option<&str>) -> bool {
        let Some(sub_name) = sub else {
            return false;
        };
        let Some(body) = self.svars.get(sub_name.trim()) else {
            return false;
        };
        let Some((api, mut sp)) = Params::parse(body) else {
            return false;
        };
        sp.drop_prose();
        api == "Pump" && Self::is_bare_target_only_pump(&sp) && sp.has("ValidTgts")
    }

    /// Companion to `wave27c_chain_extra_target` for 3-slot `TargetOnly` chains
    /// where Slot 3 is spelled as bare `DB$ Pump | ValidTgts$ ... | SubAbility$ ...`.
    pub(super) fn wave28_effects_chain_extra_target(
        &mut self,
        api: &str,
        p: &mut Params,
        valid: &str,
        spec: &str,
        chain: &mut Chain,
    ) -> bool {
        if chain.second_target.is_some() || api != "TargetOnly" || !chain.effects.is_empty() {
            return false;
        }
        let Some(sub_name) = p.peek("SubAbility") else {
            return false;
        };
        let Some(body) = self.svars.get(sub_name.trim()) else {
            return false;
        };
        let Some((s3_api, mut s3_p)) = Params::parse(body) else {
            return false;
        };
        s3_p.drop_prose();
        if s3_api != "Pump" || !Self::is_bare_target_only_pump(&s3_p) || !s3_p.has("ValidTgts") {
            return false;
        }
        let first_spec = chain.target.as_deref().unwrap_or_default();
        let followup_ok = if first_spec.starts_with("TargetSpec::CardInGraveyard(")
            && spec.starts_with("TargetSpec::CardInGraveyard(")
        {
            self.wave30b_is_all_gy_targets_followup(s3_p.peek("SubAbility"))
        } else {
            first_spec.starts_with("TargetSpec::Object(")
                && spec.starts_with("TargetSpec::Object(")
                && (self.wave28_can_all_targets_followup(s3_p.peek("SubAbility"))
                    || self.wave29b_can_three_slot_qualified_tap_untap(
                        s3_p.peek("SubAbility"),
                        chain,
                        spec,
                        &s3_p,
                    ))
        };
        if !followup_ok {
            return false;
        }
        let _ = valid;
        let constraint = match p.peek("TargetUnique") {
            None => None,
            Some("True") => {
                p.take("TargetUnique");
                Some("TargetConstraint::DistinctFromPriorTargetGroups")
            }
            Some(_) => return false,
        };
        let up_to = if p.peek("TargetMin") == Some("1")
            && matches!(p.peek("TargetMax"), None | Some("1"))
        {
            p.take("TargetMin");
            p.take("TargetMax");
            None
        } else if p.peek("TargetMin") == Some("0")
            && matches!(p.peek("TargetMax"), None | Some("1"))
        {
            p.take("TargetMin");
            p.take("TargetMax");
            Some(1)
        } else if p.peek("TargetMin").is_none() && p.peek("TargetMax").is_none() {
            None
        } else {
            return false;
        };
        chain.second_target = Some(spec.to_string());
        chain.second_target_up_to = up_to;
        chain.second_target_constraint = constraint;
        true
    }

    fn wave28_can_all_targets_followup(&self, sub: Option<&str>) -> bool {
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
        matches!(
            api.as_str(),
            "Destroy"
                | "Tap"
                | "Untap"
                | "Pump"
                | "PutCounter"
                | "RemoveCounter"
                | "ChangeZone"
                | "Phases"
                | "Detain"
                | "Goad"
                | "Regenerate"
        )
    }
}
