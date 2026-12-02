//! Wave 29 Lane-4 scriptgen lowerings for chosen-source damage shields,
//! evenly divided damage spells, and counter-removal chains backed by existing
//! `baylee-cards-dsl` and `baylee-engine` primitives.

use super::{Chain, Params, Tx, chains::LineFlags, counter_kind};

impl Tx<'_> {
    /// Lowers `ChooseCard | Choices$ <F>` followed by `Effect |
    /// ReplacementEffects$ <R>` creating a one-shot shield for the next damage
    /// that chosen source would deal to you (optionally preventing all but `k`
    /// damage with `1 <= k < 255`) into `Effect::PreventNextFromChosenSource`.
    #[allow(clippy::too_many_lines)]
    pub(super) fn wave29_choose_card_prevent_next_from_source(
        &mut self,
        mut p: Params,
        sub: Option<&str>,
        chain: &mut Chain,
    ) -> Option<()> {
        if chain.target.is_some() || chain.second_target.is_some() {
            return None;
        }
        p.drop_prose();
        let is_mandatory = match p.take("Mandatory").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if p.has("ValidTgts")
            || !matches!(p.take("Defined").as_deref(), None | Some("You"))
            || !matches!(p.take("Amount").as_deref(), None | Some("1"))
        {
            return None;
        }
        let choices = p.take("Choices")?;
        if choices.contains(',') || choices.contains(' ') || !p.exhausted() {
            return None;
        }
        let sub_name = sub?.trim();
        let eff_body = self.svars.get(sub_name)?.clone();
        let (eff_api, mut eff) = Params::parse(&eff_body)?;
        eff.drop_prose();
        if eff_api != "Effect"
            || eff.has("RememberObjects")
            || eff.has("ValidTgts")
            || !matches!(
                eff.take("Duration").as_deref(),
                None | Some("UntilEndOfTurn")
            )
        {
            return None;
        }
        if eff.has("ConditionDefined") {
            if eff.take("ConditionDefined").as_deref() != Some("ChosenCard")
                || !matches!(
                    eff.take("ConditionPresent").as_deref(),
                    Some("Card" | "Card,Emblem")
                )
                || !matches!(
                    eff.take("ConditionCompare").as_deref(),
                    None | Some("GE1" | "GT0" | "NE0")
                )
            {
                return None;
            }
        } else if is_mandatory || eff.has("ConditionPresent") || eff.has("ConditionCompare") {
            return None;
        }
        let rep_name = eff.take("ReplacementEffects")?;
        let trailing = match eff.take("SubAbility") {
            None => None,
            Some(ref clean) if self.is_wave8_cleanup_svar(clean, true) => None,
            Some(other) => Some(other),
        };
        if !eff.exhausted() {
            return None;
        }
        let rep_body = self.svars.get(rep_name.trim())?.clone();
        let (event, mut shield) = Params::parse(&rep_body)?;
        shield.drop_prose();
        let valid_src = shield.take("ValidSource")?;
        let qual = choices.split_once('.').map(|(_, q)| q);
        let src_matches = valid_src == "Card.ChosenCard"
            || valid_src == "Card.ChosenCardStrict"
            || qual.is_some_and(|q| {
                valid_src == format!("Card.ChosenCard+{q}")
                    || valid_src == format!("Card.ChosenCardStrict+{q}")
            });
        if event != "DamageDone"
            || !matches!(
                shield.take("ActiveZones").as_deref(),
                None | Some("Command")
            )
            || !src_matches
            || shield.take("ValidTarget").as_deref() != Some("You")
            || shield.take("PreventionEffect").as_deref() != Some("True")
        {
            return None;
        }
        let combat_only = match shield.take("IsCombat").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let rw_name = shield.take("ReplaceWith")?;
        if !shield.exhausted() {
            return None;
        }
        let all_but = self.wave29_chosen_shield_all_but(&rw_name)?;
        let filter_expr = self.filter_expr(&choices)?;
        let src_ref = if filter_expr == "Filter::Any" {
            "&Filter::Any".to_string()
        } else {
            format!("&{}", self.body.filter_static("SOURCE", &filter_expr))
        };
        chain.effects.push(format!(
            "Effect::PreventNextFromChosenSource {{ sources: {src_ref}, combat_only: {combat_only}, all_but: {all_but}, gain_life: false }}"
        ));
        self.chain_sub_ability(trailing, chain)
    }

    fn wave29_chosen_shield_all_but(&self, rw_name: &str) -> Option<u8> {
        let trimmed = rw_name.trim();
        if self.exiles_itself(trimmed) {
            return Some(0);
        }
        let body = self.svars.get(trimmed)?;
        let (api, mut rw) = Params::parse(body)?;
        rw.drop_prose();
        if api != "ReplaceDamage" {
            return None;
        }
        let raw_amt = rw.take("Amount")?;
        let next = rw.take("SubAbility")?;
        if !rw.exhausted() || !self.exiles_itself(next.trim()) {
            return None;
        }
        let resolved = self
            .svars
            .get(raw_amt.trim())
            .map_or(raw_amt.trim(), String::as_str)
            .trim();
        let rest = resolved.strip_prefix("ReplaceCount$DamageAmount/Minus.")?;
        let keep: u8 = rest.trim().parse().ok()?;
        // In `damage::candidates`, `u8::MAX` is reserved as an internal sentinel.
        (1..u8::MAX).contains(&keep).then_some(keep)
    }

    /// Lowers `DealDamage | ValidTgts$ Any | TargetMin$ 0 | TargetMax$ <all> |
    /// DivideEvenly$ RoundedDown` into `Effect::DealDamageEvenly` with
    /// `TargetReq::up_to(TargetSpec::AnyTarget, u8::MAX)`.
    pub(super) fn wave29_fireball_deal_damage(
        &mut self,
        orig: &Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if chain.target.is_some() || chain.second_target.is_some() {
            return None;
        }
        let mut p = orig.clone();
        p.drop_prose();
        p.take("ValidTgtsDesc");
        p.take("TgtPrompt");
        if p.take("DivideEvenly").as_deref() != Some("RoundedDown")
            || p.take("ValidTgts").as_deref() != Some("Any")
            || p.take("TargetMin").as_deref() != Some("0")
            || p.has("DamageSource")
            || p.has("NoPrevention")
            || p.has("OptionalDecider")
            || p.has("RememberDamaged")
            || p.has("ExcessSVar")
            || p.has("ExcessDamage")
            || p.has("DividedAsYouChoose")
            || p.has("Condition")
            || p.has("ConditionCheckSVar")
            || p.has("ConditionPresent")
            || p.has("ConditionDefined")
            || p.has("AtEOT")
            || p.has("ReplaceDyingDefined")
            || p.has("UnlessCost")
            || p.has("UnlessPayer")
            || p.has("SubAbility")
        {
            return None;
        }
        let target_max = p.take("TargetMax")?;
        if !self.wave29_is_unbounded_any_target_max(&target_max) {
            return None;
        }
        let num_dmg = p.take("NumDmg")?;
        if !p.exhausted() {
            return None;
        }
        let amount = self.amount_or_count_ext(&num_dmg)?;
        chain.target = Some("TargetSpec::AnyTarget".to_string());
        chain.target_up_to = Some(u8::MAX);
        chain.effects.push(format!(
            "Effect::DealDamageEvenly {{ amount: {amount}, target: TargetSpec::AnyTarget }}"
        ));
        Some(())
    }

    fn wave29_is_unbounded_any_target_max(&self, raw: &str) -> bool {
        let expr = self
            .svars
            .get(raw.trim())
            .map_or(raw.trim(), String::as_str)
            .trim();
        let Some((lhs_raw, rhs_raw)) = expr.split_once("/Plus.") else {
            return false;
        };
        let resolve = |part: &str| -> String {
            let trimmed = part.trim();
            let trimmed = trimmed.strip_prefix("SVar$").unwrap_or(trimmed).trim();
            self.svars
                .get(trimmed)
                .map_or(trimmed, String::as_str)
                .trim()
                .to_string()
        };
        let lhs = resolve(lhs_raw);
        let rhs = resolve(rhs_raw);
        matches!(
            (lhs.as_str(), rhs.as_str()),
            ("PlayerCountPlayers$Amount", "Count$Valid Any")
                | ("Count$Valid Any", "PlayerCountPlayers$Amount")
        )
    }

    /// Lowers `RemoveCounter | Defined$ Enchanted|Equipped | CounterType$ All |
    /// CounterNum$ All` (on a battlefield permanent ability) to
    /// `Effect::RemoveCounters { subject: RemoveCounterSubject::Attached, kind: None, count: All }`.
    pub(super) fn wave29_remove_counter_attached_all(
        &self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || targets_here
            || target.is_some()
            || p.has("Choices")
            || p.has("RememberRemoved")
            || p.has("RememberAmount")
            || p.peek("UpTo").is_some_and(|v| v != "False")
            || !matches!(p.peek("Defined"), Some("Enchanted" | "Equipped"))
            || !p
                .peek("CounterType")
                .is_some_and(|c| c.eq_ignore_ascii_case("All"))
            || p.peek("CounterNum") != Some("All")
        {
            return None;
        }
        p.take("Defined");
        p.take("CounterType");
        p.take("CounterNum");
        p.take("UpTo");
        Some(vec![
            "Effect::RemoveCounters { subject: RemoveCounterSubject::Attached, kind: None, count: RemoveCounterCount::All }"
                .to_string(),
        ])
    }

    /// Fallback chain handler for `RemoveCounter | RememberRemoved$/RememberAmount$`
    /// covering dynamic `CounterNum$`, `Exact`/`UpTo`/`All` removals on self or
    /// targets, `Optional$ True`, and child `ConditionCheckSVar$` gates (`GE1` /
    /// `EQ0`) or `Count$RememberedSize` / `Count$RememberedNumber` consumers.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub(super) fn wave29_remove_counter_remembered_chain(
        &mut self,
        orig_p: &mut Params,
        sub: &mut Option<String>,
        optional_counter: bool,
        target: Option<&str>,
        flags: LineFlags,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        let mut p = orig_p.clone();
        if p.has("Choices") || p.has("AtEOT") || p.has("ReplaceDyingDefined") {
            return None;
        }
        let rem_removed = match p.take("RememberRemoved").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let rem_amount = match p.take("RememberAmount").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if !rem_removed && !rem_amount {
            return None;
        }
        let up_to = match p.take("UpTo").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let code = p.take("CounterType")?;
        let is_all_type = code.eq_ignore_ascii_case("All");
        let kind_opt = if is_all_type || code.eq_ignore_ascii_case("Any") {
            None
        } else {
            Some(counter_kind(code.trim())?)
        };
        let num_raw = p.take("CounterNum")?;
        if is_all_type && num_raw.trim() != "All" {
            return None;
        }
        let defined = p.take("Defined");
        if !p.exhausted() {
            return None;
        }

        let is_target_subject = (flags.targets_here
            && target.is_some()
            && matches!(
                defined.as_deref(),
                None | Some("Targeted" | "ParentTarget" | "ThisTargetedCard")
            ))
            || (!flags.targets_here
                && target.is_some()
                && matches!(
                    defined.as_deref(),
                    Some("Targeted" | "ParentTarget" | "ThisTargetedCard")
                ));

        let prior_counter_removal = chain
            .effects
            .iter()
            .any(|e| e.contains("RemoveCounter") || e.contains("RemoveAllCounters"));

        let (subject_expr, this_way_amt, is_self) = if is_target_subject {
            let t = target?;
            if !t.starts_with("TargetSpec::Object(")
                && !t.starts_with("TargetSpec::Player(")
                && t != "TargetSpec::AnyTarget"
            {
                return None;
            }
            (
                "RemoveCounterSubject::Targets".to_string(),
                "Amount::ThisWay(ThisWay::CountersRemovedFromTargets)".to_string(),
                false,
            )
        } else if !self.on_a_spell
            && target.is_none()
            && matches!(defined.as_deref(), None | Some("Self"))
        {
            let tw = match &kind_opt {
                Some(kind) => format!("Amount::ThisWay(ThisWay::CountersRemoved({kind}))"),
                None if !prior_counter_removal => {
                    "Amount::ThisWay(ThisWay::CountersRemovedAny)".to_string()
                }
                None => return None,
            };
            ("RemoveCounterSubject::Source".to_string(), tw, true)
        } else if !self.on_a_spell
            && target.is_none()
            && matches!(defined.as_deref(), Some("Enchanted" | "Equipped"))
            && !prior_counter_removal
        {
            (
                "RemoveCounterSubject::Attached".to_string(),
                "Amount::ThisWay(ThisWay::CountersRemovedAny)".to_string(),
                false,
            )
        } else {
            return None;
        };

        let mut plain_self_n: Option<u8> = None;
        let mut max_fixed: Option<u32> = None;
        let count_expr = match num_raw.trim() {
            "All" if !up_to => "RemoveCounterCount::All".to_string(),
            "Any" if !up_to => "RemoveCounterCount::AnyNumber".to_string(),
            raw => {
                let amt = self.amount_or_count_ext(raw)?;
                if let Some(num) = amt
                    .strip_prefix("Amount::Fixed(")
                    .and_then(|s| s.strip_suffix(')'))
                    && let Ok(parsed) = num.parse::<u32>()
                {
                    max_fixed = Some(parsed);
                    if is_self && !up_to {
                        plain_self_n = u8::try_from(parsed).ok();
                    }
                }
                if up_to {
                    format!("RemoveCounterCount::UpTo({amt})")
                } else {
                    format!("RemoveCounterCount::Exact({amt})")
                }
            }
        };

        let rem_eff = match (plain_self_n, &kind_opt) {
            (Some(n), Some(kind)) => {
                format!("Effect::RemoveCounterSelf {{ kind: {kind}, n: {n} }}")
            }
            (_, Some(kind))
                if !is_self && is_target_subject && !up_to && num_raw.trim() == "All" =>
            {
                format!(
                    "Effect::RemoveAllCountersFilter {{ filter: &Filter::Reference, kind: {kind} }}"
                )
            }
            _ => {
                let kind_expr = kind_opt
                    .as_ref()
                    .map_or_else(|| "None".to_string(), |k| format!("Some({k})"));
                format!(
                    "Effect::RemoveCounters {{ subject: {subject_expr}, kind: {kind_expr}, count: {count_expr} }}"
                )
            }
        };

        let start_sub = sub.clone()?;
        let saved_amt = self
            .wave29_remembered_amount_expr
            .replace(this_way_amt.clone());
        let walked = self.wave29_walk_removed_counter_tail(
            &start_sub,
            &this_way_amt,
            optional_counter,
            max_fixed,
            target,
            flags,
        );
        self.wave29_remembered_amount_expr = saved_amt;

        let (tail_effs, next_sub) = walked?;
        let mut out = vec![rem_eff];
        out.extend(tail_effs);
        *orig_p = p;
        *sub = next_sub;
        Some(out)
    }

    fn wave29_walk_removed_counter_tail(
        &mut self,
        start_sub: &str,
        this_way_amt: &str,
        optional_counter: bool,
        max_fixed: Option<u32>,
        target: Option<&str>,
        flags: LineFlags,
    ) -> Option<(Vec<String>, Option<String>)> {
        let mut out = Vec::new();
        let mut cursor = Some(start_sub.trim().to_string());
        let mut steps = 0_u8;
        while let Some(name) = cursor.take() {
            steps += 1;
            if steps > 8 {
                return None;
            }
            let body = self.svars.get(&name)?.clone();
            let (step_api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if step_api == "Cleanup" {
                let rem = sp.take("ClearRemembered");
                let next_after = sp.take("SubAbility");
                if rem.as_deref() != Some("True") || !sp.exhausted() || next_after.is_some() {
                    return None;
                }
                return Some((out, None));
            }
            if sp.has("ValidTgts")
                || sp.has("Condition")
                || sp.has("ConditionDefined")
                || sp.has("ConditionPresent")
                || sp.has("UnlessCost")
                || sp.has("AtEOT")
                || sp.has("ReplaceDyingDefined")
                || sp.has("OptionalDecider")
            {
                return None;
            }
            let cond_opt = if let Some(var) = sp.take("ConditionCheckSVar") {
                let def = self.svars.get(var.trim())?.trim();
                if !matches!(
                    def,
                    "Count$RememberedSize" | "Remembered$Amount" | "Count$RememberedNumber"
                ) {
                    return None;
                }
                let cmp = sp.take("ConditionSVarCompare");
                let (cond_expr, is_positive) =
                    Self::wave29_removed_count_condition(this_way_amt, cmp.as_deref(), max_fixed)?;
                if optional_counter && !is_positive {
                    return None;
                }
                Some(cond_expr)
            } else {
                if sp.has("ConditionSVarCompare") || optional_counter {
                    return None;
                }
                None
            };
            let next_after = sp.take("SubAbility");
            let effs = self.effect_of_with_prior(
                &step_api,
                &mut sp,
                target,
                LineFlags {
                    targets_here: false,
                    targets_a_player: flags.targets_a_player,
                    single_target: flags.single_target,
                    prior_target_used: target.is_some(),
                },
            )?;
            if effs.is_empty() || !sp.exhausted() {
                return None;
            }
            if let Some(cond_expr) = cond_opt {
                out.push(format!(
                    "Effect::IfCondition {{ condition: {cond_expr}, then: &[{}], otherwise: &[] }}",
                    effs.join(", ")
                ));
            } else {
                out.extend(effs);
            }
            cursor = next_after;
        }
        Some((out, None))
    }

    fn wave29_removed_count_condition(
        amt_expr: &str,
        cmp: Option<&str>,
        max_fixed: Option<u32>,
    ) -> Option<(String, bool)> {
        match cmp.map(str::trim) {
            None | Some("GE1" | "GT0" | "NE0") => {
                if max_fixed == Some(0) {
                    return None;
                }
                Some((format!("Condition::AmountAtLeast({amt_expr}, 1)"), true))
            }
            Some("EQ0" | "LE0" | "LT1") => Some((
                format!("Condition::Not(&Condition::AmountAtLeast({amt_expr}, 1))"),
                false,
            )),
            Some(other) => {
                let bound =
                    if let Some(n) = other.strip_prefix("GE").and_then(|s| s.parse::<u32>().ok()) {
                        n
                    } else {
                        let n = other
                            .strip_prefix("GT")
                            .and_then(|s| s.parse::<u32>().ok())?;
                        n.checked_add(1)?
                    };
                if bound == 0 || max_fixed.is_some_and(|m| bound > m) {
                    return None;
                }
                Some((
                    format!("Condition::AmountAtLeast({amt_expr}, {bound})"),
                    true,
                ))
            }
        }
    }
}
