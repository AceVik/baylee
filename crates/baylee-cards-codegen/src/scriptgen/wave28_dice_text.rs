//! Wave 28 dice-rolling (`CR 706`), `K:CARDNAME ...` combat restrictions, and
//! rule-backed `Text:` header verification.

use super::{CardScript, Chain, Params, Tx, counter_kind};

fn all_spells_satisfy(out: &CardScript, pred: impl Fn(&[&str]) -> bool) -> bool {
    let spells: Vec<&str> = out
        .rules
        .iter()
        .filter(|(kind, spec)| *kind == 'A' && spec.trim_start().starts_with("SP$"))
        .map(|(_, spec)| spec.as_str())
        .collect();
    !spells.is_empty()
        && spells.iter().all(|spec| {
            let parts: Vec<&str> = spec.split(" | ").map(str::trim).collect();
            pred(&parts)
        })
}

#[allow(clippy::too_many_lines)]
fn text_segment_is_verified(out: &CardScript, seg: &str) -> bool {
    match seg {
        "Cast CARDNAME only during the declare blockers step."
        | "Cast this spell only during the declare blockers step." => {
            all_spells_satisfy(out, |ps| ps.contains(&"ActivationPhases$ Declare Blockers"))
        }
        "Cast CARDNAME only during combat after blockers are declared." => {
            all_spells_satisfy(out, |ps| {
                ps.contains(&"ActivationPhases$ Declare Blockers->EndCombat")
            })
        }
        "Cast CARDNAME only during combat before blockers are declared."
        | "Cast this spell only during combat before blockers are declared." => {
            all_spells_satisfy(out, |ps| {
                ps.contains(&"ActivationPhases$ BeginCombat->Declare Attackers")
            })
        }
        "Cast this spell only before blockers are declared." => all_spells_satisfy(out, |ps| {
            ps.contains(&"ActivationPhases$ Upkeep->Declare Attackers")
                && ps.contains(&"ActivationFirstCombat$ True")
        }),
        "Cast this spell only during the declare attackers step." => {
            all_spells_satisfy(out, |ps| {
                ps.contains(&"ActivationPhases$ Declare Attackers")
            })
        }
        "Cast this spell only during the declare attackers step and only if you've been attacked this step." => {
            all_spells_satisfy(out, |ps| {
                ps.contains(&"ActivationPhases$ Declare Attackers")
                    && ps.iter().any(|p| p.starts_with("CheckSVar$"))
            })
        }
        "Cast this spell only during an opponent's upkeep." => all_spells_satisfy(out, |ps| {
            ps.contains(&"ActivationPhases$ Upkeep") && ps.contains(&"OpponentTurn$ True")
        }),
        "Cast this spell only during your end step." => all_spells_satisfy(out, |ps| {
            ps.contains(&"ActivationPhases$ End of Turn") && ps.contains(&"PlayerTurn$ True")
        }),
        "Cast this spell only during your turn and only during combat." => {
            all_spells_satisfy(out, |ps| {
                ps.contains(&"ActivationPhases$ BeginCombat->EndCombat")
                    && ps.contains(&"PlayerTurn$ True")
            })
        }
        "Cast this spell only during combat on an opponent's turn." => {
            all_spells_satisfy(out, |ps| {
                ps.contains(&"ActivationPhases$ BeginCombat->EndCombat")
                    && ps.contains(&"OpponentTurn$ True")
            })
        }
        "Cast this spell only if you were dealt damage this turn by a red instant or sorcery spell." => {
            all_spells_satisfy(out, |ps| ps.iter().any(|p| p.starts_with("CheckSVar$")))
        }
        "X can't be 0." => all_spells_satisfy(out, |ps| {
            ps.iter().any(|p| {
                p.strip_prefix("Cost$")
                    .is_some_and(|c| c.split_whitespace().any(|tok| tok == "XMin1"))
            })
        }),
        "X can't be greater than the number of snow lands you control." => {
            all_spells_satisfy(out, |ps| ps.iter().any(|p| p.starts_with("XMax$")))
        }
        "{T}: Add {W}." => out.is_land && out.type_line.split_whitespace().any(|w| w == "Plains"),
        "{T}: Add {U}." => out.is_land && out.type_line.split_whitespace().any(|w| w == "Island"),
        "{T}: Add {B}." => out.is_land && out.type_line.split_whitespace().any(|w| w == "Swamp"),
        "{T}: Add {R}." => out.is_land && out.type_line.split_whitespace().any(|w| w == "Mountain"),
        "{T}: Add {G}." => out.is_land && out.type_line.split_whitespace().any(|w| w == "Forest"),
        "CARDNAME has echo X, where X is your life total." => {
            out.keywords.iter().any(|k| k.trim() == "Echo:X")
                && out
                    .svars
                    .get("X")
                    .is_some_and(|v| v.trim() == "Count$YourLifeTotal")
        }
        "If tapped for mana, Plains produce {R}, Islands produce {G}, Swamps produce {W}, Mountains produce {U}, and Forests produce {B} instead of any other type."
        | "If tapped for mana, Plains produce {R}, Swamps produce {G}, Mountains produce {W}, and Forests produce {B} instead of any other type." => {
            out.rules
                .iter()
                .any(|(k, s)| *k == 'R' && s.trim_start().starts_with("Event$ ProduceMana"))
        }
        "(Start the game with this conspiracy face up in the command zone.)" => {
            out.type_line.split_whitespace().any(|w| w == "Conspiracy")
        }
        "(An ongoing scheme remains face up until it's abandoned.)" => {
            out.type_line.split_whitespace().any(|w| w == "Scheme")
        }
        _ => false,
    }
}

/// Returns `true` iff every non-empty `\r\n`-separated clause of `Text:<raw_rest>`
/// is backed by a verified keyword, subtype, or rule line on `out`.
pub(super) fn text_line_is_verified(out: &CardScript, raw_rest: &str) -> bool {
    let segments: Vec<&str> = raw_rest
        .split(r"\r\n")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    !segments.is_empty()
        && segments
            .iter()
            .all(|seg| text_segment_is_verified(out, seg))
}

fn parse_contiguous_die_range(raw: &str) -> Option<(u8, u8)> {
    let s = raw.trim();
    if let Ok(n) = s.parse::<u8>() {
        return (n >= 1).then_some((n, n));
    }
    if let Some((lo_s, hi_s)) = s.split_once('-') {
        let lo = lo_s.trim().parse::<u8>().ok()?;
        let hi = hi_s.trim().parse::<u8>().ok()?;
        return (lo >= 1 && lo <= hi).then_some((lo, hi));
    }
    if s.contains(',') {
        let mut nums: Vec<u8> = s
            .split(',')
            .map(|part| part.trim().parse::<u8>().ok())
            .collect::<Option<Vec<_>>>()?;
        if nums.len() < 2 {
            return None;
        }
        nums.sort_unstable();
        if nums[0] < 1 {
            return None;
        }
        for pair in nums.windows(2) {
            if pair[0].checked_add(1) != Some(pair[1]) {
                return None;
            }
        }
        return Some((nums[0], *nums.last()?));
    }
    None
}

impl Tx<'_> {
    pub(super) fn wave28_try_cardname_keyword(&mut self, line: &str) -> bool {
        match line.trim() {
            "CARDNAME can't attack or block alone." => {
                self.body.abilities.push(Self::static_expr(
                    "Filter::This",
                    "Modifier::CantAttackUnlessCoAttackers { min_others: 1, filter: &Filter::Any }",
                ));
                self.body.abilities.push(Self::static_expr(
                    "Filter::This",
                    "Modifier::CantBlockUnlessCoBlockers { min_others: 1, filter: &Filter::Any }",
                ));
                true
            }
            "CARDNAME must be blocked by exactly one creature if able." => {
                self.body.abilities.push(Self::static_expr(
                    "Filter::This",
                    "Modifier::MustBeBlockedByAtLeastIfAble(1)",
                ));
                self.body.abilities.push(Self::static_expr(
                    "Filter::This",
                    "Modifier::MaxBlockers(1)",
                ));
                true
            }
            "CARDNAME can't attack unless a black or green creature also attacks." => {
                let filter_name = self.body.filter_static(
                    "CO_ATTACK",
                    "Filter::HasColor(ColorSet::from_slice(&[Color::Black, Color::Green]))",
                );
                self.body.abilities.push(Self::static_expr(
                    "Filter::This",
                    &format!(
                        "Modifier::CantAttackUnlessCoAttackers {{ min_others: 1, filter: &{filter_name} }}"
                    ),
                ));
                true
            }
            _ => false,
        }
    }

    pub(super) fn wave28_try_etb_dice_counters(&mut self, rest: &str) -> bool {
        let Some(svar_name) = rest.strip_prefix("Other:").map(str::trim) else {
            return false;
        };
        let Some(roll_body) = self.svars.get(svar_name).cloned() else {
            return false;
        };
        let Some((api, mut rp)) = Params::parse(&roll_body) else {
            return false;
        };
        if api != "RollDice" {
            return false;
        }
        rp.drop_prose();
        if !matches!(rp.take("ETB").as_deref(), None | Some("True"))
            || !matches!(rp.take("Defined").as_deref(), None | Some("You"))
        {
            return false;
        }
        let sides = match rp.take("Sides") {
            None => 6u8,
            Some(raw) => {
                let Some(n) = raw.trim().parse::<u8>().ok().filter(|&n| n >= 2) else {
                    return false;
                };
                n
            }
        };
        let count = match rp.take("Amount") {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => {
                let trimmed = raw.trim();
                if let Ok(n) = trimmed.parse::<u32>() {
                    if n == 0 {
                        return false;
                    }
                    format!("Amount::Fixed({n})")
                } else if self
                    .svars
                    .get(trimmed)
                    .is_some_and(|v| v.trim() == "Count$xPaid")
                    && self.has_x_mana_cost
                {
                    "Amount::X".to_string()
                } else {
                    return false;
                }
            }
        };
        let Some(res_var) = rp.take("ResultSVar") else {
            return false;
        };
        let Some(sub_name) = rp.take("SubAbility") else {
            return false;
        };
        if !rp.exhausted() {
            return false;
        }
        let Some(put_body) = self.svars.get(sub_name.trim()).cloned() else {
            return false;
        };
        let Some((put_api, mut pp)) = Params::parse(&put_body) else {
            return false;
        };
        if put_api != "PutCounter" {
            return false;
        }
        pp.drop_prose();
        if pp.take("Defined").as_deref() != Some("Self")
            || pp.take("ETB").as_deref() != Some("True")
            || pp.take("CounterNum").as_deref().map(str::trim) != Some(res_var.trim())
        {
            return false;
        }
        let Some(kind_code) = pp.take("CounterType") else {
            return false;
        };
        let Some(kind) = counter_kind(kind_code.trim()) else {
            return false;
        };
        if !pp.exhausted() {
            return false;
        }
        self.body.enter_modifiers.push(format!(
            "EnterModifier::WithDiceRollCounters {{ kind: {kind}, count: {count}, sides: {sides} }}"
        ));
        true
    }

    #[allow(clippy::too_many_lines)]
    pub(super) fn wave28_roll_dice_effect(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<Vec<String>> {
        if !matches!(p.take("Defined").as_deref(), None | Some("You")) {
            return None;
        }
        let sides = match p.take("Sides") {
            None => 6u8,
            Some(raw) => raw.trim().parse::<u8>().ok().filter(|&n| n >= 2)?,
        };
        let count = match p.take("Amount") {
            None => "Amount::Fixed(1)".to_string(),
            Some(raw) => self.amount_or_count_ext(&raw)?,
        };
        let (plain_mod, add_mod, sub_mod) = match p.take("Modifier") {
            None => (
                Some(0i8),
                "Amount::Fixed(0)".to_string(),
                "Amount::Fixed(0)".to_string(),
            ),
            Some(raw) => {
                let trimmed = raw.trim();
                if let Ok(m) = trimmed.parse::<i8>() {
                    let (a, s) = if m >= 0 {
                        (
                            format!("Amount::Fixed({m})"),
                            "Amount::Fixed(0)".to_string(),
                        )
                    } else {
                        (
                            "Amount::Fixed(0)".to_string(),
                            format!("Amount::Fixed({})", -i16::from(m)),
                        )
                    };
                    (Some(m), a, s)
                } else {
                    let def = self
                        .svars
                        .get(trimmed)
                        .map_or(trimmed, String::as_str)
                        .trim()
                        .to_string();
                    if let Some(pos_raw) = def.strip_suffix("/Negative") {
                        let sub_expr = self.amount_or_count_ext(pos_raw.trim())?;
                        if sub_expr.contains("Neg") {
                            return None;
                        }
                        (None, "Amount::Fixed(0)".to_string(), sub_expr)
                    } else {
                        let expr = self.amount_or_count_ext(trimmed)?;
                        if let Some(inner) = expr
                            .strip_prefix("Amount::Negated(&")
                            .and_then(|s| s.strip_suffix(')'))
                        {
                            (None, "Amount::Fixed(0)".to_string(), inner.to_string())
                        } else if !expr.contains("Neg") {
                            (None, expr, "Amount::Fixed(0)".to_string())
                        } else {
                            return None;
                        }
                    }
                }
            }
        };
        let even_odd = match p.take("EvenOddResults").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let max_rolls = match p.take("MaxRollsResults").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let different = match p.take("DifferentResults").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let use_highest = match p.take("UseHighestRoll").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let ignore_lower = match p.take("IgnoreLower").as_deref() {
            None | Some("0") => 0u8,
            Some("1") => 1u8,
            Some(_) => return None,
        };
        let use_diff = match p.take("UseDifferenceBetweenRolls").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(_) => return None,
        };
        if use_diff && (use_highest || ignore_lower > 0) {
            return None;
        }
        if ignore_lower == 1 && count != "Amount::Fixed(2)" {
            return None;
        }
        if use_diff && count != "Amount::Fixed(2)" {
            return None;
        }
        let mode = if use_diff {
            "DiceRollMode::Difference"
        } else if use_highest || ignore_lower == 1 {
            "DiceRollMode::Highest"
        } else {
            "DiceRollMode::Sum"
        };
        self.dice_even_odd = even_odd;
        self.dice_max_rolls = max_rolls;
        self.dice_different = different;

        let result_svar = p.take("ResultSVar");
        let table_replace = result_svar
            .as_deref()
            .map(|v| (v.trim(), "Count$LastDieRoll"));
        let table = match p.take("ResultSubAbilities") {
            None => None,
            Some(raw) => Some(self.parse_die_result_table_with_var(
                &raw,
                chain.target.as_deref(),
                table_replace,
            )?),
        };
        if let Some(sub_name) = sub.as_deref()
            && self.is_dummy_zero_mana_svar(sub_name)
        {
            *sub = None;
        }
        let roll_expr = if !even_odd
            && !max_rolls
            && !different
            && mode == "DiceRollMode::Sum"
            && let Some(modifier) = plain_mod
        {
            format!("Effect::RollDice {{ count: {count}, sides: {sides}, modifier: {modifier} }}")
        } else {
            format!(
                "Effect::RollDiceEx {{ count: {count}, sides: {sides}, \
                 add_modifier: {add_mod}, sub_modifier: {sub_mod}, mode: {mode} }}"
            )
        };
        let mut out = vec![roll_expr];
        let has_table = table.is_some();
        if let Some(branch_effect) = table {
            out.push(branch_effect);
        }
        if let Some(var) = result_svar
            && (sub.is_some() || !has_table)
        {
            let sub_name = sub.take()?;
            let body = self.svars.get(&sub_name)?.clone();
            let rewritten = self.rewrite_svar_placeholder(&body, var.trim(), "Count$LastDieRoll");
            let mut sub_chain = Chain {
                target: chain.target.clone(),
                ..Chain::default()
            };
            self.chain(&rewritten, &mut sub_chain)?;
            if sub_chain.target != chain.target {
                if chain.target.is_some() || sub_chain.second_target.is_some() {
                    return None;
                }
                chain.target = sub_chain.target;
                chain.target_up_to = sub_chain.target_up_to;
                chain.target_exact = sub_chain.target_exact;
                chain.target_range = sub_chain.target_range;
                chain.target_is_x = sub_chain.target_is_x;
            }
            if sub_chain.effects.is_empty() {
                return None;
            }
            out.extend(sub_chain.effects);
        }
        Some(out)
    }

    pub(super) fn wave28_dice_amount_ext(&self, trimmed: &str, resolved: &str) -> Option<String> {
        for cand in [trimmed, resolved] {
            match cand {
                "EvenResults" | "SVar$EvenResults" if self.dice_even_odd && !self.in_delayed => {
                    return Some("Amount::LastDiceEvenCount".to_string());
                }
                "OddResults" | "SVar$OddResults" if self.dice_even_odd && !self.in_delayed => {
                    return Some("Amount::LastDiceOddCount".to_string());
                }
                "MaxRolls" | "SVar$MaxRolls" if self.dice_max_rolls && !self.in_delayed => {
                    return Some("Amount::LastDiceMaxFaceCount".to_string());
                }
                "DifferentResults" | "SVar$DifferentResults"
                    if self.dice_different && !self.in_delayed =>
                {
                    return Some("Amount::LastDiceDistinctCount".to_string());
                }
                "TriggerCount$Result" | "TriggerCountMax$Result"
                    if self.trigger_mode.as_deref() == Some("RolledDieOnce") =>
                {
                    return Some("Amount::EventAmount".to_string());
                }
                "PlayerCountOpponents$HasPropertyDefending"
                    if matches!(
                        self.trigger_mode.as_deref(),
                        Some("Attacks" | "AttackersDeclared" | "AttackersDeclaredOneTarget")
                    ) =>
                {
                    return Some("Amount::OpponentsYouAreAttacking".to_string());
                }
                _ => {}
            }
            if !self.in_delayed
                && (self.on_a_spell || self.trigger_is_self || self.trigger_mode.is_none())
            {
                if matches!(
                    cand,
                    "Count$TotalManaSpent Treasure" | "Count$CastTotalManaSpent Treasure"
                ) {
                    return Some("Amount::TreasureManaSpent".to_string());
                }
                if let Some(kind) = cand
                    .strip_prefix("Count$CastTotalManaSpent ")
                    .and_then(super::lane_faults_entry::spent_mana_source)
                {
                    return Some(format!("Amount::ManaSpentFrom({kind})"));
                }
                if let Some(rest) = cand
                    .strip_prefix("Count$TotalManaSpent Treasure/Plus.")
                    .or_else(|| cand.strip_prefix("Count$CastTotalManaSpent Treasure/Plus."))
                    && let Ok(n) = rest.trim().parse::<u32>()
                {
                    return Some(if n == 0 {
                        "Amount::TreasureManaSpent".to_string()
                    } else {
                        format!("Amount::Plus {{ base: &Amount::TreasureManaSpent, offset: {n} }}")
                    });
                }
            }
        }
        None
    }

    pub(super) fn wave28_dice_svar_condition(&self, var: &str, cmp: &str) -> Option<String> {
        let trimmed = var.trim();
        let resolved = self
            .svars
            .get(trimmed)
            .map_or(trimmed, String::as_str)
            .trim();
        let left = match resolved {
            "MaxRolls" | "SVar$MaxRolls" if self.dice_max_rolls && !self.in_delayed => {
                "Amount::LastDiceMaxFaceCount"
            }
            "EvenResults" | "SVar$EvenResults" if self.dice_even_odd && !self.in_delayed => {
                "Amount::LastDiceEvenCount"
            }
            "OddResults" | "SVar$OddResults" if self.dice_even_odd && !self.in_delayed => {
                "Amount::LastDiceOddCount"
            }
            "DifferentResults" | "SVar$DifferentResults"
                if self.dice_different && !self.in_delayed =>
            {
                "Amount::LastDiceDistinctCount"
            }
            "TriggerCount$Result" | "TriggerCountMax$Result"
                if self.trigger_mode.as_deref() == Some("RolledDieOnce") =>
            {
                "Amount::EventAmount"
            }
            _ => return None,
        };
        let cmp = cmp.trim();
        if cmp.len() < 3 {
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
        let n = rhs_raw.trim().parse::<u32>().ok()?;
        Some(format!(
            "Condition::AmountCompare {{ left: &{left}, op: {op}, right: &Amount::Fixed({n}) }}"
        ))
    }

    pub(super) fn wave28_rolled_die_once_trigger(&mut self, p: &mut Params) -> Option<String> {
        let who = match p.take("ValidPlayer").as_deref() {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some(other) => return self.deny(format!("`RolledDieOnce` player `{other}`")),
        };
        let uses_sum = self
            .svars
            .values()
            .any(|v| v.contains("TriggerCount$Result"));
        let uses_max = self
            .svars
            .values()
            .any(|v| v.contains("TriggerCountMax$Result"));
        if uses_sum && uses_max {
            return self.deny("`RolledDieOnce` reading both sum and max results".to_string());
        }
        Some(format!(
            "Trigger::DiceRolledOnce {{ who: {who}, capture_max: {uses_max} }}"
        ))
    }

    pub(super) fn wave28_rolled_die_trigger(&mut self, p: &mut Params) -> Option<String> {
        let who = match p.take("ValidPlayer").as_deref() {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some(other) => return self.deny(format!("`RolledDie` player `{other}`")),
        };
        let natural_only = match p.take("Natural").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`RolledDie` `Natural$ {other}`")),
        };
        let sides = match p.take("ValidSides") {
            None => None,
            Some(raw) => {
                let Some(n) = raw.trim().parse::<u8>().ok().filter(|&n| n >= 2) else {
                    return self.deny(format!("`RolledDie` `ValidSides$ {raw}`"));
                };
                Some(n)
            }
        };
        let valid_result = p.take("ValidResult");
        if !natural_only && sides.is_none() {
            match valid_result.as_deref() {
                None => {
                    return Some(format!(
                        "Trigger::DieRolled {{ who: {who}, min_result: None }}"
                    ));
                }
                Some(raw) => {
                    if let Some(n) = raw.strip_prefix("GE").and_then(|s| s.parse::<u8>().ok()) {
                        return Some(format!(
                            "Trigger::DieRolled {{ who: {who}, min_result: Some({n}) }}"
                        ));
                    }
                }
            }
        }
        if valid_result.as_deref() == Some("Highest") {
            if !natural_only || sides.is_some() {
                return self.deny(
                    "`RolledDie` `ValidResult$ Highest` requires `Natural$ True` without `ValidSides$`"
                        .to_string(),
                );
            }
            return Some(format!("Trigger::DieRolledHighestNatural {{ who: {who} }}"));
        }
        let Some(raw) = valid_result else {
            return self.deny("`RolledDie` missing `ValidResult$`".to_string());
        };
        let Some((min, max)) = parse_contiguous_die_range(&raw) else {
            return self.deny(format!("`RolledDie` result `{raw}`"));
        };
        let sides_expr = sides.map_or_else(|| "None".to_string(), |n| format!("Some({n})"));
        Some(format!(
            "Trigger::DieRolledInRange {{ who: {who}, min: {min}, max: {max}, \
             sides: {sides_expr}, natural_only: {natural_only} }}"
        ))
    }
}
