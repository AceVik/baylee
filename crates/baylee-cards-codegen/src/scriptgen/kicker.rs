//! Reading kicker branches, kicked-only targets, and kicked target replacements.

use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// Whether a line happens only if this spell was kicked, in any of the
    /// reference's spellings: `Condition$ Kicked` (or a dual kicker's
    /// `Kicked 1`), a `ConditionCheckSVar$` over `Count$Kicked…` or
    /// `Count$TimesKicked…` compared other than `EQ0`, or
    /// `ConditionDefined$ Self | ConditionPresent$ Card.kicked`.
    ///
    /// Only the kicked side: a line that happens only when the spell was not
    /// kicked keeps its target, which the kicked half then reads as "that
    /// permanent" (Rona's Vortex), and a condition on another object's being
    /// kicked (Ertai's Trickery's "if it was kicked", on its target) is no
    /// gate on this spell at all.
    pub(super) fn line_is_gated_on_kicking(&self, p: &Params) -> bool {
        if p.peek("Condition")
            .is_some_and(|cond| cond == "Kicked" || cond.starts_with("Kicked "))
        {
            return true;
        }
        if let Some(var) = p.peek("ConditionCheckSVar")
            && let Some(def) = self.svars.get(var.trim()).map(|s| s.trim())
            && (def.starts_with("Count$Kicked") || def.starts_with("Count$TimesKicked"))
        {
            return !matches!(
                p.peek("ConditionSVarCompare").map(str::trim),
                Some("EQ0" | "LT1" | "LE0")
            );
        }
        p.peek("ConditionDefined") == Some("Self")
            && p.peek("ConditionPresent").is_some_and(|present| {
                present.split(['.', '+']).any(|atom| {
                    let a = atom.trim();
                    a == "kicked" || a.starts_with("kicked ")
                })
            })
    }

    /// Two consecutive lines of the same API whose `TargetMin$`/`TargetMax$`
    /// exchange zero and one with kicker or gift and whose remaining
    /// rules agree. Kicker selects a separate requirement (CR 702.33g).
    /// Gift selects one of two object filters (CR 702.174a).
    ///
    /// Returns `Some(child_sub)` when matched (having consumed `ValidTgts$`,
    /// `TargetMin$`, `TargetMax$`, `TgtZone$`, and `SubAbility$` on both lines,
    /// and having populated `chain.target` and `self.body.kicked_targets`).
    /// Returns `None` without modifying `p` when the shape does not apply.
    /// The inner option is the second line's own `SubAbility$`, which the
    /// chain continues with when there is one: two different absences.
    #[allow(clippy::option_option)]
    pub(super) fn try_kicked_target_replacement(
        &mut self,
        api: &str,
        p: &mut Params,
        chain: &mut Chain,
    ) -> Option<Option<String>> {
        let gift = self.body.gift.is_some() && !self.has_single_kicker;
        if !self.on_a_spell
            || !(self.has_single_kicker || gift)
            || chain.target.is_some()
            || self.body.kicked_targets.is_some()
        {
            return None;
        }
        let valid1 = p.peek("ValidTgts")?.to_string();
        let min1 = p.peek("TargetMin")?;
        let max1 = p.peek("TargetMax")?;
        let counts = |var: &str| {
            if gift {
                let (yes, no) = self
                    .svars
                    .get(var)?
                    .strip_prefix("Count$PromisedGift.")?
                    .split_once('.')?;
                Some((yes.parse().ok()?, no.parse().ok()?))
            } else {
                self.kicked_pair(var)
            }
        };
        if min1 != max1 || counts(min1) != Some((0, 1)) {
            return None;
        }
        let sub_name = p.peek("SubAbility")?.to_string();
        let child_body = self.svars.get(&sub_name)?.clone();
        let (child_api, mut cp) = Params::parse(&child_body)?;
        if child_api != api {
            return None;
        }
        cp.drop_prose();
        let valid2 = cp.peek("ValidTgts")?.to_string();
        let min2 = cp.peek("TargetMin")?;
        let max2 = cp.peek("TargetMax")?;
        if min2 != max2 || counts(min2) != Some((1, 0)) {
            return None;
        }
        for forbidden in [
            "UnlessCost",
            "ReplaceDyingDefined",
            "AtEOT",
            "TargetUnique",
            "TargetsWithDefinedController",
            "DividedAsYouChoose",
        ] {
            if p.has(forbidden) || cp.has(forbidden) {
                return None;
            }
        }
        if let Some(cond) = cp.peek("Condition")
            && (gift || cond != "Kicked")
        {
            return None;
        }
        if !Self::same_instruction_without_targets(p, &cp) {
            return None;
        }
        let mut p_spec1 = p.clone();
        p_spec1.take("ValidTgts");
        let spec1 = self.resolve_target_spec(api, &mut p_spec1, &valid1, chain, None)?;
        let mut cp_spec2 = cp.clone();
        cp_spec2.take("ValidTgts");
        let spec2 = self.resolve_target_spec(api, &mut cp_spec2, &valid2, chain, None)?;
        if !Self::same_target_domain(&spec1, &spec2) {
            return None;
        }
        if gift {
            let ordinary = spec1
                .strip_prefix("TargetSpec::Object(")?
                .strip_suffix(')')?;
            let promised = spec2
                .strip_prefix("TargetSpec::Object(")?
                .strip_suffix(')')?;
            let filter = self.body.filter_static(
                "GIFT",
                &format!("Filter::ByGift {{ ordinary: {ordinary}, promised: {promised} }}"),
            );
            chain.target = Some(format!("TargetSpec::Object(&{filter})"));
        } else {
            chain.target = Some(spec1);
            self.body.kicked_targets = Some(format!("Some(TargetReq::one({spec2}))"));
        }
        p.claim_label("ValidTgtsDesc", "ValidTgts");
        for key in [
            "ValidTgts",
            "TargetMin",
            "TargetMax",
            "SubAbility",
            "TgtZone",
        ] {
            p.take(key);
        }
        Some(cp.take("SubAbility"))
    }

    /// The two instructions must differ only in targeting and the optional
    /// kicker guard. Compare normalized copies before consuming either line.
    fn same_instruction_without_targets(first: &Params, second: &Params) -> bool {
        let mut left = first.clone();
        let mut right = second.clone();
        if right.peek("Condition") == Some("Kicked") {
            right.take("Condition");
            right.take("ConditionDescription");
        }
        for line in [&mut left, &mut right] {
            for key in [
                "ValidTgts",
                "ValidTgtsDesc",
                "TargetMin",
                "TargetMax",
                "SubAbility",
            ] {
                line.take(key);
            }
            line.entries.sort();
        }
        left.entries == right.entries
    }

    fn same_target_domain(a: &str, b: &str) -> bool {
        let kind = |s: &str| {
            if s.starts_with("TargetSpec::Object(") {
                Some(0u8)
            } else if s.starts_with("TargetSpec::Spell(") {
                Some(1)
            } else if s.starts_with("TargetSpec::CardInGraveyard(") {
                Some(2)
            } else if matches!(s, "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent") {
                Some(3)
            } else {
                None
            }
        };
        kind(a).is_some() && kind(a) == kind(b)
    }

    /// A terminal `Condition$ Kicked` sub-ability that introduces the spell's
    /// only target (unkicked the spell targets nothing; kicked it chooses one
    /// target via `FaceDef::kicked_targets`).
    ///
    /// Returns `Some(effect_target)` when matched (having consumed `ValidTgts$`
    /// and any matching `Count$Kicked.1.0` `TargetMin$`/`TargetMax$`, and set
    /// `self.body.kicked_targets` while leaving `chain.target == None`).
    pub(super) fn try_kicked_only_target(
        &mut self,
        api: &str,
        p: &mut Params,
        chain: &Chain,
    ) -> Option<String> {
        if !self.on_a_spell
            || !self.has_single_kicker
            || chain.target.is_some()
            || self.body.kicked_targets.is_some()
            || p.peek("Condition") != Some("Kicked")
            || p.has("SubAbility")
            || p.has("TargetUnique")
            || p.has("DividedAsYouChoose")
        {
            return None;
        }
        let valid = p.peek("ValidTgts")?.to_string();
        match (p.peek("TargetMin"), p.peek("TargetMax")) {
            (None, None) => {}
            (Some(min), Some(max)) if min == max && self.kicked_pair(min) == Some((1, 0)) => {}
            _ => return None,
        }
        p.claim_label("ValidTgtsDesc", "ValidTgts");
        p.take("ValidTgts");
        p.take("TargetMin");
        p.take("TargetMax");
        let spec = self.resolve_target_spec(api, p, &valid, chain, None)?;
        let effect_target = Self::effect_target_of(&spec);
        self.body.kicked_targets = Some(format!("Some(TargetReq::one({spec}))"));
        Some(effect_target)
    }

    /// Single-line kicked target count changes on `A:SP$` (`FaceDef::kicked_targets`),
    /// and explicit refusal for target counts growing with `Count$TimesKicked`.
    ///
    /// Returns `Some(true)` if `TargetMin$`/`TargetMax$` were consumed as a
    /// kicked target count, `Some(false)` if not a kicked count (caller checks
    /// ordinary target count rules), or `None` if explicitly refused.
    fn times_kicked_plus_base(&self, var: &str) -> Option<u8> {
        let def = self.svars.get(var.trim())?.trim();
        if def == "Count$TimesKicked" {
            return Some(0);
        }
        let plus = def.strip_prefix("Count$TimesKicked/Plus.")?;
        plus.parse::<u8>().ok()
    }

    pub(super) fn try_kicked_target_count(
        &mut self,
        api: &str,
        p: &mut Params,
        valid: &str,
        spec: &str,
        chain: &mut Chain,
    ) -> Option<bool> {
        // Target counts scaling with `Count$TimesKicked` (Comet Storm,
        // Strength of the Tajuru, Zethi, Marshal's Anthem, Voyager Drake,
        // Batroc the Leaper).
        let mentions_times_kicked = ["TargetMin", "TargetMax"].iter().find_map(|key| {
            let var = p.peek(key)?;
            let def = self.svars.get(var.trim())?.trim();
            def.starts_with("Count$TimesKicked").then_some(def)
        });
        if let Some(def) = mentions_times_kicked {
            let multi_target_safe_kicks = !p.has("DividedAsYouChoose")
                && (matches!(api, "Pump" | "Destroy" | "PutCounter")
                    || (api == "DealDamage" && !p.has("DamageSource") && !p.has("ExcessSVar"))
                    || (api == "ChangeZone"
                        && matches!(
                            (p.peek("Origin"), p.peek("Destination")),
                            (Some("Graveyard" | "Battlefield"), Some("Hand" | "Exile"))
                                | (Some("Graveyard"), Some("Battlefield"))
                        )));
            if multi_target_safe_kicks
                && let (Some(min_var), Some(max_var)) = (p.peek("TargetMin"), p.peek("TargetMax"))
            {
                if min_var == max_var
                    && let Some(base) = self.times_kicked_plus_base(min_var)
                {
                    p.take("TargetMin");
                    p.take("TargetMax");
                    chain.target_times_kicked_plus = Some(base);
                    return Some(true);
                }
                if min_var == "0" && self.times_kicked_plus_base(max_var) == Some(0) {
                    p.take("TargetMin");
                    p.take("TargetMax");
                    chain.target_up_to_times_kicked = true;
                    return Some(true);
                }
            }
            return self.deny(format!("a target count of `{def}`"));
        }
        if !self.on_a_spell
            || !self.has_single_kicker
            || self.body.kicked_targets.is_some()
            || p.has("DividedAsYouChoose")
            || p.has("SubAbility")
        {
            return Some(false);
        }
        // Only effects whose resolver iterates every target in `res.targets`
        // (verified in `baylee-engine/src/resolve/{zones,counters}.rs`).
        let multi_target_safe = matches!(api, "Pump" | "Destroy")
            || (api == "DealDamage" && !p.has("DamageSource") && !p.has("ExcessSVar"))
            || (api == "Effect" && p.peek("RememberObjects") == Some("Targeted"))
            || (api == "ChangeZone"
                && matches!(
                    (p.peek("Origin"), p.peek("Destination")),
                    (Some("Graveyard" | "Battlefield"), Some("Hand"))
                        | (Some("Battlefield"), Some("Exile"))
                ));
        if !multi_target_safe {
            return Some(false);
        }
        let (Some(min_var), Some(max_var)) = (p.peek("TargetMin"), p.peek("TargetMax")) else {
            return Some(false);
        };
        // Shape 2a: `TargetMin$ X | TargetMax$ X` where `X = Count$Kicked.<k>.1` (k >= 2).
        if min_var == max_var
            && let Some((k, 1)) = self.kicked_pair(min_var)
            && k >= 2
            && let Ok(k) = u8::try_from(k)
        {
            p.take("TargetMin");
            p.take("TargetMax");
            self.body.kicked_targets = Some(format!("Some(TargetReq::exactly({spec}, {k}))"));
            return Some(true);
        }
        // Shape 2b: `TargetMin$ X | TargetMax$ Y` where `X = Count$Kicked.0.1`,
        // `Y = Count$Kicked.<Z>.1`, and `Z = Count$Valid <same valid>`.
        if self.kicked_pair(min_var) == Some((0, 1))
            && let Some(y_def) = self.svars.get(max_var.trim()).map(|s| s.trim())
            && let Some(rest) = y_def.strip_prefix("Count$Kicked.")
            && let Some((z_var, "1")) = rest.split_once('.')
            && let Some(z_def) = self.svars.get(z_var.trim()).map(|s| s.trim())
            && z_def.strip_prefix("Count$Valid ") == Some(valid)
        {
            p.take("TargetMin");
            p.take("TargetMax");
            self.body.kicked_targets = Some(format!("Some(TargetReq::up_to({spec}, u8::MAX))"));
            return Some(true);
        }
        Some(false)
    }

    /// Evaluates a line whose numeric parameter references a
    /// `Count$Kicked.<A>.<B>` `SVar` under both kicked (`Some(true)`) and
    /// unkicked (`Some(false)`) branches, wrapping the pair in
    /// `Effect::IfKicked { then, otherwise }`.
    ///
    /// Returns `Ok(Some(effects))` when split, `Ok(None)` when this line does
    /// not carry a splittable `Count$Kicked.<A>.<B>` parameter, and `Err(())`
    /// when a split was attempted and refused (with reason recorded).
    pub(super) fn try_split_kicked_amount(
        &mut self,
        api: &str,
        p: &mut Params,
        has_subability: bool,
        target: Option<&str>,
        targets_here: bool,
        targets_a_player: bool,
    ) -> Result<Option<Vec<String>>, ()> {
        if !self.can_check_kicked()
            || self.kicked_branch.is_some()
            || p.has("Condition")
            || p.has("ConditionCheckSVar")
            || p.has("ConditionPresent")
            || p.has("ConditionDefined")
        {
            return Ok(None);
        }
        let has_kicked_pair = p.entries.iter().any(|(_, value)| {
            self.kicked_pair(value.trim().trim_start_matches(['+', '-']))
                .is_some()
        });
        if !has_kicked_pair {
            return Ok(None);
        }
        let instead_damage = api == "DealDamage" && has_subability;
        let mut p_then = p.clone();
        self.kicked_branch = Some(true);
        self.kicked_branch_used.set(false);
        let then_raw = self.effect_of(api, &mut p_then, target, targets_here, targets_a_player);
        let used_then = self.kicked_branch_used.get();

        let mut p_else = p.clone();
        self.kicked_branch = Some(false);
        self.kicked_branch_used.set(false);
        let else_raw = self.effect_of(api, &mut p_else, target, targets_here, targets_a_player);
        let used_else = self.kicked_branch_used.get();
        self.kicked_branch = None;

        if !used_then && !used_else {
            return Ok(None);
        }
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
        // A 0/0 empty-keyword `PumpTarget` from a `Count$Kicked.<N>.0` arm is
        // a no-op; drop it so the branch emits `otherwise: &[]` (or `then: &[]`).
        let is_noop_pump = |list: &[String]| {
            matches!(
                list,
                [one] if one.starts_with("Effect::PumpTarget { power: Amount::Fixed(0), toughness: Amount::Fixed(0), keywords: KeywordSet::EMPTY,")
            )
        };
        if is_noop_pump(&else_effects) && !then_effects.is_empty() {
            else_effects.clear();
        } else if is_noop_pump(&then_effects) && !else_effects.is_empty() {
            then_effects.clear();
        }
        // "Instead" damage spells put zero in the replaced branch and the
        // actual instruction in a conditional subability. Zero damage has no
        // effect (CR 120.4), so retain the subability without the empty arm.
        // Without that subability, keep the existing conservative refusal.
        let is_noop_damage =
            |effect: &String| effect.starts_with("Effect::DealDamage { amount: Amount::Fixed(0),");
        if then_effects.iter().any(&is_noop_damage) || else_effects.iter().any(&is_noop_damage) {
            if !instead_damage {
                self.note(format!("unreadable value in `{api}`"));
                return Err(());
            }
            then_effects.retain(|effect| !is_noop_damage(effect));
            else_effects.retain(|effect| !is_noop_damage(effect));
        }
        if then_effects.is_empty() && else_effects.is_empty() {
            self.note(format!("unreadable value in `{api}`"));
            return Err(());
        }
        p.entries.clear();
        Ok(Some(vec![format!(
            "Effect::IfKicked {{ then: &[{}], otherwise: &[{}] }}",
            then_effects.join(", "),
            else_effects.join(", ")
        )]))
    }

    /// Reads kicker-related line conditions inside `wrap_line_condition`:
    /// - `Condition$ Kicked`
    /// - `ConditionCheckSVar$ <var> | ConditionSVarCompare$ <cmp>` where
    ///   `<var>` is `Count$Kicked.1.0` or `Count$TimesKicked`
    /// - `ConditionDefined$ Self | ConditionPresent$ Card.kicked` / `Card.!kicked`
    /// - `ConditionDefined$ Targeted | ConditionPresent$ Spell.kicked`
    ///
    /// Returns `Ok(Some(wrapped))` when handled, `Ok(None)` when the line's
    /// condition is not a kicker condition, and `Err(())` when a kicker
    /// condition was met and refused (with reason recorded).
    pub(super) fn wrap_kicked_condition(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        effects: &[String],
    ) -> Result<Option<Vec<String>>, ()> {
        // 1. `ConditionDefined$ Self | ConditionPresent$ Card.kicked` / `Card.!kicked`
        //    and dual-kicker `Card.kicked <1|2>` / `Card.!kicked <1|2>`.
        // Handled BEFORE `present_clause` so ETB triggers read `res.on_stack`
        // via `Effect::IfKicked` / `Condition::KickedWith` instead of `Condition::SourceMatches`.
        if p.peek("ConditionDefined") == Some("Self")
            && matches!(p.peek("ConditionCompare"), None | Some("GE1"))
            && let Some(present) = p.peek("ConditionPresent").map(str::to_string)
        {
            if matches!(present.as_str(), "Card.kicked" | "Card.!kicked") {
                if !self.can_check_kicked() {
                    self.note(
                        "kicked condition on `Self` outside a spell or self-ETB trigger".into(),
                    );
                    return Err(());
                }
                let kicked = present == "Card.kicked";
                p.take("ConditionDefined");
                p.take("ConditionPresent");
                p.take("ConditionCompare");
                p.take("ConditionDescription");
                return self.finish_if_kicked(api, p, effects, kicked);
            }
            if let Some((slot, kicked)) = present
                .strip_prefix("Card.kicked ")
                .map(|s| (s, true))
                .or_else(|| present.strip_prefix("Card.!kicked ").map(|s| (s, false)))
                && let Some(idx) = self.dual_kicker_index(slot)
            {
                if !self.can_check_kicked() {
                    self.note(
                        "kicked condition on `Self` outside a spell or self-ETB trigger".into(),
                    );
                    return Err(());
                }
                p.take("ConditionDefined");
                p.take("ConditionPresent");
                p.take("ConditionCompare");
                p.take("ConditionDescription");
                return self.finish_if_kicked_with(api, p, effects, idx, kicked);
            }
        }

        // 2. `ConditionDefined$ Targeted | ConditionPresent$ Spell.kicked`
        // ("Counter target spell if it was kicked.")
        if p.peek("ConditionDefined") == Some("Targeted")
            && p.peek("ConditionPresent") == Some("Spell.kicked")
            && matches!(p.peek("ConditionCompare"), None | Some("GE1"))
            && target.is_some_and(|t| t.starts_with("TargetSpec::Spell("))
        {
            p.take("ConditionDefined");
            p.take("ConditionPresent");
            p.take("ConditionCompare");
            p.take("ConditionDescription");
            if let Some(key) = p.first_key() {
                self.note(format!("unclaimed parameter `{api}.{key}`"));
                return Err(());
            }
            return Ok(Some(vec![format!(
                "Effect::IfTargetMatches {{ filter: &Filter::Kicked, then: &[{}] }}",
                effects.join(", ")
            )]));
        }

        if p.has("ConditionPresent") {
            return Ok(None);
        }

        // 3. `Condition$ Kicked` (single kicker) and `Condition$ Kicked <1|2>`
        //    (dual kicker, CR 702.33a–b, remapped to Oracle order).
        if let Some(cond) = p.peek("Condition") {
            if cond == "Kicked" {
                if !self.can_check_kicked() {
                    self.note("`Condition$ Kicked` outside a spell or self-ETB trigger".into());
                    return Err(());
                }
                p.take("Condition");
                p.take("ConditionDescription");
                return self.finish_if_kicked(api, p, effects, true);
            }
            if let Some(slot) = cond.strip_prefix("Kicked ") {
                if let Some(idx) = self.dual_kicker_index(slot) {
                    if !self.can_check_kicked() {
                        self.note("`Condition$ Kicked` outside a spell or self-ETB trigger".into());
                        return Err(());
                    }
                    p.take("Condition");
                    p.take("ConditionDescription");
                    if let Some(key) = p.first_key() {
                        self.note(format!("unclaimed parameter `{api}.{key}`"));
                        return Err(());
                    }
                    let body = effects.join(", ");
                    return Ok(Some(vec![format!(
                        "Effect::IfCondition {{ condition: Condition::KickedWith({idx}), then: &[{body}], otherwise: &[] }}"
                    )]));
                }
                self.note("a dual-kicker `Condition$`".into());
                return Err(());
            }
        }

        // 4. `ConditionCheckSVar$ <var> | ConditionSVarCompare$ <cmp>` over
        //    `Count$Kicked.1.0`, `Count$Kicked.0.1`, `Count$Kicked1.1.0`,
        //    `Count$Kicked2.1.0`, or `Count$TimesKicked`.
        self.wrap_kicked_svar_condition(api, p, effects)
    }

    fn wrap_kicked_svar_condition(
        &self,
        api: &str,
        p: &mut Params,
        effects: &[String],
    ) -> Result<Option<Vec<String>>, ()> {
        let (Some(var), Some(cmp)) = (
            p.peek("ConditionCheckSVar").map(str::to_string),
            p.peek("ConditionSVarCompare").map(str::to_string),
        ) else {
            return Ok(None);
        };
        let Some(def) = self.svars.get(var.trim()).map(|s| s.trim()) else {
            return Ok(None);
        };
        if matches!(
            def,
            "Count$Kicked.1.0" | "Count$Kicked.0.1" | "Count$TimesKicked"
        ) {
            if !self.can_check_kicked() {
                self.note("kicked condition outside a spell or self-ETB trigger".into());
                return Err(());
            }
            let raw_holds = match cmp.trim() {
                "EQ0" | "LT1" | "LE0" => false,
                "GE1" | "GT0" | "NE0" => true,
                "EQ1" if self.has_single_kicker || def != "Count$TimesKicked" => true,
                other => {
                    self.note(format!("kicked comparison `{def}` `{other}`"));
                    return Err(());
                }
            };
            let kicked = if def == "Count$Kicked.0.1" {
                !raw_holds
            } else {
                raw_holds
            };
            p.take("ConditionCheckSVar");
            p.take("ConditionSVarCompare");
            p.take("ConditionDescription");
            return self.finish_if_kicked(api, p, effects, kicked);
        }
        if let Some(slot) = match def {
            "Count$Kicked1.1.0" => Some("1"),
            "Count$Kicked2.1.0" => Some("2"),
            _ => None,
        } && let Some(idx) = self.dual_kicker_index(slot)
        {
            if !self.can_check_kicked() {
                self.note("kicked condition outside a spell or self-ETB trigger".into());
                return Err(());
            }
            let kicked = match cmp.trim() {
                "EQ0" | "LT1" | "LE0" => false,
                "GE1" | "EQ1" | "GT0" | "NE0" => true,
                other => {
                    self.note(format!("kicked comparison `{def}` `{other}`"));
                    return Err(());
                }
            };
            p.take("ConditionCheckSVar");
            p.take("ConditionSVarCompare");
            p.take("ConditionDescription");
            return self.finish_if_kicked_with(api, p, effects, idx, kicked);
        }
        Ok(None)
    }

    /// Whether a line is gated on a non-kicker `FaceDef::optional_cost`
    /// condition (`Condition$ OptionalCost`, `ConditionDefined$ Collected`,
    /// `Count$OptionalGenericCostPaid`, etc.).
    pub(super) fn line_is_gated_on_optional_cost(&self, p: &Params) -> bool {
        if matches!(
            p.peek("Condition"),
            Some("OptionalCost" | "OptionalCostPaid" | "EvidenceCollected" | "Beheld")
        ) {
            return true;
        }
        if matches!(
            p.peek("ConditionDefined"),
            Some("Collected" | "CastSA>Collected")
        ) && p.peek("ConditionPresent") == Some("Card")
        {
            return true;
        }
        if let Some(var) = p.peek("ConditionCheckSVar") {
            let def = self
                .svars
                .get(var.trim())
                .map_or(var.trim(), String::as_str)
                .trim();
            if def.starts_with("Count$OptionalGenericCostPaid")
                || def.starts_with("CastSA>Count$OptionalGenericCostPaid")
                || def.starts_with("Count$Presence_")
                || matches!(def, "Collected$Amount" | "CastSA>Collected$Amount")
            {
                return true;
            }
        }
        false
    }

    /// Reads non-kicker optional-cost line conditions inside `wrap_line_condition`:
    /// - `Condition$ OptionalCost` (`ConditionOptionalPaid$ True | False`)
    /// - `Condition$ OptionalCostPaid` / `EvidenceCollected` / `Beheld`
    /// - `ConditionDefined$ Collected | CastSA>Collected | ConditionPresent$ Card`
    /// - `ConditionCheckSVar$` over `Count$OptionalGenericCostPaid.1.0`,
    ///   `CastSA>Count$OptionalGenericCostPaid.1.0`, `Collected$Amount`, or
    ///   `CastSA>Collected$Amount`
    pub(super) fn wrap_optional_cost_condition(
        &mut self,
        api: &str,
        p: &mut Params,
        effects: &[String],
    ) -> Result<Option<Vec<String>>, ()> {
        let has_collect_evidence = self
            .body
            .optional_cost
            .as_deref()
            .is_some_and(|c| c.contains("CollectEvidence("));
        let has_behold = self
            .body
            .optional_cost
            .as_deref()
            .is_some_and(|c| c.contains("Behold("));

        // 1. `ConditionDefined$ Collected | CastSA>Collected | ConditionPresent$ Card`
        if matches!(
            p.peek("ConditionDefined"),
            Some("Collected" | "CastSA>Collected")
        ) && p.peek("ConditionPresent") == Some("Card")
            && !p.has("ConditionZone")
            && !p.has("PresentZone")
            && !p.has("PresentPlayer")
        {
            if !self.can_check_optional_cost() || !has_collect_evidence {
                self.note(
                    "collected-evidence condition without `CollectEvidence` optional cost".into(),
                );
                return Err(());
            }
            let paid = match p.peek("ConditionCompare").map(str::trim) {
                None | Some("GE1" | "GT0" | "NE0") => true,
                Some("EQ0" | "LE0" | "LT1") => false,
                Some(other) => {
                    self.note(format!("collected-evidence comparison `{other}`"));
                    return Err(());
                }
            };
            p.take("ConditionDefined");
            p.take("ConditionPresent");
            p.take("ConditionCompare");
            p.take("ConditionDescription");
            return self.finish_if_optional_cost(api, p, effects, paid);
        }

        if p.has("ConditionPresent") {
            return Ok(None);
        }

        // 2. `Condition$ OptionalCost | OptionalCostPaid | EvidenceCollected | Beheld`
        if let Some(cond) = p.peek("Condition").map(str::trim)
            && matches!(
                cond,
                "OptionalCost" | "OptionalCostPaid" | "EvidenceCollected" | "Beheld"
            )
        {
            if !self.can_check_optional_cost() {
                self.note(format!(
                    "`Condition$ {cond}` without `FaceDef::optional_cost`"
                ));
                return Err(());
            }
            if cond == "EvidenceCollected" && !has_collect_evidence {
                self.note("`Condition$ EvidenceCollected` without `CollectEvidence` cost".into());
                return Err(());
            }
            if cond == "Beheld" && !has_behold {
                self.note("`Condition$ Beheld` without `Behold` cost".into());
                return Err(());
            }
            let paid = match p.peek("ConditionOptionalPaid").map(str::trim) {
                None | Some("True") => true,
                Some("False") => false,
                Some(other) => {
                    self.note(format!("`ConditionOptionalPaid$ {other}`"));
                    return Err(());
                }
            };
            p.take("Condition");
            p.take("ConditionOptionalPaid");
            p.take("ConditionDescription");
            return self.finish_if_optional_cost(api, p, effects, paid);
        }

        // 3. `ConditionCheckSVar$` over `OptionalGenericCostPaid` or `Collected$Amount`
        self.wrap_optional_cost_svar_condition(api, p, effects, has_collect_evidence)
    }

    fn wrap_optional_cost_svar_condition(
        &self,
        api: &str,
        p: &mut Params,
        effects: &[String],
        has_collect_evidence: bool,
    ) -> Result<Option<Vec<String>>, ()> {
        let Some(var) = p.peek("ConditionCheckSVar").map(str::to_string) else {
            return Ok(None);
        };
        let def = self
            .svars
            .get(var.trim())
            .map_or(var.trim(), String::as_str)
            .trim();
        let cmp = p.peek("ConditionSVarCompare").map_or("GE1", str::trim);
        let paid = if matches!(
            def,
            "Count$OptionalGenericCostPaid.1.0"
                | "CastSA>Count$OptionalGenericCostPaid.1.0"
                | "Count$OptionalGenericCostPaid.0.1"
                | "CastSA>Count$OptionalGenericCostPaid.0.1"
        ) {
            if !self.can_check_optional_cost() {
                self.note("optional-cost condition without `FaceDef::optional_cost`".into());
                return Err(());
            }
            let raw_holds = match cmp {
                "GE1" | "EQ1" | "GT0" | "NE0" => true,
                "EQ0" | "LE0" | "LT1" | "NE1" => false,
                other => {
                    self.note(format!("optional-cost comparison `{def}` `{other}`"));
                    return Err(());
                }
            };
            if def.ends_with(".0.1") {
                !raw_holds
            } else {
                raw_holds
            }
        } else if matches!(def, "Collected$Amount" | "CastSA>Collected$Amount") {
            if !self.can_check_optional_cost() || !has_collect_evidence {
                self.note(
                    "collected-evidence condition without `CollectEvidence` optional cost".into(),
                );
                return Err(());
            }
            match cmp {
                "GE1" | "GT0" | "NE0" => true,
                "EQ0" | "LE0" | "LT1" => false,
                other => {
                    self.note(format!("collected-evidence comparison `{def}` `{other}`"));
                    return Err(());
                }
            }
        } else if def.starts_with("Count$Presence_") {
            let Some(cond) = self.wave16b_presence_condition(def, cmp) else {
                self.note(format!("presence condition `{def}` `{cmp}`"));
                return Err(());
            };
            p.take("ConditionCheckSVar");
            p.take("ConditionSVarCompare");
            p.take("ConditionDescription");
            if let Some(key) = p.first_key() {
                self.note(format!("unclaimed parameter `{api}.{key}`"));
                return Err(());
            }
            return Ok(Some(vec![format!(
                "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                effects.join(", ")
            )]));
        } else {
            return Ok(None);
        };
        p.take("ConditionCheckSVar");
        p.take("ConditionSVarCompare");
        p.take("ConditionDescription");
        self.finish_if_optional_cost(api, p, effects, paid)
    }

    fn finish_if_optional_cost(
        &self,
        api: &str,
        p: &Params,
        effects: &[String],
        paid: bool,
    ) -> Result<Option<Vec<String>>, ()> {
        if let Some(key) = p.first_key() {
            self.note(format!("unclaimed parameter `{api}.{key}`"));
            return Err(());
        }
        let body = effects.join(", ");
        let expr = if paid {
            format!(
                "Effect::IfCondition {{ condition: Condition::OptionalCostPaid, then: &[{body}], otherwise: &[] }}"
            )
        } else {
            format!(
                "Effect::IfCondition {{ condition: Condition::OptionalCostPaid, then: &[], otherwise: &[{body}] }}"
            )
        };
        Ok(Some(vec![expr]))
    }

    fn finish_if_kicked(
        &self,
        api: &str,
        p: &Params,
        effects: &[String],
        kicked: bool,
    ) -> Result<Option<Vec<String>>, ()> {
        if let Some(key) = p.first_key() {
            self.note(format!("unclaimed parameter `{api}.{key}`"));
            return Err(());
        }
        let body = effects.join(", ");
        let expr = if kicked {
            format!("Effect::IfKicked {{ then: &[{body}], otherwise: &[] }}")
        } else {
            format!("Effect::IfKicked {{ then: &[], otherwise: &[{body}] }}")
        };
        Ok(Some(vec![expr]))
    }

    fn finish_if_kicked_with(
        &self,
        api: &str,
        p: &Params,
        effects: &[String],
        idx: u8,
        kicked: bool,
    ) -> Result<Option<Vec<String>>, ()> {
        if let Some(key) = p.first_key() {
            self.note(format!("unclaimed parameter `{api}.{key}`"));
            return Err(());
        }
        let body = effects.join(", ");
        let expr = if kicked {
            format!(
                "Effect::IfCondition {{ condition: Condition::KickedWith({idx}), then: &[{body}], otherwise: &[] }}"
            )
        } else {
            format!(
                "Effect::IfCondition {{ condition: Condition::KickedWith({idx}), then: &[], otherwise: &[{body}] }}"
            )
        };
        Ok(Some(vec![expr]))
    }

    /// Appends `new_effects` to `effects`, merging two adjacent complementary
    /// one-armed `Effect::IfKicked` or `Condition::OptionalCostPaid`
    /// `Effect::IfCondition` nodes (`then`-only + `otherwise`-only, in either
    /// order) into a single two-armed node.
    pub(super) fn push_effects_merging_kicked(effects: &mut Vec<String>, new_effects: Vec<String>) {
        if let ([incoming], Some(prev)) = (new_effects.as_slice(), effects.last_mut()) {
            fn split_only<'a>(s: &'a str, head: &str) -> Option<(bool, &'a str)> {
                let else_prefix = format!("{head}then: &[], otherwise: &[");
                if let Some(inner) = s
                    .strip_prefix(&else_prefix)
                    .and_then(|r| r.strip_suffix("] }"))
                    && !inner.contains("], otherwise: &[")
                {
                    return Some((false, inner));
                }
                let then_prefix = format!("{head}then: &[");
                if let Some(inner) = s
                    .strip_prefix(&then_prefix)
                    .and_then(|r| r.strip_suffix("], otherwise: &[] }"))
                    && !inner.contains("], otherwise: &[")
                {
                    return Some((true, inner));
                }
                None
            }
            for head in [
                "Effect::IfKicked { ",
                "Effect::IfCondition { condition: Condition::OptionalCostPaid, ",
            ] {
                if let (Some((prev_then, prev_body)), Some((next_then, next_body))) =
                    (split_only(prev, head), split_only(incoming, head))
                    && prev_then != next_then
                {
                    let (then_body, else_body) = if prev_then {
                        (prev_body, next_body)
                    } else {
                        (next_body, prev_body)
                    };
                    *prev = format!("{head}then: &[{then_body}], otherwise: &[{else_body}] }}");
                    return;
                }
            }
        }
        effects.extend(new_effects);
    }

    /// Maps a 1-based script dual-kicker slot (`"1"` or `"2"`) to its 0-based
    /// Oracle-ordered `FaceDef::additional_costs` index, or `None` when this
    /// card is not a dual-kicker card or the slot is unrecognized.
    pub(super) fn dual_kicker_index(&self, slot: &str) -> Option<u8> {
        let remap = self.dual_kicker_remap?;
        match slot.trim() {
            "1" => Some(remap[0]),
            "2" => Some(remap[1]),
            _ => None,
        }
    }

    /// When a dual-kicker script lists its two kicker costs in the reverse of
    /// Oracle order (`dual_kicker_remap == Some([1, 0])`), reorders emitted
    /// `Condition::KickedWith` triggers and `EnterModifier::IfKicked` entries
    /// so they match Oracle paragraph order (CR 702.33f, `lines::map`).
    pub(super) fn align_dual_kicker_order(&mut self) {
        if self.dual_kicker_remap != Some([1, 0]) {
            return;
        }
        Self::reorder_by_key(&mut self.body.abilities, |expr| {
            let marker = "condition = Some(Condition::KickedWith(";
            let start = expr.find(marker)? + marker.len();
            let rest = &expr[start..];
            let end = rest.find(')')?;
            rest[..end].parse::<u8>().ok()
        });
        Self::reorder_by_key(&mut self.body.enter_modifiers, |expr| {
            let marker = "EnterModifier::IfKicked { index: Some(";
            let start = expr.find(marker)? + marker.len();
            let rest = &expr[start..];
            let end = rest.find(')')?;
            rest[..end].parse::<u8>().ok()
        });
    }

    fn reorder_by_key(items: &mut [String], key: impl Fn(&str) -> Option<u8>) {
        let mut slots: Vec<(usize, u8)> = items
            .iter()
            .enumerate()
            .filter_map(|(pos, item)| key(item).map(|k| (pos, k)))
            .collect();
        if slots.len() < 2 {
            return;
        }
        let positions: Vec<usize> = slots.iter().map(|(pos, _)| *pos).collect();
        slots.sort_by_key(|&(_, k)| k);
        let reordered: Vec<String> = slots.iter().map(|&(pos, _)| items[pos].clone()).collect();
        for (pos, value) in positions.into_iter().zip(reordered) {
            items[pos] = value;
        }
    }

    /// `K:ETBReplacement:Other:<svar>:Mandatory::Card.Self+kicked <1|2>`
    /// lowered into `EnterModifier::IfKicked` (CR 614.1c, CR 611.2e, CR 702.33e–f).
    ///
    /// Reads the `DB$ PutCounter` (P1P1 counters on `Self` with `ETB$ True`)
    /// and its optional permanent `DB$ Animate` sub-ability granting keywords,
    /// activated abilities, or triggered abilities.
    pub(super) fn volver_etb_replacement(&mut self, svar: &str, index: Option<u8>) -> Option<()> {
        let Some(body) = self.svars.get(svar).cloned() else {
            return self.deny(format!("an `ETBReplacement` naming the missing `{svar}`"));
        };
        let Some((api, mut p)) = Params::parse(&body) else {
            return self.deny("an `ETBReplacement` ability with no `$` in it".to_string());
        };
        p.drop_prose();
        if api != "PutCounter"
            || p.take("Defined").as_deref() != Some("Self")
            || p.take("CounterType").as_deref() != Some("P1P1")
            || p.take("ETB").as_deref() != Some("True")
        {
            return self.deny(format!("kicked as-enters effect `{api}`"));
        }
        let Some(num_raw) = p.take("CounterNum") else {
            return self.deny("kicked `PutCounter` with no `CounterNum$`".to_string());
        };
        let Ok(counters) = num_raw.trim().parse::<u8>() else {
            return self.deny(format!("kicked `PutCounter` count `{num_raw}`"));
        };
        let sub = p.take("SubAbility");
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `PutCounter.{key}`"));
        }
        let mut sub = sub;
        self.lane_kicked_counters(&mut sub, index.unwrap_or(0))?;
        let modifiers = match sub {
            Some(sub_name) => self.volver_animate_modifiers(&sub_name)?,
            None => Vec::new(),
        };
        if counters == 0 && modifiers.is_empty() {
            return self.deny("a kicked `ETBReplacement` that does nothing".to_string());
        }
        let index_expr = index.map_or_else(|| "None".to_string(), |i| format!("Some({i})"));
        self.body.enter_modifiers.push(format!(
            "EnterModifier::IfKicked {{ index: {index_expr}, counters: {counters}, modifiers: &[{}] }}",
            modifiers.join(", ")
        ));
        Some(())
    }

    fn volver_animate_modifiers(&mut self, svar: &str) -> Option<Vec<String>> {
        let Some(body) = self.svars.get(svar).cloned() else {
            return self.deny(format!("`SubAbility$ {svar}` names no SVar"));
        };
        let Some((api, mut p)) = Params::parse(&body) else {
            return self.deny("an `ETBReplacement` sub-ability with no `$` in it".to_string());
        };
        p.drop_prose();
        if api != "Animate"
            || p.take("Defined").as_deref() != Some("Self")
            || p.take("Duration").as_deref() != Some("Permanent")
        {
            return self.deny(format!("kicked as-enters sub-ability `{api}`"));
        }
        let mut modifiers = Vec::new();
        if let Some(raw) = p.take("Keywords") {
            let each: Option<Vec<&str>> = raw
                .split('&')
                .map(|k| super::keyword_const(k.trim()))
                .collect();
            let Some(each) = each else {
                return self.deny(format!("kicked `Animate` granting `{raw}`"));
            };
            let joined =
                each.join(".union(") + &")".repeat(raw.split('&').count().saturating_sub(1));
            modifiers.push(format!("Modifier::AddKeyword({joined})"));
        }
        if let Some(raw) = p.take("Abilities") {
            for name in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                modifiers.push(self.volver_granted_activated(name)?);
            }
        }
        if let Some(raw) = p.take("Triggers") {
            for name in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                modifiers.push(self.volver_granted_trigger(name)?);
            }
        }
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `Animate.{key}`"));
        }
        if modifiers.is_empty() {
            return self.deny("kicked `Animate` granting nothing".to_string());
        }
        Some(modifiers)
    }

    fn volver_granted_activated(&mut self, name: &str) -> Option<String> {
        let Some(line) = self.svars.get(name).cloned() else {
            return self.deny(format!("`Abilities$ {name}` naming no `SVar`"));
        };
        if !line.trim_start().starts_with("AB$") {
            return self.deny("a granted ability that is not an activated one".to_string());
        }
        let Some((_, mut probe)) = Params::parse(&line) else {
            return self.deny("a granted ability with no `$` in it".to_string());
        };
        let Some(cost) = probe.take("Cost") else {
            return self.deny("a granted ability with no `Cost$`".to_string());
        };
        let cost = self.cost_expr(&cost)?;
        let stripped: Vec<&str> = line
            .split(" | ")
            .filter(|part| !part.starts_with("Cost$"))
            .collect();
        let mut chain = Chain::default();
        if self.chain(&stripped.join(" | "), &mut chain).is_none() {
            if self.unclaimed.borrow().is_none() {
                self.note("an unreadable granted activated ability chain".to_string());
            }
            return None;
        }
        if chain.target.is_some() {
            return self.deny("a granted ability with a target".to_string());
        }
        if chain.effects.is_empty() {
            return self.deny("a granted ability that reads as no effect at all".to_string());
        }
        let mana = chain.could_add_mana
            && !chain.moves_library
            && !Self::lane_faults_cost_moves_library(&cost);
        Some(format!(
            "Modifier::GrantActivated {{ cost: {cost}, effects: &[{}], mana_ability: {mana} }}",
            chain.effects.join(", ")
        ))
    }

    pub(super) fn volver_granted_trigger(&mut self, name: &str) -> Option<String> {
        let Some(line) = self.svars.get(name).cloned() else {
            return self.deny(format!("`Triggers$ {name}` naming no `SVar`"));
        };
        let Some((mode, mut tp)) = Params::parse(&line) else {
            return self.deny("a granted trigger with no `$` in it".to_string());
        };
        tp.drop_prose();
        let trigger = self.trigger_expr(&mut tp, &mode)?;
        if !self.condition(&mut tp)?.is_empty() {
            return self.deny("a granted trigger with an intervening condition".to_string());
        }
        let Some(execute) = tp.take("Execute") else {
            return self.deny(format!("a granted `{mode}` trigger with no `Execute$`"));
        };
        if let Some(key) = tp.first_key() {
            return self.deny(format!("unclaimed parameter `{mode}.{key}`"));
        }
        let Some(exec_body) = self.svars.get(&execute).cloned() else {
            return self.deny(format!("`Execute$ {execute}` names no SVar"));
        };
        let prev_mode = self.trigger_mode.replace(mode);
        let prev_self = std::mem::replace(
            &mut self.trigger_is_self,
            trigger == "Trigger::ETB" || trigger.contains("&Filter::This"),
        );
        let mut chain = Chain::default();
        let ok = self.chain(&exec_body, &mut chain);
        self.trigger_mode = prev_mode;
        self.trigger_is_self = prev_self;
        if ok.is_none() {
            if self.unclaimed.borrow().is_none() {
                self.note("an unreadable granted trigger ability chain".to_string());
            }
            return None;
        }
        if chain.effects.is_empty()
            || chain.second_target.is_some()
            || chain.target_up_to.is_some()
            || chain.target_exact.is_some()
            || chain.target_range.is_some()
            || chain.target_is_x
            || chain.target_constraint.is_some()
        {
            return self.deny("a granted trigger with unsupported effects or targets".to_string());
        }
        let target = chain
            .target
            .map_or_else(|| "None".to_string(), |t| format!("Some({t})"));
        Some(format!(
            "Modifier::GrantTriggered {{ trigger: {trigger}, effects: &[{}], target: {target} }}",
            chain.effects.join(", ")
        ))
    }

    /// Parses one `K:Kicker:<arm>` cost string — supporting `{X}` (`cost!("{X}")`,
    /// `cost!("{X}{2}")`), non-mana `CostPart`s (`Sac`, `Return`, `Discard`,
    /// `PayLife`, `ExileFromHand`, `ExileFromGrave`, `ExileFromTop`, `tapXType`,
    /// `PayEnergy`), and mixed mana + non-mana kicker costs.
    ///
    /// Returns `(cost_literal, uses_x)`.
    pub(super) fn parse_kicker_cost_expr(&mut self, raw: &str) -> Option<(String, bool)> {
        let mut mana = String::new();
        let mut parts = Vec::new();
        let mut uses_x = false;
        for token in super::cost_parts(raw) {
            let token = token.as_str();
            if token == "X" {
                uses_x = true;
                mana.push_str("{X}");
            } else if token.chars().all(|c| c.is_ascii_digit())
                || matches!(token, "W" | "U" | "B" | "R" | "G" | "C" | "S")
            {
                mana.push('{');
                mana.push_str(token);
                mana.push('}');
            } else if let Some(pair) =
                super::hybrid_pair(token).or_else(|| super::mana::special_mana_symbol(token))
            {
                mana.push_str(&pair);
            } else if token.starts_with("XMin") {
                return self.deny("a variable-X `Kicker` cost".to_string());
            } else if token == "Forage" {
                parts.push("Forage".to_string());
            } else if token == "Discard<1/Hand>"
                || token == "Discard<0/Hand>"
                || token.starts_with("Discard<1/Hand/")
                || token.starts_with("Discard<0/Hand/")
            {
                parts.push("DiscardHand".to_string());
            } else {
                let parsed = self.parse_spell_cost_token(token)?;
                if parsed.iter().any(|p| {
                    p == "PayLifeX"
                        || p == "PayEnergyX"
                        || p.starts_with("SacrificeX(")
                        || p.starts_with("TapX(")
                        || p.starts_with("DiscardX(")
                        || p.starts_with("ExileFromGraveyardX(")
                        || p.starts_with("RemoveAnyCounterX {")
                        || p.starts_with("RevealFromHandX(")
                }) {
                    uses_x = true;
                }
                parts.extend(parsed);
            }
        }
        if mana.is_empty() && parts.is_empty() {
            return self.deny("an empty `Kicker` cost".to_string());
        }
        Some((crate::body::cost_literal(&mana, &parts), uses_x))
    }

    /// Lowers `K:Kicker:<c1>[:<c2>]` (variable-`{X}`, non-mana, or mixed kicker)
    /// into `FaceDef::additional_costs`, preserving Oracle-order dual-kicker
    /// alignment.
    pub(super) fn lower_kicker_line(&mut self, rest: &str) -> Option<()> {
        if !self.body.additional_costs.is_empty() || self.body.multikicker.is_some() {
            return self.deny("a second `Kicker` cost".to_string());
        }
        let arms: Vec<&str> = rest.split(':').collect();
        if arms
            .iter()
            .any(|arm| super::cost_parts(arm).iter().any(|t| t == "Forage"))
        {
            return self.deny("cost `Forage`".to_string());
        }
        match arms.as_slice() {
            [single] => {
                let (expr, uses_x) = self.parse_kicker_cost_expr(single)?;
                if uses_x && self.has_x_mana_cost {
                    return self.deny("a variable-X `Kicker` beside `{X}` mana cost".to_string());
                }
                if uses_x {
                    self.has_x = true;
                }
                self.body.additional_costs.push(expr);
                self.body.notes.push("kicker".to_string());
                Some(())
            }
            [first, second] => {
                let (expr0, x0) = self.parse_kicker_cost_expr(first)?;
                let (expr1, x1) = self.parse_kicker_cost_expr(second)?;
                if (x0 || x1) && self.has_x_mana_cost {
                    return self.deny("a variable-X `Kicker` beside `{X}` mana cost".to_string());
                }
                let (ordered, remap) = self.align_dual_kicker_exprs(&expr0, &expr1)?;
                if x0 || x1 {
                    self.has_x = true;
                }
                self.body.additional_costs.push(ordered[0].clone());
                self.body.additional_costs.push(ordered[1].clone());
                self.dual_kicker_remap = Some(remap);
                self.body.notes.push("kicker".to_string());
                Some(())
            }
            _ => self.deny("a `Kicker` with more than two costs".to_string()),
        }
    }

    /// Parses all non-mana `CostPart::...` entries from a spell's `Cost$`
    /// string for `FaceDef::mandatory_additional_costs`.
    pub(super) fn parse_spell_cost_parts(&mut self, raw: &str) -> Option<Vec<String>> {
        let mut out = Vec::new();
        for token in super::cost_parts(raw) {
            let token = token.as_str();
            let is_mana = token.chars().all(|c| c.is_ascii_digit())
                || matches!(token, "W" | "U" | "B" | "R" | "G" | "C" | "S" | "X")
                || super::hybrid_pair(token).is_some()
                || super::mana::special_mana_symbol(token).is_some();
            if is_mana {
                continue;
            }
            for part in self.parse_spell_cost_token(token)? {
                out.push(format!("CostPart::{part}"));
            }
        }
        (!out.is_empty()).then_some(out)
    }

    fn parse_spell_cost_token(&mut self, token: &str) -> Option<Vec<String>> {
        if token == "DiscardHand" {
            return Some(vec!["DiscardHand".to_string()]);
        }
        if token.starts_with("Behold<") {
            return Some(vec![self.parse_behold_cost_token(token)?]);
        }
        if token.starts_with("BeholdExile<") {
            return Some(vec![self.wave17c_parse_behold_exile_cost_token(token)?]);
        }
        if let Some(inner) = token.strip_prefix("RevealOrChoose<") {
            let as_behold = format!("Behold<{inner}");
            return Some(vec![self.parse_behold_cost_token(&as_behold)?]);
        }
        if token.starts_with("Blight<") {
            return Some(vec![self.parse_blight_cost_token(token)?]);
        }
        if token.starts_with("Reveal<") {
            return self.parse_reveal_cost_token(token, true);
        }
        if token.starts_with("CollectEvidence<") {
            return Some(vec![self.parse_collect_evidence_cost_token(token)?]);
        }
        if token.starts_with("Waterbend<") {
            return Some(vec![self.wave18b_waterbend_cost_token(token)?]);
        }
        if let Some(amt) = token
            .strip_prefix("PayLife<")
            .and_then(|t| t.strip_suffix('>'))
        {
            return self.parse_scalar_spell_cost(amt, "PayLife", token);
        }
        if let Some(amt) = token
            .strip_prefix("PayEnergy<")
            .and_then(|t| t.strip_suffix('>'))
        {
            return self.parse_scalar_spell_cost(amt, "PayEnergy", token);
        }
        if let Some(dmg) = token
            .strip_prefix("DamageYou<")
            .and_then(|t| t.strip_suffix('>'))
        {
            let Some(value) = dmg.trim().parse::<u16>().ok().filter(|&v| v > 0) else {
                return self.deny(format!("cost `{token}`"));
            };
            return Some(vec![format!("DealDamageToYou({value})")]);
        }
        if let Some(inner) = token
            .strip_prefix("RemoveAnyCounter<")
            .and_then(|t| t.strip_suffix('>'))
        {
            let prev = std::mem::replace(&mut self.on_a_spell, true);
            let part = self.remove_any_counter_cost(inner, token);
            self.on_a_spell = prev;
            return Some(vec![part?]);
        }
        if let Some((n, rest)) = token
            .strip_prefix("SubCounter<")
            .and_then(|t| t.strip_suffix('>'))
            .and_then(|t| t.split_once('/'))
        {
            let prev = std::mem::replace(&mut self.on_a_spell, true);
            let part = self.sub_counter_spell_cost(n, rest, token);
            self.on_a_spell = prev;
            return Some(vec![part?]);
        }
        let Some((kind, body)) = token
            .split_once('<')
            .and_then(|(k, rest)| rest.strip_suffix('>').map(|inner| (k, inner)))
        else {
            return self.deny(format!("cost `{token}`"));
        };
        if !matches!(
            kind,
            "Sac"
                | "Return"
                | "Discard"
                | "Exile"
                | "ExileFromHand"
                | "ExileFromGrave"
                | "ExileFromTop"
                | "tapXType"
        ) {
            return self.deny(format!("cost `{token}`"));
        }
        self.parse_object_spell_cost_part(kind, body, token)
    }

    fn parse_scalar_spell_cost(
        &self,
        amt: &str,
        variant: &str,
        token: &str,
    ) -> Option<Vec<String>> {
        if amt == "X" {
            if self.has_x
                && self.svars.get("X").map(String::as_str) == Some("Count$xPaid")
                && !self.oracle.to_ascii_lowercase().contains("x is ")
            {
                return Some(vec![format!("{variant}X")]);
            }
            return self.deny(format!("cost `{variant}<X>` without announced X"));
        }
        let Some(value) = amt.parse::<u16>().ok().filter(|&v| v > 0) else {
            return self.deny(format!("cost `{token}`"));
        };
        Some(vec![format!("{variant}({value})")])
    }

    fn parse_object_spell_cost_part(
        &mut self,
        kind: &str,
        body: &str,
        token: &str,
    ) -> Option<Vec<String>> {
        let mut fields = body.splitn(3, '/');
        let (Some(n), Some(spec)) = (fields.next(), fields.next()) else {
            return self.deny(format!("cost `{token}`"));
        };
        if kind == "ExileFromTop" {
            if !matches!(spec, "Card" | "Card.YouOwn") {
                return self.deny(format!("cost `{token}`"));
            }
            let Some(count) = n.parse::<u8>().ok().filter(|&c| c > 0) else {
                return self.deny(format!("cost `{token}`"));
            };
            return Some(vec![format!("ExileTopOfLibrary({count})")]);
        }
        if matches!(spec, "CARDNAME" | "NICKNAME") {
            return self.deny(format!("cost `{token}` naming itself"));
        }
        if kind == "Discard" && spec == "Random" {
            let Some(count) = n.parse::<usize>().ok().filter(|&c| (1..=3).contains(&c)) else {
                return self.deny(format!("a cost naming `{n}` objects"));
            };
            return Some(vec!["DiscardRandom".to_string(); count]);
        }

        let (controlled, card_zone) = match kind {
            "Sac" | "Return" | "tapXType" | "Exile" => (true, false),
            "ExileFromHand" | "ExileFromGrave" => (false, true),
            _ => (false, false),
        };
        let normalized = Self::normalize_spell_cost_spec(spec, kind, controlled);
        let expr = if card_zone {
            self.filter_expr_in_zone(&normalized, true)?
        } else {
            self.filter_expr(&normalized)?
        };
        let filter_name = self.body.filter_static("COST", &expr);

        let announced_x = n == "X"
            && self.has_x
            && self.svars.get("X").map(String::as_str) == Some("Count$xPaid");
        match kind {
            "Sac" if n == "All" => Some(vec![format!("SacrificeAll(&{filter_name})")]),
            "Sac" if announced_x => Some(vec![format!("SacrificeX(&{filter_name})")]),
            "tapXType" if announced_x => Some(vec![format!("TapX(&{filter_name})")]),
            "Discard" if announced_x => Some(vec![format!("DiscardX(&{filter_name})")]),
            "ExileFromGrave" if announced_x && !spec.contains("Ctrl") => {
                Some(vec![format!("ExileFromGraveyardX(&{filter_name})")])
            }
            "tapXType" => {
                let Some(count) = n.parse::<u32>().ok().filter(|c| (1..=10).contains(c)) else {
                    return self.deny(format!("a cost naming `{n}` objects"));
                };
                Some(vec![format!(
                    "TapN {{ filter: &{filter_name}, count: {count} }}"
                )])
            }
            _ => {
                let max_count = if kind == "ExileFromGrave" { 6 } else { 3 };
                let Some(count) = n
                    .parse::<usize>()
                    .ok()
                    .filter(|&c| (1..=max_count).contains(&c))
                else {
                    return self.deny(format!("a cost naming `{n}` objects"));
                };
                let variant = match kind {
                    "Sac" => "Sacrifice",
                    "Return" => "ReturnToHand",
                    "Discard" => "Discard",
                    "Exile" => "ExilePermanent",
                    "ExileFromHand" => "ExileFromHand",
                    _ => "ExileFromGraveyard",
                };
                Some(vec![format!("{variant}(&{filter_name})"); count])
            }
        }
    }

    fn normalize_spell_cost_spec(spec: &str, kind: &str, controlled: bool) -> String {
        spec.split([',', ';'])
            .map(|alt| {
                let alt = alt.trim();
                if controlled {
                    if alt.contains("YouCtrl") {
                        alt.to_string()
                    } else if alt.contains('.') {
                        format!("{alt}+YouCtrl")
                    } else {
                        format!("{alt}.YouCtrl")
                    }
                } else if kind == "ExileFromHand" {
                    let mut parts = alt.split('.');
                    let base = parts.next().unwrap_or_default().trim();
                    let rest: Vec<&str> = parts
                        .flat_map(|s| s.split('+'))
                        .map(str::trim)
                        .filter(|a| !a.is_empty() && !matches!(*a, "Other" | "StrictlyOther"))
                        .collect();
                    if rest.is_empty() {
                        base.to_string()
                    } else {
                        format!("{base}.{}", rest.join("+"))
                    }
                } else {
                    alt.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    fn align_dual_kicker_exprs(&self, expr0: &str, expr1: &str) -> Option<([String; 2], [u8; 2])> {
        let oracle_pair = self
            .oracle
            .split("\\n")
            .flat_map(|chunk| chunk.lines())
            .find_map(|line| {
                let trimmed = line.trim();
                let body = trimmed
                    .strip_prefix("Kicker ")
                    .or_else(|| trimmed.strip_prefix("Kicker\u{2014}"))?;
                let without_reminder = body.split('(').next()?.trim();
                let (a, b) = without_reminder.split_once(" and/or ")?;
                Some((a.trim().to_string(), b.trim().to_string()))
            });
        let Some((a, b)) = oracle_pair else {
            return Some(([expr0.to_string(), expr1.to_string()], [0, 1]));
        };
        let needle0 = kicker_order_needle(expr0);
        let needle1 = kicker_order_needle(expr1);
        match (needle0, needle1) {
            (Some(n0), Some(n1)) if !expr0.contains(", ") && !expr1.contains(", ") => {
                if a == n0 && b == n1 {
                    Some(([expr0.to_string(), expr1.to_string()], [0, 1]))
                } else if a == n1 && b == n0 {
                    Some(([expr1.to_string(), expr0.to_string()], [1, 0]))
                } else {
                    self.deny(
                        "a dual `Kicker` cost that disagrees with its Oracle text".to_string(),
                    )
                }
            }
            (Some(n0), Some(n1)) => {
                if a.contains(&n0) && b.contains(&n1) && !(b.contains(&n0) && a.contains(&n1)) {
                    Some(([expr0.to_string(), expr1.to_string()], [0, 1]))
                } else if a.contains(&n1) && b.contains(&n0) {
                    Some(([expr1.to_string(), expr0.to_string()], [1, 0]))
                } else {
                    self.deny(
                        "a dual `Kicker` cost that disagrees with its Oracle text".to_string(),
                    )
                }
            }
            _ => Some(([expr0.to_string(), expr1.to_string()], [0, 1])),
        }
    }
}

fn kicker_order_needle(cost_expr: &str) -> Option<String> {
    if let Some(mana) = cost_expr
        .strip_prefix("cost!(\"")
        .and_then(|s| s.split('"').next())
        && !mana.is_empty()
    {
        return Some(mana.to_string());
    }
    None
}
