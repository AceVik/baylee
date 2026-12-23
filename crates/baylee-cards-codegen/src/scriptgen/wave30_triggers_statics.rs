//! Wave 30 Lane 2 pure-`scriptgen` lowerings for triggers, static abilities,
//! replacement effects, and spell/activation conditions:
//!
//! 1. **Dynamic `S: Mode$ ReduceCost` amounts (`wave30_reduce_cost_amount`)**:
//!    - `Count$CountersRemovedThisTurn ENERGY You` -> `Amount::EnergyRemovedThisTurn(PlayerRel::You)`
//!    - `PlayerCountRegisteredOpponents$NonCombatDamageDealtThisTurn` -> `Amount::NonCombatDamageDealtToOpponentsThisTurn`
//!    - `Count$ValidGraveyard <Filter>$CardTypes` -> `Amount::DistinctCardTypesInZone`
//!    - `PlayerCountPropertyYou$OpponentsAttackedThisTurn` -> `Amount::OpponentsAttackedThisTurn`
//!    - `PlayerCountOpponents$HasPropertywasDealtDamageThisTurn` -> `Amount::OpponentsDealtDamageThisTurn`
//!    - `PlayerCountPropertyYou$SacrificedPermanentTypesThisTurn` -> `Amount::DistinctSacrificedCardTypesThisTurn(PlayerRel::You)`
//!    - `Count$ValidBattlefield,Hand <Filter>` -> `Amount::Sum` over `Battlefield` and `HandYou`
//! 2. **Day/Night named conditions (`Day` / `Night`)** in `activated.rs::named_condition`.
//! 3. **`S: Mode$ CantPreventDamage` & `R: Event$ Counter` (`Layer$ CantHappen`)**:
//!    - `ValidSource$` on non-combat-only `CantPreventDamage` (`Modifier::DamageCantBePrevented`)
//!    - `EffectZone$ Stack` with `ValidSource$ Spell.Self` (`zone = ZoneRef::Stack`)
//!    - Conditional self-uncounterable `R: Event$ Counter` supporting `Secondary$ True` and `IsPresent$`
//! 4. **External ETB counter replacements (`K:ETBReplacement:Other:...` & `R: Event$ Moved`)**:
//!    - `Modifier::AdditionalCounterOnEntryByCount { kind, count }` for fixed and `PtCount` counts
//! 5. **Standing self-regeneration (`R: Event$ Destroy | Regeneration$ True`)**:
//!    - `Modifier::RegenerateInsteadOfDestroy`
//! 6. **Class `AddReplacementEffect$` & `ReplacementRule` condition attachment** (`wave30_append_replacement_condition`)
//!    and battlefield permanent `AddCounter` replacement filters.
//! 7. **Self loyalty-as-instant (`S: Mode$ CastWithFlash | ValidSA$ Activated.Loyalty | ValidCard$ Card.Self`)**.
//! 8. **Self-ETB `ChangesZone` `ManaSpent$` / `ManaNotSpent$`**:
//!    - `ManaSpent$ <C>` -> intervening-if `Condition::AmountAtLeast(Amount::ManaColorSpentToCast(..), 1)`
//!    - `ManaNotSpent$ <C>` -> unconditional ETB trigger wrapped in `Effect::IfCondition`
//! 9. **Self `DamageDone` redundant `TriggerController$ TriggeredSourceController`**.
//! 10. **Dual main-phase triggers (`Phase$ Main1,Main2` -> `StepKind::FirstMain` + `StepKind::PostcombatMain`)**
//!     for both standalone `T:` and granted `AddTrigger$`, plus `Phase$ End Of Turn`.
//! 11. **Omitted blocker `ValidCard$` on `S: Mode$ CantBlockUnless | Attacker$ ...`** (defaults to `Creature`).
//! 12. **Static `CheckSVar$` / trigger `CheckSVar$` / computed P/T / 4-field `etbCounter:` / spell `CantBeCast`**:
//!     - `Continuous.CheckSVar` (`OpponentHasNoCardsInHand`, `LinkedExile` distinct card types, `SpellsCastThisTurn`)
//!     - `ChangesZone.CheckSVar` opponent-controls-more comparison (`Condition::OpponentControlsMore`)
//!     - `static_pt_amount` (`Count$CardCounters.<K>`, `SVar$X/Plus.Y`, `SVar$X/Times.N`)
//!     - 4-field `K:etbCounter:<K>:<X>:<desc>` omitting `no condition` when `X` is a valid ETB `Amount`
//!     - Spell-face `S: Mode$ CantBeCast | ValidCard$ Card.Self | EffectZone$ All` merged into `spell!(...)`

use super::statics::simple_const_filter;
use super::{Params, Tx, counter_kind};

fn single_mana_symbol(raw: &str) -> Option<&'static str> {
    match raw.trim() {
        "W" => Some("ManaColor::White"),
        "U" => Some("ManaColor::Blue"),
        "B" => Some("ManaColor::Black"),
        "R" => Some("ManaColor::Red"),
        "G" => Some("ManaColor::Green"),
        _ => None,
    }
}

fn negate_cond(cond: &str) -> String {
    let trimmed = cond.trim();
    if let Some(inner) = trimmed
        .strip_prefix("Condition::Not(&")
        .and_then(|s| s.strip_suffix(')'))
    {
        return inner.to_string();
    }
    format!("Condition::Not(&{trimmed})")
}

impl Tx<'_> {
    /// Extended dynamic `Amount` lowerings for `S: Mode$ ReduceCost`.
    pub(super) fn wave30_reduce_cost_amount(&mut self, def: &str) -> Option<String> {
        let trimmed = def.trim();
        if trimmed == "Count$CountersRemovedThisTurn ENERGY You" {
            return Some("Amount::EnergyRemovedThisTurn(PlayerRel::You)".to_string());
        }
        if trimmed == "PlayerCountRegisteredOpponents$NonCombatDamageDealtThisTurn" {
            return Some("Amount::NonCombatDamageDealtToOpponentsThisTurn".to_string());
        }
        if trimmed == "PlayerCountPropertyYou$OpponentsAttackedThisTurn" {
            return Some("Amount::OpponentsAttackedThisTurn".to_string());
        }
        if trimmed == "PlayerCountRegisteredOpponents$HasPropertywasDealtCombatDamageThisTurn" {
            return Some("Amount::OpponentsDealtCombatDamageThisTurn".to_string());
        }
        if trimmed == "PlayerCountOpponents$HasPropertywasDealtDamageThisTurn" {
            return Some("Amount::OpponentsDealtDamageThisTurn".to_string());
        }
        if trimmed == "PlayerCountPropertyYou$SacrificedPermanentTypesThisTurn" {
            return Some("Amount::DistinctSacrificedCardTypesThisTurn(PlayerRel::You)".to_string());
        }
        if let Some(rest) = trimmed.strip_prefix("Count$ValidGraveyard ")
            && let Some((raw_valid, suffix)) = rest.split_once('$')
            && suffix.trim() == "CardTypes"
        {
            return self.wave30_graveyard_card_types_amount(raw_valid.trim());
        }
        None
    }

    fn wave30_graveyard_card_types_amount(&mut self, inner: &str) -> Option<String> {
        if inner.is_empty() || inner.contains(',') || inner.contains('$') {
            return None;
        }
        let (zone, cleaned) = match inner.split_once('.') {
            None => {
                if inner.contains("Own") || inner.contains("Ctrl") {
                    return None;
                }
                ("ZoneSel::GraveyardAll", inner.to_string())
            }
            Some((base, qual)) => {
                let mut zone = "ZoneSel::GraveyardAll";
                let mut rest = Vec::new();
                for atom in qual.split('+').map(str::trim).filter(|s| !s.is_empty()) {
                    match atom {
                        "YouOwn" | "YouCtrl" => zone = "ZoneSel::GraveyardYou",
                        "OppOwn" | "OppCtrl" => zone = "ZoneSel::GraveyardOpponents",
                        _ if atom.contains("Own") || atom.contains("Ctrl") => return None,
                        _ => rest.push(atom),
                    }
                }
                let cleaned = if rest.is_empty() {
                    base.trim().to_string()
                } else {
                    format!("{}.{}", base.trim(), rest.join("+"))
                };
                (zone, cleaned)
            }
        };
        let filter_expr = self.filter_expr_in_zone(&cleaned, true)?;
        let filter_ref = if simple_const_filter(&filter_expr) {
            format!("&{filter_expr}")
        } else {
            format!("&{}", self.body.filter_static("CARD_TYPES", &filter_expr))
        };
        Some(format!(
            "Amount::DistinctCardTypesInZone {{ zone: {zone}, filter: {filter_ref} }}"
        ))
    }

    /// Extended `S: Mode$ CantPreventDamage`:
    /// - Non-combat-only `ValidSource$` (`Modifier::DamageCantBePrevented`)
    /// - `EffectZone$ Stack` with `ValidSource$ Spell.Self` (with optional `CheckSVar$`/`IsPresent$`)
    pub(super) fn wave30_cant_prevent_damage(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.has("IsCombat") || p.has("CombatDamage") {
            return None;
        }
        if let Some(sec) = p.take("Secondary")
            && sec != "True"
        {
            return None;
        }
        let zone = match p.take("EffectZone").as_deref() {
            None | Some("Battlefield") => None,
            Some("Stack") => Some(", zone = ZoneRef::Stack"),
            Some(_) => return None,
        };
        let valid_source = p.take("ValidSource")?;
        let filter = if zone.is_some() {
            if valid_source != "Spell.Self" && valid_source != "Card.Self" {
                return None;
            }
            "Filter::This".to_string()
        } else if valid_source == "Card.Self" {
            "Filter::This".to_string()
        } else {
            self.filter_expr(&valid_source)?
        };
        let cond = self.wave30_stack_or_bf_condition(&mut p)?;
        if !p.exhausted() {
            return None;
        }
        let mut expr = Self::static_expr(&filter, "Modifier::DamageCantBePrevented");
        if (zone.is_some() || !cond.is_empty())
            && let Some(open) = expr.strip_suffix(')')
        {
            expr = format!("{open}{}{cond})", zone.unwrap_or_default());
        }
        self.body.abilities.push(expr);
        Some(())
    }

    /// Extended conditional self-uncounterable `R: Event$ Counter` (`Layer$ CantHappen`):
    /// allows optional `Secondary$ True`, `CheckSVar$`/`SVarCompare$`, or `IsPresent$`.
    pub(super) fn wave30_conditional_self_uncounterable(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        if p.take("ValidCard").as_deref() != Some("Card.Self")
            || p.take("ValidSA").as_deref() != Some("Spell")
            || p.take("Layer").as_deref() != Some("CantHappen")
        {
            return None;
        }
        if let Some(sec) = p.take("Secondary")
            && sec != "True"
        {
            return None;
        }
        let cond = self.wave30_stack_or_bf_condition(&mut p)?;
        if cond.is_empty() || !p.exhausted() {
            return None;
        }
        self.body.abilities.push(format!(
            "static_ability!(Filter::This, Modifier::AddKeyword(KeywordSet::UNCOUNTERABLE), \
             zone = ZoneRef::Stack{cond})"
        ));
        Some(())
    }

    fn wave30_stack_or_bf_condition(&mut self, p: &mut Params) -> Option<String> {
        if let Some(var) = p.take("CheckSVar") {
            let cmp = p.take("SVarCompare").unwrap_or_else(|| "GE1".to_string());
            let def = self
                .svars
                .get(var.trim())
                .map_or(var.trim(), String::as_str)
                .trim()
                .to_string();
            let clause = Self::wave30_stack_svar_condition(&def, &cmp)
                .or_else(|| self.svar_condition_clause(&var, &cmp))?;
            return Some(format!(", condition = Some({clause})"));
        }
        if p.has("IsPresent") {
            let cond = self.condition(p)?;
            if cond.is_empty() {
                return None;
            }
            return Some(cond);
        }
        Some(String::new())
    }

    fn wave30_stack_svar_condition(def: &str, cmp: &str) -> Option<String> {
        let def = def.trim();
        let cmp = cmp.trim();
        if def == "Count$xPaid" {
            if let Some(n) = cmp.strip_prefix("GE").and_then(|s| s.parse::<u32>().ok()) {
                return Some(format!("Condition::XAtLeast({n})"));
            }
            if let Some(n) = cmp.strip_prefix("GT").and_then(|s| s.parse::<u32>().ok()) {
                return Some(format!("Condition::XAtLeast({})", n.checked_add(1)?));
            }
        }
        if def == "Count$ValidHand Card.YouOwn" {
            if matches!(cmp, "EQ0" | "LE0" | "LT1") {
                return Some("Condition::HandSizeAtMost(0)".to_string());
            }
            if let Some(n) = cmp.strip_prefix("LE").and_then(|s| s.parse::<u8>().ok()) {
                return Some(format!("Condition::HandSizeAtMost({n})"));
            }
            if let Some(n) = cmp.strip_prefix("EQ").and_then(|s| s.parse::<u8>().ok()) {
                return Some(format!("Condition::HandSizeExactly({n})"));
            }
        }
        None
    }

    /// Lowers `K:ETBReplacement:Other:<svar>:Mandatory:<Zone>:<Affected>`
    /// (`Battlefield` or `Graveyard`) when `<svar>` is `DB$ PutCounter | ETB$ True | Defined$ ReplacedCard`
    /// into `Modifier::AdditionalCounterOnEntryByCount`.
    pub(super) fn wave30_etb_replacement_other_counters(&mut self, fields: &[&str]) -> Option<()> {
        if fields.len() != 5 || fields[0] != "Other" || fields[2] != "Mandatory" {
            return None;
        }
        let zone_arg = match fields[3] {
            "Battlefield" => "",
            "Graveyard" => ", zone = ZoneRef::Graveyard",
            _ => return None,
        };
        let svar = fields[1];
        let affected_raw = fields[4];
        let body = self.svars.get(svar)?.clone();
        self.wave30_emit_additional_etb_counters(affected_raw, &body, zone_arg)
    }

    fn wave30_emit_additional_etb_counters(
        &mut self,
        affected_raw: &str,
        body_spec: &str,
        extra_args: &str,
    ) -> Option<()> {
        let (api, mut body) = Params::parse(body_spec)?;
        if api != "PutCounter" {
            return None;
        }
        body.drop_prose();
        if body.take("ETB").as_deref() != Some("True")
            || body.take("Defined").as_deref() != Some("ReplacedCard")
        {
            return None;
        }
        let kind_raw = body.take("CounterType")?;
        let kind = counter_kind(kind_raw.trim())?;
        let num_raw = body.take("CounterNum").unwrap_or_else(|| "1".to_string());
        let body_cond = if let Some(var) = body.take("ConditionCheckSVar") {
            let cmp = body
                .take("ConditionSVarCompare")
                .unwrap_or_else(|| "GE1".to_string());
            Some(self.static_svar_condition(&var, &cmp)?)
        } else {
            None
        };
        if !body.exhausted() {
            return None;
        }
        if body_cond.is_some() && extra_args.contains(", condition = Some(") {
            return None;
        }
        let Some(pt_count) = self.wave30_etb_pt_count(num_raw.trim()) else {
            let cond = body_cond.map_or_default(|c| format!(", condition = Some({c})"));
            let extra = format!("{extra_args}{cond}");
            return self.lane_faults_counters_on_entry(affected_raw, &kind, num_raw.trim(), &extra);
        };
        let filter = self.filter_expr(affected_raw)?;
        let mut expr = Self::static_expr(
            &filter,
            &format!(
                "Modifier::AdditionalCounterOnEntryByCount {{ kind: {kind}, count: {pt_count} }}"
            ),
        );
        let cond_suffix = body_cond.map_or_default(|c| format!(", condition = Some({c})"));
        if (!extra_args.is_empty() || !cond_suffix.is_empty())
            && let Some(open) = expr.strip_suffix(')')
        {
            expr = format!("{open}{extra_args}{cond_suffix})");
        }
        self.body.abilities.push(expr);
        Some(())
    }

    fn wave30_etb_pt_count(&mut self, raw: &str) -> Option<String> {
        if let Ok(n) = raw.parse::<u16>() {
            return (n > 0).then(|| format!("PtCount::Fixed({n})"));
        }
        let def = if raw.starts_with("Count$") {
            raw.to_string()
        } else {
            self.svars.get(raw)?.trim().to_string()
        };
        if let Some(kind_raw) = def.strip_prefix("Count$CardCounters.") {
            let kind = counter_kind(kind_raw.trim())?;
            return Some(format!("PtCount::CountersOnThis({kind})"));
        }
        if let Some(valid) = def.strip_prefix("Count$Valid ") {
            if valid.contains('$') || valid.contains('/') {
                return None;
            }
            let (yours, cleaned) = Self::wave30_strip_you_ctrl_for_pt_count(valid.trim());
            let expr = self.filter_expr(&cleaned)?;
            let filter_ref = if simple_const_filter(&expr) {
                format!("&{expr}")
            } else {
                format!("&{}", self.body.filter_static("ETB_COUNT", &expr))
            };
            let ctor = if yours {
                "PtCount::YouControl"
            } else {
                "PtCount::OnBattlefield"
            };
            return Some(format!("{ctor}({filter_ref})"));
        }
        None
    }

    fn wave30_strip_you_ctrl_for_pt_count(valid: &str) -> (bool, String) {
        if valid.contains(',') {
            return (false, valid.to_string());
        }
        let Some((base, qual)) = valid.split_once('.') else {
            return (false, valid.to_string());
        };
        let mut yours = false;
        let mut rest = Vec::new();
        for atom in qual.split('+').map(str::trim).filter(|s| !s.is_empty()) {
            if atom == "YouCtrl" {
                yours = true;
            } else {
                rest.push(atom);
            }
        }
        if !yours {
            return (false, valid.to_string());
        }
        let cleaned = if rest.is_empty() {
            base.trim().to_string()
        } else {
            format!("{}.{}", base.trim(), rest.join("+"))
        };
        (true, cleaned)
    }

    /// Wave 30 replacement rules:
    /// - `R: Event$ Destroy | ActiveZones$ Battlefield | ValidCard$ Card.Self | Regeneration$ True`
    ///   with `ReplaceWith$` `DB$ Regeneration | Defined$ ReplacedCard|Self`
    ///   -> `Modifier::RegenerateInsteadOfDestroy`.
    /// - External `R: Event$ Moved | ActiveZones$ Battlefield | Destination$ Battlefield | ReplacementResult$ Updated`
    ///   with `ReplaceWith$` `DB$ PutCounter | ETB$ True | Defined$ ReplacedCard`
    ///   -> `Modifier::AdditionalCounterOnEntryByCount`.
    pub(super) fn wave30_replacement(&mut self, spec: &str) -> Option<()> {
        let (event, mut p) = Params::parse(spec)?;
        p.drop_prose();
        match event.as_str() {
            "Destroy" => {
                if !matches!(p.take("ActiveZones").as_deref(), None | Some("Battlefield"))
                    || p.take("ValidCard").as_deref() != Some("Card.Self")
                    || p.take("Regeneration").as_deref() != Some("True")
                {
                    return None;
                }
                let with = p.take("ReplaceWith")?;
                let cond = self.condition(&mut p)?;
                if !p.exhausted() {
                    return None;
                }
                let (api, mut body) = self.svars.get(&with).and_then(|s| Params::parse(s))?;
                body.drop_prose();
                if api != "Regeneration"
                    || !matches!(
                        body.take("Defined").as_deref(),
                        None | Some("Self" | "ReplacedCard")
                    )
                    || !body.exhausted()
                {
                    return None;
                }
                let mut expr =
                    Self::static_expr("Filter::This", "Modifier::RegenerateInsteadOfDestroy");
                if !cond.is_empty()
                    && let Some(open) = expr.strip_suffix(')')
                {
                    expr = format!("{open}{cond})");
                }
                self.body.abilities.push(expr);
                Some(())
            }
            "Moved" => {
                if p.take("ActiveZones").as_deref() != Some("Battlefield")
                    || p.take("Destination").as_deref() != Some("Battlefield")
                    || p.take("ReplacementResult").as_deref() != Some("Updated")
                {
                    return None;
                }
                let valid = p.take("ValidCard")?;
                if valid == "Card.Self" {
                    return None;
                }
                let with = p.take("ReplaceWith")?;
                let cond = self.condition(&mut p)?;
                if !p.exhausted() {
                    return None;
                }
                let body = self.svars.get(&with)?.clone();
                self.wave30_emit_additional_etb_counters(&valid, &body, &cond)
            }
            _ => None,
        }
    }

    /// Patches `condition: None` -> `condition: Some(<cond>)` on `AbilityDef::Replacement(...)`
    /// variants that carry an `Option<Condition>` field (used by `K:Class:...:AddReplacementEffect$`).
    pub(super) fn wave30_append_replacement_condition(expr: &str, cond: &str) -> Option<String> {
        let supported = [
            "AbilityDef::Replacement(ReplacementRule::SubstituteTokenCreation {",
            "AbilityDef::Replacement(ReplacementRule::AdditionalTokenCreation {",
            "AbilityDef::Replacement(ReplacementRule::ReplaceDrawWithDraws {",
            "AbilityDef::Replacement(ReplacementRule::ReplaceDrawWithDrawsThen {",
            "AbilityDef::Replacement(ReplacementRule::ReplaceDrawMaySearchToHand {",
            "AbilityDef::Replacement(ReplacementRule::ReplaceMultiDraw {",
        ];
        if !supported.iter().any(|prefix| expr.starts_with(prefix)) {
            return None;
        }
        let needle = "condition: None })";
        let prefix = expr.strip_suffix(needle)?;
        Some(format!("{prefix}condition: Some({cond}) }})"))
    }

    /// Battlefield-permanent `ValidCard$` fallback for `R: Event$ AddCounter`
    /// (`ReplacementRule::ModifyCounterPlacement`): accepts permanent type heads
    /// without an explicit `+inZoneBattlefield` qualifier when no non-battlefield
    /// zone qualifier is present.
    pub(super) fn wave30_counter_perm_alt(alt: &str) -> Option<String> {
        let alt = alt.trim();
        let (head, rest) = match alt.split_once('.') {
            Some((h, q)) => (h.trim(), Some(q.trim())),
            None => (alt, None),
        };
        if !matches!(
            head,
            "Creature"
                | "Artifact"
                | "Enchantment"
                | "Planeswalker"
                | "Land"
                | "Battle"
                | "Permanent"
        ) {
            return None;
        }
        if let Some(quals) = rest {
            for atom in quals.split('+').map(str::trim) {
                if atom.starts_with("inZone") && atom != "inZoneBattlefield" {
                    return None;
                }
            }
        }
        Some(alt.to_string())
    }

    /// Self-ETB `ChangesZone` `ManaSpent$` (intervening-if) or `ManaNotSpent$`
    /// (deferred resolution `Effect::IfCondition` wrapper).
    ///
    /// Returns `(intervening_if_clause, resolution_not_spent_color)`.
    pub(super) fn wave30_take_etb_mana_spent(
        mode: &str,
        trigger: &str,
        p: &mut Params,
    ) -> Option<(Option<String>, Option<&'static str>)> {
        if mode != "ChangesZone" || trigger != "Trigger::ETB" {
            return Some((None, None));
        }
        let spent = p.take("ManaSpent");
        let not_spent = p.take("ManaNotSpent");
        match (spent, not_spent) {
            (None, None) => Some((None, None)),
            (Some(raw), None) => {
                let color = single_mana_symbol(&raw)?;
                Some((
                    Some(format!(
                        "Condition::AmountAtLeast(Amount::ManaColorSpentToCast({color}), 1)"
                    )),
                    None,
                ))
            }
            (None, Some(raw)) => {
                let color = single_mana_symbol(&raw)?;
                Some((None, Some(color)))
            }
            (Some(_), Some(_)) => None,
        }
    }

    /// Extended `S: Mode$ Continuous` `CheckSVar$` conditions:
    /// - `PlayerCountOpponents$LowestCardsInHand` + `EQ0` -> `Condition::OpponentHasNoCardsInHand`
    /// - `Count$ThisTurnCast_Card.YouCtrl` -> `Amount::SpellsCastThisTurn(PlayerRel::You)`
    pub(super) fn wave30_static_svar_condition(raw: &str, cmp: &str) -> Option<String> {
        let raw = raw.trim();
        let cmp = cmp.trim();
        if raw == "PlayerCountOpponents$LowestCardsInHand" && matches!(cmp, "EQ0" | "LE0" | "LT1") {
            return Some("Condition::OpponentHasNoCardsInHand".to_string());
        }
        if raw == "Count$ThisTurnCast_Card.YouCtrl" {
            return Self::wave15_amount_cmp("Amount::SpellsCastThisTurn(PlayerRel::You)", cmp);
        }
        None
    }

    /// Static-context `condition_any` that also accepts source-relative
    /// battlefield `IsPresent$` clauses (`Other`, `EnchantedBy`, `EquippedBy`,
    /// `AttachedBy`) via `BattlefieldCount` / `AttachedMatches`.
    pub(super) fn wave30_static_condition_any(&mut self, p: &mut Params) -> Option<String> {
        let rel = match self.relative_battlefield_present_clause(p) {
            super::triggers::RelativePresent::Matched(c) => Some(c),
            super::triggers::RelativePresent::Denied => return None,
            super::triggers::RelativePresent::NotApplicable => None,
        };
        let base = self.condition_any(p)?;
        let base_clause = base
            .strip_prefix(", condition = Some(")
            .and_then(|s| s.strip_suffix(')'));
        Some(match (rel, base_clause) {
            (None, _) => base,
            (Some(r), None) => format!(", condition = Some({r})"),
            (Some(r), Some(b)) => format!(", condition = Some(Condition::All(&[{r}, {b}]))"),
        })
    }

    /// Lowers positive `EnchantedBy` / `EquippedBy` / `AttachedBy` `IsPresent$`
    /// clauses (`GE1` / `EQ1`) on activated abilities to `Condition::AttachedMatches`.
    pub(super) fn wave30_attached_present_clause(
        &mut self,
        valid: &str,
        compare: &str,
    ) -> Option<String> {
        if !matches!(compare, "GE1" | "EQ1") {
            return None;
        }
        let mut stripped_alts = Vec::new();
        for alt in valid.split(',').map(str::trim) {
            let (base, rest) = alt.split_once('.')?;
            let mut saw_attached = false;
            let mut kept = Vec::new();
            for atom in rest.split('+').map(str::trim).filter(|a| !a.is_empty()) {
                match atom {
                    "EnchantedBy" | "EquippedBy" | "AttachedBy" => saw_attached = true,
                    "Self" | "Other" | "StrictlyOther" | "blockedBySource" | "Attached"
                    | "!EnchantedBy" | "!EquippedBy" | "!AttachedBy" => return None,
                    other => kept.push(other),
                }
            }
            if !saw_attached {
                return None;
            }
            if kept.is_empty() {
                stripped_alts.push(base.to_string());
            } else {
                stripped_alts.push(format!("{base}.{}", kept.join("+")));
            }
        }
        let expr = self.filter_expr(&stripped_alts.join(","))?;
        let name = self.body.filter_static("CHECK", &expr);
        Some(format!("Condition::AttachedMatches(&{name})"))
    }

    /// Extended trigger `CheckSVar$` conditions (`ChangesZone` / `Phase` / etc.):
    /// - `PlayerCountOpponents$HighestValid <Filter>` compared `GT<Y>` against
    ///   `Y = Count$Valid <Filter>` (same filter) -> `Condition::OpponentControlsMore(&<filter>)`.
    pub(super) fn wave30_trigger_svar_condition(&mut self, var: &str, cmp: &str) -> Option<String> {
        let raw = self.svars.get(var.trim())?.trim().to_string();
        let opp_valid = raw
            .strip_prefix("PlayerCountOpponents$HighestValid ")?
            .trim();
        let rhs_var = cmp.trim().strip_prefix("GT")?;
        if rhs_var.is_empty() || rhs_var.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let mine_raw = self.svars.get(rhs_var.trim())?.trim();
        let mine_valid = mine_raw.strip_prefix("Count$Valid ")?.trim();
        if opp_valid != mine_valid {
            return None;
        }
        let (yours, cleaned) = Self::wave30_strip_you_ctrl_for_pt_count(mine_valid);
        if !yours {
            return None;
        }
        let filter_expr = self.filter_expr(&cleaned)?;
        let filter_ref = if simple_const_filter(&filter_expr) {
            format!("&{filter_expr}")
        } else {
            format!("&{}", self.body.filter_static("OPP_MORE", &filter_expr))
        };
        Some(format!("Condition::OpponentControlsMore({filter_ref})"))
    }

    /// Extended `static_pt_amount` for `Modifier::ModifyPTByAmount`:
    /// - `Count$CardCounters.<K>` -> `Amount::CountersOnSource(<kind>)`
    /// - `Count$Valid<Zone> <Filter>$CardTypes` -> `Amount::DistinctCardTypesInZone`
    /// - `SVar$X/Plus.Y` / `SVar$X/Times.N` / `SVar$X/Twice`
    pub(super) fn wave30_static_pt_amount(&mut self, raw: &str) -> Option<String> {
        self.wave30_static_pt_amount_inner(raw, 0)
    }

    fn wave30_static_pt_amount_inner(&mut self, raw: &str, depth: u8) -> Option<String> {
        if depth >= 4 {
            return None;
        }
        let trimmed = raw.trim();
        if let Some(kind_raw) = trimmed.strip_prefix("Count$CardCounters.") {
            let kind = counter_kind(kind_raw.trim())?;
            return Some(format!("Amount::CountersOnSource({kind})"));
        }
        if let Some(rest) = trimmed.strip_prefix("Count$ValidGraveyard ")
            && let Some((raw_valid, suffix)) = rest.split_once('$')
            && suffix.trim() == "CardTypes"
        {
            return self.wave30_graveyard_card_types_amount(raw_valid.trim());
        }
        if let Some((lhs_raw, rhs_raw)) = trimmed.split_once("/Plus.") {
            let left = self.wave30_pt_atom_amount(lhs_raw.trim(), depth + 1)?;
            let right = self.wave30_pt_atom_amount(rhs_raw.trim(), depth + 1)?;
            return Some(format!("Amount::Sum {{ left: &{left}, right: &{right} }}"));
        }
        if let Some(base_raw) = trimmed.strip_suffix("/Twice") {
            let base = self.wave30_pt_atom_amount(base_raw.trim(), depth + 1)?;
            return Some(format!("Amount::Times {{ base: &{base}, factor: 2 }}"));
        }
        if let Some((base_raw, factor_raw)) = trimmed.rsplit_once("/Times.") {
            let factor: u32 = factor_raw.trim().parse().ok()?;
            let base = self.wave30_pt_atom_amount(base_raw.trim(), depth + 1)?;
            return Some(format!(
                "Amount::Times {{ base: &{base}, factor: {factor} }}"
            ));
        }
        None
    }

    fn wave30_pt_atom_amount(&mut self, raw: &str, depth: u8) -> Option<String> {
        if let Ok(n) = raw.parse::<u32>() {
            return Some(format!("Amount::Fixed({n})"));
        }
        let var = raw.strip_prefix("SVar$").unwrap_or(raw).trim();
        if let Some(body) = self.svars.get(var).cloned() {
            return self
                .wave30_static_pt_amount_inner(&body, depth + 1)
                .or_else(|| self.static_count_expr_ext(&body));
        }
        self.wave30_static_pt_amount_inner(raw, depth + 1)
            .or_else(|| self.static_count_expr_ext(raw))
    }

    /// Handles `S: Mode$ CantBeCast | ValidCard$ Card.Self | EffectZone$ All` on
    /// non-permanent spell faces (Instants/Sorceries): records the negated
    /// casting condition to be merged onto the face's `spell!(...)` ability.
    pub(super) fn wave30_cant_be_cast_self_spell(&mut self, mut p: Params) -> Option<()> {
        p.take("ValidCard");
        p.take("EffectZone");
        if !matches!(p.take("Secondary").as_deref(), None | Some("True")) {
            return None;
        }
        if !matches!(p.take("Caster").as_deref(), None | Some("You" | "Player")) {
            return None;
        }
        let forbidden_raw = self.condition_any(&mut p)?;
        if forbidden_raw.is_empty() || !p.exhausted() {
            return None;
        }
        let forbidden = forbidden_raw
            .strip_prefix(", condition = Some(")?
            .strip_suffix(')')?;
        let allowed = negate_cond(forbidden);
        self.extra_spell_conditions.push(allowed);
        Some(())
    }

    /// Merges any recorded `extra_spell_conditions` (from spell-face self
    /// `CantBeCast` statics) onto the face's single `spell!(...)` ability.
    pub(super) fn wave30_apply_extra_spell_conditions(&mut self) -> Option<()> {
        if self.extra_spell_conditions.is_empty() {
            return Some(());
        }
        let spell_indices: Vec<usize> = self
            .body
            .abilities
            .iter()
            .enumerate()
            .filter_map(|(i, a)| a.starts_with("spell!(").then_some(i))
            .collect();
        if spell_indices.len() != 1 {
            return self.deny("static ability `S: Mode$ CantBeCast`".to_string());
        }
        let idx = spell_indices[0];
        let extra = std::mem::take(&mut self.extra_spell_conditions);
        let expr = &mut self.body.abilities[idx];
        let Some(open) = expr.strip_suffix(')') else {
            return self.deny("static ability `S: Mode$ CantBeCast`".to_string());
        };
        if let Some(pos) = open.rfind(", condition = Some(")
            && let Some(existing) = open[pos + ", condition = Some(".len()..].strip_suffix(')')
        {
            let mut all = vec![existing.to_string()];
            all.extend(extra);
            *expr = format!(
                "{}, condition = Some(Condition::All(&[{}])))",
                &open[..pos],
                all.join(", ")
            );
        } else {
            let cond = if extra.len() == 1 {
                extra[0].clone()
            } else {
                format!("Condition::All(&[{}])", extra.join(", "))
            };
            *expr = format!("{open}, condition = Some({cond}))");
        }
        Some(())
    }
}
