//! Wave 29 Lane 1 (`agy/cards-cg-w29-top`) scriptgen rules.
//!
//! Disjoint from Wave 28 lanes (`effect`, `zones`, `pump_copy`, `damage_draw`,
//! `filters_trig`). Covers engine-backed high-yield rules across counters,
//! scry/surveil, tokens, combat removal, Pox-family simultaneous scaling,
//! line/static conditions, amounts, die-roll results, and target controller
//! scoping.

use super::chains::LineFlags;
use super::{Chain, Params, Tx, counter_kind};

impl Tx<'_> {
    /// True when two `T:` lines on the same face execute the same `Execute$`
    /// `SVar` while disagreeing on whether `OptionalDecider$` is present.
    pub(super) fn has_mismatched_optional_trigger(rules: &[(char, String)]) -> bool {
        let mut seen: std::collections::BTreeMap<String, (bool, bool)> =
            std::collections::BTreeMap::new();
        for (kind, body) in rules {
            if *kind != 'T' {
                continue;
            }
            let Some((_, p)) = Params::parse(body) else {
                continue;
            };
            let Some(exec) = p.peek("Execute") else {
                continue;
            };
            let entry = seen.entry(exec.to_string()).or_insert((false, false));
            if p.has("OptionalDecider") {
                entry.1 = true;
            } else {
                entry.0 = true;
            }
        }
        seen.values()
            .any(|&(mandatory, optional)| mandatory && optional)
    }
    /// Additional `Amount` expressions backed by existing `baylee_cards_dsl::Amount`
    /// variants. Hooked from `mana.rs::count_expr_depth`.
    pub(super) fn wave29_top_count_expr(
        &mut self,
        def: &str,
        depth: u8,
        static_only: bool,
    ) -> Option<String> {
        let def = def.trim();
        if !static_only
            && matches!(
                def,
                "PlayerCountRegisteredOpponents$HasPropertywasDealtDamageThisTurn"
                    | "PlayerCountOpponents$HasPropertywasDealtDamageThisTurn"
            )
        {
            return Some("Amount::OpponentsDealtDamageThisTurn".to_string());
        }
        if def == "Count$DomainActivePlayer" {
            return Some("Amount::Domain(PlayerRel::ActivePlayer)".to_string());
        }
        if !static_only
            && def == "TargetedPlayer$CardsInHand"
            && self.current_single_player_rel == Some("PlayerRel::Chosen")
        {
            return Some("Amount::HandSize(PlayerRel::Chosen)".to_string());
        }
        if depth < 4
            && let Some((lhs, rhs)) = def.rsplit_once('/')
        {
            let lhs = lhs.trim();
            let rhs = rhs.trim();
            let div_op = match rhs {
                "HalfDown" => Some((2u32, false)),
                "HalfUp" => Some((2u32, true)),
                "ThirdDown" => Some((3u32, false)),
                "ThirdUp" => Some((3u32, true)),
                _ => None,
            };
            if let Some((divisor, round_up)) = div_op {
                let base = if let Some(var) = lhs.strip_prefix("SVar$") {
                    let inner = self.svars.get(var.trim())?.clone();
                    self.count_expr_depth(&inner, depth + 1, static_only)?
                } else {
                    self.count_expr_depth(lhs, depth + 1, static_only)?
                };
                if divisor == 2 {
                    return Some(format!(
                        "Amount::Half {{ base: &{base}, round_up: {round_up} }}"
                    ));
                }
                return Some(format!("Amount::divided(&{base}, {divisor}, {round_up})"));
            }
        }
        None
    }

    /// Additional static P/T dynamic amounts for `statics.rs::static_pt_amount`.
    pub(super) fn wave29_top_static_pt_amount(body: &str) -> Option<String> {
        let trimmed = body.trim();
        if trimmed == "Count$TotalOppPoisonCounters" {
            return Some(
                "Amount::PlayerCounters { player: PlayerRel::EachOpponent, kind: CounterKind::Poison }"
                    .to_string(),
            );
        }
        None
    }

    /// Additional static abilities handled before generic `Mode$ Continuous`.
    /// Currently handles `S:Mode$ Continuous | Affected$ You | AddKeyword$ Foretell on any player's turn`
    /// -> `Modifier::MayForetellAnyTurn { who: PlayerRel::You }`.
    #[allow(clippy::option_option)]
    pub(super) fn wave29_top_static(&mut self, mode: &str, p: &mut Params) -> Option<Option<()>> {
        if mode != "Continuous"
            || p.peek("Affected") != Some("You")
            || p.peek("AddKeyword") != Some("Foretell on any player's turn")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.drop_prose();
        let zone = self.take_static_effect_zone(&mut probe, "Continuous")?;
        if !zone.is_battlefield() {
            return None;
        }
        probe.take("Affected");
        probe.take("AddKeyword");
        if probe.peek("Secondary") == Some("True") {
            probe.take("Secondary");
        }
        let condition = self
            .static_conditions(&mut probe, "unclaimed parameter `Continuous.CheckSVar`")
            .unwrap_or_default();
        if !probe.exhausted() {
            return None;
        }
        *p = probe;
        self.body.abilities.push(format!(
            "static_ability!(Filter::Any, Modifier::MayForetellAnyTurn {{ who: PlayerRel::You }}{condition})"
        ));
        Some(Some(()))
    }

    /// Additional `CheckSVar$` conditions for `statics.rs::static_svar_condition`.
    pub(super) fn wave29_top_static_svar_condition(raw: &str, cmp: &str) -> Option<String> {
        let raw = raw.trim();
        let cmp = cmp.trim();

        if raw == "PlayerCountOpponents$HasPropertywasDealtNonCombatDamageThisTurn" {
            return match cmp {
                "GE1" | "GT0" | "NE0" => Some(
                    "Condition::AmountAtLeast(Amount::NonCombatDamageDealtToOpponentsThisTurn, 1)"
                        .to_string(),
                ),
                "EQ0" | "LE0" | "LT1" => Some(
                    "Condition::Not(&Condition::AmountAtLeast(Amount::NonCombatDamageDealtToOpponentsThisTurn, 1))"
                        .to_string(),
                ),
                _ => None,
            };
        }
        None
    }

    /// `CantBlockBy.CheckSVar` for `PlayerCountPropertyYou$SacrificedThisTurn <filter>`
    /// (kept out of `Mode$ Continuous` to preserve `BadSacCardType` refusal pins).
    #[allow(clippy::option_option)]
    pub(super) fn wave29_top_cant_block_by_svar(
        &mut self,
        p: &mut Params,
    ) -> Option<Option<String>> {
        let var = p.peek("CheckSVar")?;
        if p.has("CheckSecondSVar") {
            return None;
        }
        let raw = self
            .svars
            .get(var.trim())
            .map_or(var.trim(), String::as_str)
            .trim()
            .to_string();
        let valid = raw.strip_prefix("PlayerCountPropertyYou$SacrificedThisTurn ")?;
        if valid.contains(['$', '/']) {
            return None;
        }
        let cmp = p.peek("SVarCompare").unwrap_or("GE1").trim().to_string();
        let filter_expr = self.filter_expr(valid)?;
        let filter_name = self.body.filter_static("SAC_COUNT", &filter_expr);
        let amt = format!(
            "Amount::PermanentsSacrificedThisTurn {{ who: PlayerRel::You, filter: &{filter_name} }}"
        );
        let cond = Self::wave29_top_amount_cmp_num(&amt, &cmp)?;
        p.take("CheckSVar");
        p.take("SVarCompare");
        Some(Some(cond))
    }

    /// Pure numeric comparison on an `Amount` expression using `Condition::AmountAtLeast`
    /// / `Condition::AmountCompare`.
    fn wave29_top_amount_cmp_num(amt: &str, cmp: &str) -> Option<String> {
        let (op_code, rhs_raw) = cmp.split_at_checked(2)?;
        let n: u32 = rhs_raw.trim().parse().ok()?;
        match op_code {
            "GE" if n > 0 => Some(format!("Condition::AmountAtLeast({amt}, {n})")),
            "GT" => Some(format!(
                "Condition::AmountAtLeast({amt}, {})",
                n.checked_add(1)?
            )),
            "LT" if n > 0 => Some(format!(
                "Condition::Not(&Condition::AmountAtLeast({amt}, {n}))"
            )),
            "LE" => Some(format!(
                "Condition::Not(&Condition::AmountAtLeast({amt}, {}))",
                n.checked_add(1)?
            )),
            "EQ" => Some(format!(
                "Condition::AmountCompare {{ left: &{amt}, op: AmountCmp::Equal, right: &Amount::Fixed({n}) }}"
            )),
            "NE" => Some(format!(
                "Condition::AmountCompare {{ left: &{amt}, op: AmountCmp::NotEqual, right: &Amount::Fixed({n}) }}"
            )),
            _ => None,
        }
    }

    /// Claim benign display/AI flags (`Secondary$ True`, `IsCurse$ True`,
    /// `DestroyAll.ValidDescription`) on effect lines after specialized handlers
    /// have already inspected them.
    pub(super) fn wave29_top_claim_benign_line_flags(api: &str, p: &mut Params) {
        if matches!(
            api,
            "Token"
                | "Draw"
                | "Mana"
                | "ChangeZone"
                | "Pump"
                | "PumpAll"
                | "DealDamage"
                | "PutCounter"
                | "Regenerate"
                | "LoseLife"
                | "GainLife"
                | "Sacrifice"
                | "Scry"
                | "Surveil"
        ) && p.peek("Secondary") == Some("True")
        {
            p.take("Secondary");
        }
        if matches!(
            api,
            "Tap"
                | "DealDamage"
                | "ChangeZone"
                | "Reveal"
                | "LoseLife"
                | "Destroy"
                | "Draw"
                | "Attach"
                | "PutCounterAll"
        ) && p.peek("IsCurse") == Some("True")
        {
            p.take("IsCurse");
        }
    }

    /// Claim `AdditionalDescription` on `SP$ Charm` when it is pure template
    /// text whose shared clause is already encoded inside every mode's body.
    pub(super) fn wave29_top_claim_spell_charm_additional_desc(
        &self,
        p: &mut Params,
        choices: &str,
    ) {
        let Some(raw) = p.peek("AdditionalDescription") else {
            return;
        };
        let norm = raw.trim().to_ascii_lowercase();
        let is_pure_shared_header = norm.starts_with('.')
            && (norm.contains("until end of turn, target creature you control has that")
                || norm.contains("destroy target creature, then"));
        if !is_pure_shared_header {
            return;
        }
        let all_modes_self_contained = choices
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .all(|name| {
                self.svars.get(name).is_some_and(|b| {
                    b.starts_with("DB$ Destroy |") || b.starts_with("DB$ Animate |")
                })
            });
        if all_modes_self_contained {
            p.take("AdditionalDescription");
        }
    }

    /// Line-level condition & optional wrappers hooked from `chains.rs::wrap_line_condition`.
    #[allow(clippy::too_many_lines)]
    pub(super) fn wave29_top_wrap_line_condition(
        &mut self,
        api: &str,
        p: &mut Params,
        target: Option<&str>,
        effects: &[String],
    ) -> Option<Vec<String>> {
        if effects.is_empty() {
            return None;
        }
        // `Optional$ True` on `RemoveCounter` (without Remember*) and `Fight`.
        if matches!(api, "RemoveCounter" | "Fight")
            && p.peek("Optional") == Some("True")
            && !p.has("Condition")
            && !p.has("ConditionPresent")
            && !p.has("ConditionNotPresent")
            && !p.has("ConditionCheckSVar")
            && !p.has("ConditionPlayerTurn")
            && !p.has("ConditionDefined")
        {
            let mut probe = p.clone();
            probe.take("Optional");
            if probe.exhausted() {
                p.take("Optional");
                return Some(vec![format!(
                    "Effect::MayDo {{ effects: &[{}] }}",
                    effects.join(", ")
                )]);
            }
        }
        // `ConditionPlayerTurn$ True | False` (e.g. the 5 Theros Fated instants).
        if let Some(turn_flag) = p.peek("ConditionPlayerTurn").map(str::to_string)
            && !p.has("ConditionPhases")
            && !p.has("ConditionPresent")
            && !p.has("ConditionNotPresent")
            && !p.has("ConditionCheckSVar")
            && !p.has("ConditionDefined")
        {
            let cond = match turn_flag.as_str() {
                "True" => "Condition::YourTurn",
                "False" => "Condition::Not(&Condition::YourTurn)",
                _ => return None,
            };
            let mut probe = p.clone();
            probe.take("ConditionPlayerTurn");
            probe.take("ConditionDescription");
            if probe.exhausted() {
                p.take("ConditionPlayerTurn");
                p.take("ConditionDescription");
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                    effects.join(", ")
                )]);
            }
        }
        // `ConditionNotPresent$ Card.Self+escaped` (Escape titan ETB sacrifice).
        // Refuse if another trigger pair on this face disagrees on `OptionalDecider$`
        // for the same `Execute$` SVar (which would wrap mandatory effects in `MayDo`).
        if !self.on_a_spell
            && !self.has_mismatched_optional_trigger
            && p.peek("ConditionNotPresent") == Some("Card.Self+escaped")
            && !p.has("ConditionPresent")
            && !p.has("ConditionCheckSVar")
            && !p.has("ConditionDefined")
        {
            let mut probe = p.clone();
            probe.take("ConditionNotPresent");
            probe.take("ConditionDescription");
            if probe.exhausted() {
                p.take("ConditionNotPresent");
                p.take("ConditionDescription");
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: Condition::Not(&Condition::Escaped), then: &[{}], otherwise: &[] }}",
                    effects.join(", ")
                )]);
            }
        }
        // `ConditionCheckSVar$` conditions not covered by earlier waves.
        if let Some(var) = p.peek("ConditionCheckSVar").map(str::to_string)
            && !p.has("ConditionPresent")
            && !p.has("ConditionNotPresent")
            && !p.has("ConditionDefined")
        {
            let cmp = p
                .peek("ConditionSVarCompare")
                .map_or_else(|| "GE1".to_string(), str::to_string);
            if let Some(cond) = self.wave29_top_line_svar_condition(&var, &cmp, target) {
                let mut probe = p.clone();
                probe.take("ConditionCheckSVar");
                probe.take("ConditionSVarCompare");
                probe.take("ConditionDescription");
                if probe.exhausted() {
                    p.take("ConditionCheckSVar");
                    p.take("ConditionSVarCompare");
                    p.take("ConditionDescription");
                    return Some(vec![format!(
                        "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                        effects.join(", ")
                    )]);
                }
            }
        }
        None
    }

    fn wave29_top_line_svar_condition(
        &mut self,
        var: &str,
        cmp: &str,
        target: Option<&str>,
    ) -> Option<String> {
        let def = self
            .svars
            .get(var.trim())
            .map_or(var.trim(), String::as_str)
            .trim()
            .to_string();
        let cmp = cmp.trim();
        if let Some(cond) = Self::wave29_top_static_svar_condition(&def, cmp) {
            return Some(cond);
        }
        // `PlayerCountOpponents$HighestCounters.Poison` (Corrupted: Ravenous Necrotitan).
        if def == "PlayerCountOpponents$HighestCounters.Poison" {
            let (op, rhs) = cmp.split_at_checked(2)?;
            let n: u16 = rhs.trim().parse().ok()?;
            return match op {
                "GE" if n > 0 => Some(format!("Condition::OpponentPoisonAtLeast({n})")),
                "GT" => Some(format!(
                    "Condition::OpponentPoisonAtLeast({})",
                    n.checked_add(1)?
                )),
                "LT" if n > 0 => Some(format!(
                    "Condition::Not(&Condition::OpponentPoisonAtLeast({n}))"
                )),
                "LE" => Some(format!(
                    "Condition::Not(&Condition::OpponentPoisonAtLeast({}))",
                    n.checked_add(1)?
                )),
                _ => None,
            };
        }
        // `Count$LastDieRoll` compared against another SVar (`LE<var>`, `GE<var>`, etc.; Clowning Around).
        if def == "Count$LastDieRoll" {
            let (op_code, rhs_raw) = cmp.split_at_checked(2)?;
            let op = match op_code {
                "GE" => "AmountCmp::AtLeast",
                "GT" => "AmountCmp::GreaterThan",
                "LE" => "AmountCmp::AtMost",
                "LT" => "AmountCmp::LessThan",
                "EQ" => "AmountCmp::Equal",
                "NE" => "AmountCmp::NotEqual",
                _ => return None,
            };
            let rhs = self.amount_or_count_ext(rhs_raw.trim())?;
            return Some(format!(
                "Condition::AmountCompare {{ left: &Amount::LastDieRoll, op: {op}, right: &{rhs} }}"
            ));
        }
        // Single-object target predicates (`Targeted$Valid <filter>`, `Targeted$CardManaCost`).
        if self.single_object_target && target.is_some_and(|t| t.starts_with("TargetSpec::Object("))
        {
            if let Some(valid) = def.strip_prefix("Targeted$Valid ") {
                let expr = self.filter_expr(valid.trim())?;
                let name = self.body.filter_static("TARGET_CHECK", &expr);
                let base = format!(
                    "Condition::ObjectMatches {{ what: &TargetSpec::Object(&Filter::Any), filter: &{name} }}"
                );
                return match cmp {
                    "GE1" | "EQ1" | "GT0" | "NE0" => Some(base),
                    "EQ0" | "LE0" | "LT1" | "NE1" => Some(format!("Condition::Not(&{base})")),
                    _ => None,
                };
            }
            if def == "Targeted$CardManaCost" {
                let (op_code, rhs_raw) = cmp.split_at_checked(2)?;
                let rhs_def = self
                    .svars
                    .get(rhs_raw.trim())
                    .map_or(rhs_raw.trim(), String::as_str)
                    .trim()
                    .to_string();
                if op_code == "EQ" && rhs_def == "Count$ManaPool:All" {
                    return Some(
                        "Condition::ObjectMatches { what: &TargetSpec::Object(&Filter::Any), filter: &Filter::CmcEqualsYourUnspentMana }"
                            .to_string(),
                    );
                }
                if matches!(op_code, "LE" | "EQ")
                    && let Some(amt) = self.amount_or_count_ext(rhs_raw.trim())
                {
                    let filter_expr = if op_code == "LE" {
                        format!("Filter::CmcAtMostAmount(&{amt})")
                    } else {
                        format!("Filter::CmcEqualsAmount(&{amt})")
                    };
                    let name = self.body.filter_static("TARGET_CMC", &filter_expr);
                    return Some(format!(
                        "Condition::ObjectMatches {{ what: &TargetSpec::Object(&Filter::Any), filter: &{name} }}"
                    ));
                }
            }
        }
        None
    }

    /// `TargetsWithDefinedController$ TriggeredTarget | TriggeredSourceController`
    /// on battlefield targets when the enclosing trigger guarantees `event_player`
    /// is bound to that exact seat.
    pub(super) fn wave29_top_defined_controller_target(
        &mut self,
        valid: &str,
        p: &mut Params,
    ) -> Option<String> {
        let ctrl = p.peek("TargetsWithDefinedController")?;
        let trig = self.trigger_mode.as_deref()?;
        let valid_binding = match (trig, ctrl) {
            ("DamageDone" | "DamageDoneOnce", "TriggeredTarget") => {
                self.player_rel(Some("TriggeredTarget")) == Some("PlayerRel::DamagedPlayer")
            }
            ("BecomesTarget", "TriggeredSourceController") => true,
            _ => false,
        };
        if !valid_binding {
            return None;
        }
        p.take("TargetsWithDefinedController");
        let expr = self.filter_expr(valid)?;
        let name = self.body.filter_static("TARGET", &expr);
        Some(format!("TargetSpec::ObjectOfEventPlayer(&{name})"))
    }

    /// Additional `PutCounter` forms:
    /// 1. `UpTo$ True | MaxFromEffect$ N | Defined$ Self` -> `Effect::AddCountersUpTo`
    ///    (Clockwork Avian / Beast / Steed / Swarm).
    /// 2. `Choices$ <filter>.YouCtrl` or `ValidTgts$ Opponent | Choices$ <filter>.ControlledBy TargetedPlayer`
    ///    -> `Effect::PutCountersOnChosenControlled` (Common Black Removal, Hunted Nightmare).
    pub(super) fn wave29_top_put_counter(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        _targets_a_player: bool,
    ) -> Option<Vec<String>> {
        if p.peek("UpTo") == Some("True") && p.has("MaxFromEffect") {
            if self.on_a_spell
                || targets_here
                || target.is_some()
                || !matches!(p.peek("Defined"), None | Some("Self"))
            {
                return None;
            }
            let max: u16 = p.peek("MaxFromEffect")?.trim().parse().ok()?;
            let code = p.peek("CounterType")?.to_string();
            let kind = counter_kind(&code)?;
            let num_raw = p.peek("CounterNum").unwrap_or("1").to_string();
            let amount = self.amount_or_count_ext(&num_raw)?;
            p.take("UpTo");
            p.take("MaxFromEffect");
            p.take("Defined");
            p.take("CounterType");
            p.take("CounterNum");
            return Some(vec![format!(
                "Effect::AddCountersUpTo {{ kind: {kind}, amount: {amount}, maximum: {max} }}"
            )]);
        }
        if let Some(choices_raw) = p.peek("Choices").map(str::to_string)
            && !p.has("DividedAsYouChoose")
            && !p.has("SharedKeywords")
            && !p.has("RememberPut")
            && !p.has("ForColor")
        {
            let code = p.peek("CounterType")?.to_string();
            let kind = counter_kind(&code)?;
            let num_raw = p.peek("CounterNum").unwrap_or("1").to_string();
            let count = self.amount_or_count_ext(&num_raw)?;
            let (who, filter_raw) = if !targets_here
                && target.is_none()
                && matches!(p.peek("Chooser"), None | Some("You"))
                && matches!(p.peek("Placer"), None | Some("You"))
                && let Some(stripped) = choices_raw.strip_suffix(".YouCtrl")
            {
                ("PlayerRel::You", stripped)
            } else if targets_here
                && target == Some("TargetSpec::Player(PlayerRel::Chosen)")
                && p.peek("Chooser") == Some("TargetedPlayer")
                && p.peek("Placer") == Some("TargetedPlayer")
                && let Some(stripped) = choices_raw.strip_suffix(".ControlledBy TargetedPlayer")
            {
                // "Target opponent puts a … counter on a creature they control."
                ("PlayerRel::Chosen", stripped)
            } else {
                return None;
            };
            let expr = self.filter_expr(filter_raw)?;
            let filter_name = self.body.filter_static("CHOSEN_COUNTER", &expr);
            p.take("Choices");
            p.take("ChoiceTitle");
            p.take("Chooser");
            p.take("Placer");
            p.take("CounterType");
            p.take("CounterNum");
            return Some(vec![format!(
                "Effect::PutCountersOnChosenControlled {{ who: {who}, filter: &{filter_name}, kind: {kind}, count: {count} }}"
            )]);
        }
        None
    }

    /// `LoseLife` with `Defined$ Opponent.IsCorrupted` or `Player.Opponent+IsCorrupted`
    /// (Feed the Infection, Phyrexian Atlas).
    pub(super) fn wave29_top_corrupted_lose_life(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<Vec<String>> {
        if target.is_some()
            || targets_a_player
            || !matches!(
                p.peek("Defined"),
                Some("Opponent.IsCorrupted" | "Player.Opponent+IsCorrupted")
            )
        {
            return None;
        }
        let amount = self.amount_or_count_ext(&p.take("LifeAmount")?)?;
        p.take("Defined");
        Some(vec![format!(
            "Effect::ForEachPlayer {{ players: PlayerRel::EachOpponent, effects: &[Effect::IfCondition {{ condition: Condition::AmountAtLeast(Amount::PlayerCounters {{ player: PlayerRel::EventPlayer, kind: CounterKind::Poison }}, 3), then: &[Effect::LoseLife {{ amount: {amount}, target: PlayerRel::EventPlayer }}], otherwise: &[] }}] }}"
        )])
    }

    /// `GainLife` with `Defined$ ParentTarget` when the enclosing chain targets a single player
    /// (Survey Mechan).
    pub(super) fn wave29_top_parent_target_gain_life(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<Vec<String>> {
        if p.peek("Defined") != Some("ParentTarget")
            || !targets_a_player
            || !target.is_some_and(|t| {
                matches!(t, "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
                    || t.starts_with("TargetSpec::Player(")
            })
        {
            return None;
        }
        let amount = self.amount_or_count_ext(&p.take("LifeAmount")?)?;
        p.take("Defined");
        Some(vec![format!(
            "Effect::GainLifeFor {{ amount: {amount}, who: PlayerRel::Chosen }}"
        )])
    }

    /// `DestroyAll` extra forms:
    /// 1. `ValidCards$ Targeted.Equipment+Attached | Optional$ True` (Awaken the Sleeper).
    /// 2. Claim benign `Zone$ Battlefield` (default) and `ValidDescription$` before standard `DestroyAll`.
    pub(super) fn wave29_top_destroy_all_effect(p: &mut Params) -> Option<Vec<String>> {
        if p.peek("Zone") == Some("Battlefield") {
            p.take("Zone");
        }
        p.take("ValidDescription");

        None
    }

    /// Optional Equipment attach follow-up on `Token | RememberTokens$ True | SubAbility$ DBAttach`
    /// where `DBAttach` has `Optional$ True` (Cori-Steel Cutter, A-Cori-Steel Cutter).
    pub(super) fn wave29_top_optional_token_attach(
        &self,
        np: &mut Params,
        token: &str,
    ) -> Option<String> {
        if self.on_a_spell || np.peek("Optional") != Some("True") {
            return None;
        }
        let obj_ok = match np.peek("Object") {
            None | Some("Self") => true,
            Some("TriggeredCard" | "TriggeredCardLKICopy") if self.trigger_is_self => true,
            _ => false,
        };
        if !obj_ok {
            return None;
        }
        np.take("Optional");
        np.take("Object");
        Some(format!(
            "Effect::CaptureAffected {{ first: &[Effect::CreateToken {{ token: {token} }}], then: &[Effect::ForEachRemembered {{ filter: &Filter::Any, effects: &[Effect::MayDo {{ effects: &[Effect::AttachSelf {{ target: TargetSpec::EventObject }}] }}] }}] }}"
        ))
    }

    /// Targeted `RemoveFromCombat` for combat-scoped creature targets (`Attacking` / `Blocking`).
    /// Keeps bare `ValidTgts$ Creature` refused (pinned by `tests/imprison.rs`).
    pub(super) fn wave29_top_remove_from_combat_targeted(
        &self,
        defined: Option<&str>,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if !matches!(defined, None | Some("Targeted")) {
            return None;
        }
        let spec = target?;
        if !spec.starts_with("TargetSpec::Object(") {
            return None;
        }
        // Only allow targets whose filter explicitly restricts to combat (attacking / blocking).
        let combat_scoped = spec.contains("Attacking")
            || spec.contains("Blocking")
            || self.body.statics.lines().any(|s| {
                spec.strip_prefix("TargetSpec::Object(&")
                    .and_then(|r| r.strip_suffix(')'))
                    .is_some_and(|name| {
                        s.contains(&format!("static {name}:"))
                            && (s.contains("Filter::Attacking") || s.contains("Filter::Blocking"))
                    })
            });
        if !combat_scoped {
            return None;
        }
        Some(vec![
            "Effect::RemoveTargetFromCombat { unblock: false }".to_string(),
        ])
    }

    /// Special chain forms in `chains.rs::chain_inner`:
    /// 1. Pox-family simultaneous `RepeatEach | RepeatPlayers$ Player` (`Pox`,
    ///    `Fraying Omnipotence`, `Pox Plague`) lowered to simultaneous CR 101.4
    ///    `LoseLife` / `DiscardAmountForPlayers` / `SacrificeAmountForPlayers`.
    /// 2. Multi-target Slot 2 follow-up `PutCounter | Defined$ ParentTarget`
    ///    (`Homesickness`).
    #[allow(clippy::too_many_lines)]
    pub(super) fn wave29_top_special_chain(
        &mut self,
        api: &str,
        p: &mut Params,
        chain: &mut Chain,
        flags: LineFlags,
        had_second_target: bool,
    ) -> Option<Vec<String>> {
        // 2. Slot-2 follow-up `PutCounter | Defined$ ParentTarget` when Slot 1 is a player
        //    and Slot 2 is an object target (including multi-target up-to-N like Homesickness).
        if api == "PutCounter"
            && !flags.targets_here
            && had_second_target
            && chain.target.as_deref().is_some_and(|t| {
                matches!(
                    t,
                    "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent" | "TargetSpec::Player(_)"
                ) || t.starts_with("TargetSpec::Player(")
            })
            && chain
                .second_target
                .as_deref()
                .is_some_and(|t| t.starts_with("TargetSpec::Object("))
            && p.peek("Defined") == Some("ParentTarget")
            && p.has("CounterType")
            && !p.has("DividedAsYouChoose")
            && !p.has("Choices")
        {
            let code = p.peek("CounterType")?.to_string();
            if !matches!(code.as_str(), "ENERGY" | "POISON" | "RAD" | "Experience")
                && let Some(kind) = counter_kind(&code)
            {
                let num_raw = p.peek("CounterNum").unwrap_or("1").to_string();
                let amount = self.amount_or_count_ext(&num_raw)?;
                let mut probe = p.clone();
                probe.take("Defined");
                probe.take("CounterType");
                probe.take("CounterNum");
                probe.take("IsCurse");
                if probe.exhausted() {
                    *p = probe;
                    return Some(vec![format!(
                        "Effect::WithSecondTarget(&[Effect::AddCounter {{ kind: {kind}, amount: {amount} }}])"
                    )]);
                }
            }
        }
        None
    }

    pub(super) fn wave29_top_pox_repeat_each(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let mut probe = p.clone();
        probe.take("RepeatPlayers");
        let first_sub = probe.take("RepeatSubAbility")?;
        if !probe.exhausted() {
            return None;
        }
        let mut out = Vec::new();
        let mut cur = Some(first_sub);
        let mut steps = 0usize;
        while let Some(name) = cur.take() {
            steps += 1;
            if steps > 8 {
                return None;
            }
            let body = self.svars.get(name.trim())?.clone();
            let (s_api, mut sp) = Params::parse(&body)?;
            sp.drop_prose();
            if sp.take("Defined").as_deref() != Some("Player.IsRemembered") {
                return None;
            }
            cur = sp.take("SubAbility");
            match s_api.as_str() {
                "LoseLife" => {
                    let amt_raw = sp.take("LifeAmount")?;
                    if !sp.exhausted() {
                        return None;
                    }
                    let amt = self.wave29_top_recipient_fraction_amount(&amt_raw)?;
                    out.push(format!(
                        "Effect::LoseLife {{ amount: {amt}, target: PlayerRel::EachPlayer }}"
                    ));
                }
                "Discard" => {
                    if sp.take("Mode").as_deref() != Some("TgtChoose") {
                        return None;
                    }
                    let amt_raw = sp.take("NumCards")?;
                    if !sp.exhausted() {
                        return None;
                    }
                    let amt = self.wave29_top_recipient_fraction_amount(&amt_raw)?;
                    out.push(format!(
                        "Effect::DiscardAmountForPlayers {{ who: PlayerRel::EachPlayer, amount: {amt} }}"
                    ));
                }
                "Sacrifice" => {
                    let sac_valid = sp.take("SacValid")?;
                    let amt_raw = sp.take("Amount")?;
                    if !sp.exhausted() {
                        return None;
                    }
                    let filter_expr = self.filter_expr(&sac_valid)?;
                    let filter_name = self.body.filter_static("POX_SAC", &filter_expr);
                    let amt = self.wave29_top_recipient_fraction_amount(&amt_raw)?;
                    out.push(format!(
                        "Effect::SacrificeAmountForPlayers {{ who: PlayerRel::EachPlayer, filter: &{filter_name}, amount: {amt} }}"
                    ));
                }
                _ => return None,
            }
        }
        if out.len() < 2 {
            return None;
        }
        *p = probe;
        Some(out)
    }

    fn wave29_top_recipient_fraction_amount(&mut self, raw: &str) -> Option<String> {
        let def = self
            .svars
            .get(raw.trim())
            .map_or(raw.trim(), String::as_str)
            .trim()
            .to_string();
        let (lhs, rhs) = def.rsplit_once('/')?;
        let (divisor, round_up) = match rhs.trim() {
            "HalfDown" => (2u32, false),
            "HalfUp" => (2u32, true),
            "ThirdDown" => (3u32, false),
            "ThirdUp" => (3u32, true),
            _ => return None,
        };
        let base = match lhs.trim() {
            "PlayerCountRemembered$LifeTotal" => {
                "Amount::LifeTotal(PlayerRel::Recipient)".to_string()
            }
            "PlayerCountRemembered$CardsInHand" => {
                "Amount::HandSize(PlayerRel::Recipient)".to_string()
            }
            other => {
                let valid = other.strip_prefix("PlayerCountRemembered$Valid ")?;
                let stripped = valid.strip_suffix(".RememberedPlayerCtrl")?;
                let expr = self.filter_expr(stripped)?;
                let name = self.body.filter_static("POX_COUNT", &expr);
                format!("Amount::ControlledCount {{ who: PlayerRel::Recipient, filter: &{name} }}")
            }
        };
        if divisor == 2 {
            Some(format!(
                "Amount::Half {{ base: &{base}, round_up: {round_up} }}"
            ))
        } else {
            Some(format!("Amount::divided(&{base}, {divisor}, {round_up})"))
        }
    }
}
