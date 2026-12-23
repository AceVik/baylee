//! Wave 29 Lane 5 codegen rules: triggers, modal/counter conditions, unless
//! two-branch payments, spell/activation conditions, and `ReduceCost` `SVar`
//! checks. Every lowering maps strictly onto existing `baylee-cards-dsl` and
//! `baylee-engine` primitives with zero semantic approximations.

use std::collections::HashSet;

use super::CardScript;
use super::triggers::{DamageHeard, RelativePresent};
use super::{Bound, Chain, Params, Price, Tx, Unless, count_bound, counter_kind, keyword_const};

/// Paired `ChangesZone` GY-or-Cast-from-GY triggers on a face:
///
/// Primary: `T:Mode$ ChangesZone | Origin$ Graveyard | Destination$ Battlefield | ValidCard$ <V1> | Execute$ <E>`
/// Secondary: `T:Mode$ ChangesZone | Destination$ Battlefield | ValidCard$ <V2> | Execute$ <E> | Secondary$ True`
///
/// Paired only when every branch is owned/controlled by You so that
/// `Trigger::EntersBattlefieldFromGraveyardOrCast` is semantically exact for
/// both "entered from [your/a] graveyard" and "you cast it from [your/a]
/// graveyard" (CR 608.3a).
#[derive(Default)]
pub(super) struct PairedGyEtbState {
    /// `(primary_rule_idx, secondary_rule_idx, filter_valid)`
    pairs: Vec<(usize, usize, String)>,
    consumed_primaries: HashSet<usize>,
    consumed_secondaries: HashSet<usize>,
}

impl PairedGyEtbState {
    pub(super) fn detect(script: &CardScript) -> Self {
        let mut state = Self::default();
        let mut parsed_t: Vec<(usize, Params)> = Vec::new();
        for (idx, (kind, spec)) in script.rules.iter().enumerate() {
            if *kind != 'T' {
                continue;
            }
            if let Some((mode, mut p)) = Params::parse(spec)
                && mode == "ChangesZone"
            {
                p.drop_prose();
                parsed_t.push((idx, p));
            }
        }
        let mut used: HashSet<usize> = HashSet::new();
        for &(p_idx, ref p_params) in &parsed_t {
            if used.contains(&p_idx)
                || p_params.peek("Origin") != Some("Graveyard")
                || p_params.peek("Destination") != Some("Battlefield")
                || p_params.peek("Secondary") == Some("True")
            {
                continue;
            }
            let Some(p_valid) = p_params.peek("ValidCard") else {
                continue;
            };
            let Some(p_exec) = p_params.peek("Execute") else {
                continue;
            };
            let p_zone = p_params.peek("TriggerZones");
            let Some(&(s_idx, _)) = parsed_t.iter().find(|&&(s_idx, ref s_params)| {
                s_idx != p_idx
                    && !used.contains(&s_idx)
                    && s_params.peek("Origin").is_none()
                    && s_params.peek("Destination") == Some("Battlefield")
                    && s_params.peek("Secondary") == Some("True")
                    && s_params.peek("Execute") == Some(p_exec)
                    && s_params.peek("TriggerZones") == p_zone
                    && s_params
                        .peek("ValidCard")
                        .is_some_and(|s_valid| Self::matching_gy_cast_pair(p_valid, s_valid))
            }) else {
                continue;
            };
            used.insert(p_idx);
            used.insert(s_idx);
            state.pairs.push((p_idx, s_idx, p_valid.to_string()));
        }
        state
    }

    /// True when `primary` and `secondary` name the exact same set of
    /// controlled/owned branches, with `secondary` adding
    /// `+wasCastFromGraveyardByYou` or `+wasCastFromYourGraveyardByYou` to
    /// every branch.
    fn matching_gy_cast_pair(primary: &str, secondary: &str) -> bool {
        let p_alts: Vec<&str> = primary.split(',').map(str::trim).collect();
        let s_alts: Vec<&str> = secondary.split(',').map(str::trim).collect();
        if p_alts.is_empty() || p_alts.len() != s_alts.len() {
            return false;
        }
        for (&pa, &sa) in p_alts.iter().zip(s_alts.iter()) {
            let Some(stripped) = sa
                .strip_suffix("+wasCastFromYourGraveyardByYou")
                .or_else(|| sa.strip_suffix("+wasCastFromGraveyardByYou"))
            else {
                return false;
            };
            // `Card.Self+YouOwn` pairs with `Card.Self+wasCastFromYourGraveyardByYou`
            // (ownership is implied by "your graveyard" on `Self`).
            let matches_branch = stripped == pa
                || (pa == "Card.Self+YouOwn"
                    && stripped == "Card.Self"
                    && sa.ends_with("+wasCastFromYourGraveyardByYou"));
            if !matches_branch {
                return false;
            }
            // Soundness guard: every branch must be `Self` (entering under
            // your control) or explicitly `YouCtrl`, so caster == controller ==
            // `You` (CR 608.3a) and `was_from_graveyard()` matches 100%.
            // Additionally, `+wasCastFromYourGraveyardByYou` requires `YouOwn`
            // so an opponent's graveyard can never satisfy "your graveyard".
            let atoms: Vec<&str> = pa.split(['.', '+']).map(str::trim).collect();
            let controlled_by_you = atoms.contains(&"Self") || atoms.contains(&"YouCtrl");
            let own_ok =
                !sa.ends_with("+wasCastFromYourGraveyardByYou") || atoms.contains(&"YouOwn");
            if !controlled_by_you || !own_ok {
                return false;
            }
        }
        true
    }

    pub(super) fn all_consumed(&self) -> bool {
        self.pairs.iter().all(|(p, s, _)| {
            self.consumed_primaries.contains(p) && self.consumed_secondaries.contains(s)
        })
    }
}

impl Tx<'_> {
    pub(super) fn paired_gy_etb_all_consumed(&self) -> Option<()> {
        if self.paired_gy_etb.all_consumed() {
            Some(())
        } else {
            self.deny("unpaired graveyard-or-cast ETB trigger".to_string())
        }
    }

    /// Consumes the secondary line of a paired GY-or-Cast ETB trigger so only
    /// one combined `Trigger::EntersBattlefieldFromGraveyardOrCast` ability is
    /// emitted.
    pub(super) fn wave29_modal_mana_skip_paired_gy_secondary(&mut self, mode: &str) -> bool {
        if mode != "ChangesZone" {
            return false;
        }
        let Some(idx) = self.current_rule_idx else {
            return false;
        };
        if self.paired_gy_etb.pairs.iter().any(|&(_, s, _)| s == idx) {
            self.paired_gy_etb.consumed_secondaries.insert(idx);
            return true;
        }
        false
    }

    /// Lowers the primary line of a paired GY-or-Cast ETB trigger into
    /// `Trigger::EntersBattlefieldFromGraveyardOrCast(&filter)`.
    pub(super) fn wave29_modal_mana_paired_gy_primary(&mut self, p: &mut Params) -> Option<String> {
        let idx = self.current_rule_idx?;
        let valid = self
            .paired_gy_etb
            .pairs
            .iter()
            .find(|&&(prim, _, _)| prim == idx)?
            .2
            .clone();
        p.take("Origin");
        p.take("Destination");
        p.take("ValidCard");
        self.paired_gy_etb.consumed_primaries.insert(idx);
        let filter = self.wave29_modal_mana_self_or_filter(&valid)?;
        Some(format!(
            "Trigger::EntersBattlefieldFromGraveyardOrCast({filter})"
        ))
    }

    /// Builds a `&Filter` expression for a comma-separated list of battlefield
    /// alternatives that may contain `Card.Self` alongside other filters (e.g.
    /// `Card.Self,Creature.Other+YouCtrl` or `Card.Self+YouOwn`).
    fn wave29_modal_mana_self_or_filter(&mut self, valid: &str) -> Option<String> {
        let alts: Vec<&str> = valid
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if alts.is_empty() {
            return None;
        }
        let mut parts = Vec::with_capacity(alts.len());
        for alt in alts {
            if alt == "Card.Self" {
                parts.push("Filter::This".to_string());
            } else if alt == "Card.Self+YouOwn" || alt == "Card.YouOwn+Self" {
                parts.push(
                    "Filter::And(&[Filter::This, Filter::OwnedBy(PlayerRel::You)])".to_string(),
                );
            } else if alt.split(['.', '+']).any(|a| a.trim() == "Self") {
                return None;
            } else {
                parts.push(self.filter_expr(alt)?);
            }
        }
        if parts.iter().any(|part| part == "Filter::Any") {
            return Some("&Filter::Any".to_string());
        }
        let expr = if parts.len() == 1 {
            parts.remove(0)
        } else {
            format!("Filter::Or(&[{}])", parts.join(", "))
        };
        if expr == "Filter::This" {
            Some("&Filter::This".to_string())
        } else {
            Some(format!("&{}", self.body.filter_static("TRIGGER", &expr)))
        }
    }

    /// `T:Mode$ SpellCast` with `ValidActivatingPlayer$ Player.EnchantedBy` ->
    /// `Trigger::SpellCast(&Filter::And(&[..., Filter::ControlledByEnchantedPlayer]))`.
    pub(super) fn wave29_modal_mana_spell_cast_enchanted(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<String> {
        let enchants_player = self.body.abilities.iter().any(|a| {
            a.contains("Effect::AttachSelf { target: TargetSpec::AnyPlayer")
                || a.contains("Effect::AttachSelf { target: TargetSpec::Player(")
        });
        if !enchants_player
            || p.has("TargetsValid")
            || p.has("ActivatorThisTurnCast")
            || p.has("ValidSA")
        {
            return None;
        }
        let expr = if valid == "Card" {
            "Filter::ControlledByEnchantedPlayer".to_string()
        } else {
            let inner = self.filter_expr_in_zone(valid, true)?;
            format!("Filter::And(&[{inner}, Filter::ControlledByEnchantedPlayer])")
        };
        let filter = self.body.filter_static("TRIGGER", &expr);
        Some(format!("Trigger::SpellCast(&{filter})"))
    }

    /// Self `SpellCast` with `CheckSVar$ CastSA>Count$Adamant_1.<Color>.1.0` ->
    /// `Trigger::CastThisWithMana(ManaColor::<Color>)`.
    pub(super) fn wave29_modal_mana_self_spell_cast_adamant(p: &mut Params) -> Option<String> {
        let check = p.peek("CheckSVar")?;
        let rest = check.strip_prefix("CastSA>Count$Adamant_1.")?;
        let color_name = rest.strip_suffix(".1.0")?;
        let cmp = p.peek("SVarCompare");
        if !matches!(cmp, None | Some("GE1" | "EQ1")) {
            return None;
        }
        let color = Self::adamant_mana_color(color_name)?;
        p.take("CheckSVar");
        p.take("SVarCompare");
        Some(format!("Trigger::CastThisWithMana(ManaColor::{color})"))
    }

    fn adamant_mana_color(name: &str) -> Option<&'static str> {
        match name {
            "White" => Some("White"),
            "Blue" => Some("Blue"),
            "Black" => Some("Black"),
            "Red" => Some("Red"),
            "Green" => Some("Green"),
            "Colorless" => Some("Colorless"),
            _ => None,
        }
    }

    /// `T:Mode$ TurnFaceUp` on `Card.Self,<other>` (e.g.
    /// `Card.Self,Creature.Other+YouCtrl` or `Card.Self,Permanent.Other+YouCtrl`)
    /// -> `Trigger::TurnedFaceUpMatching(&Filter::Or(&[Filter::This, ...]))`.
    pub(super) fn wave29_modal_mana_turn_face_up_self_or(
        &mut self,
        p: &mut Params,
        zoned: bool,
        valid: &str,
    ) -> Option<String> {
        if !zoned || !valid.contains(',') || valid.contains("AttachedBy") {
            return None;
        }
        let filter = self.wave29_modal_mana_self_or_filter(valid)?;
        match p.take("Secondary").as_deref() {
            None | Some("True") => {}
            Some(other) => return self.deny(format!("`Secondary$ {other}`")),
        }
        Some(format!("Trigger::TurnedFaceUpMatching({filter})"))
    }

    /// `T:Mode$ CounterAdded` (two exact engine-backed shapes):
    /// 1. `ValidCard$ Card.Self | CounterType$ <K> | CounterAmount$ EQ<N>` (no
    ///    `ValidSource$`) -> `Trigger::CountersReach { kind, n }`.
    /// 2. `ValidCard$ <filter> | CounterType$ <K> | ActivationLimit$ 1` ->
    ///    `Trigger::CountersPlaced { filter, kind, by, first_this_turn: false }`
    ///    (with `once_per_turn = true`, per-counter and per-batch are identical).
    pub(super) fn wave29_modal_mana_counter_added_trigger(
        &mut self,
        p: &mut Params,
    ) -> Option<String> {
        match p.take("Secondary").as_deref() {
            None | Some("True") => {}
            Some(other) => return self.deny(format!("`Secondary$ {other}`")),
        }
        let valid = p.peek("ValidCard")?.to_string();
        let kind_code = p.peek("CounterType")?.to_string();
        let kind = counter_kind(&kind_code)?;

        // Shape 1: threshold reach on self (`CounterAmount$ EQ<N>`).
        if valid == "Card.Self"
            && !p.has("ValidSource")
            && let Some(amt_raw) = p.peek("CounterAmount")
            && let Some(n_str) = amt_raw.strip_prefix("EQ")
            && let Ok(n) = n_str.parse::<u8>()
            && n >= 1
        {
            p.take("ValidCard");
            p.take("CounterType");
            p.take("CounterAmount");
            return Some(format!("Trigger::CountersReach {{ kind: {kind}, n: {n} }}"));
        }

        // Shape 2: `ActivationLimit$ 1` collapses batch vs per-counter placement.
        if p.peek("ActivationLimit") != Some("1") || p.has("CounterAmount") {
            return None;
        }
        let by = match p.peek("ValidSource") {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some(_) => return None,
        };
        let filter = if valid == "Card.Self" {
            "&Filter::This".to_string()
        } else {
            let expr = self.filter_expr(&valid)?;
            format!("&{}", self.body.filter_static("TRIGGER", &expr))
        };
        p.take("ValidCard");
        p.take("CounterType");
        p.take("ValidSource");
        Some(format!(
            "Trigger::CountersPlaced {{ filter: {filter}, kind: {kind}, by: {by}, first_this_turn: false }}"
        ))
    }

    /// `T:Mode$ CounterRemoved | ValidCard$ Card.Self | CounterType$ <K> | NewCounterAmount$ 0`
    /// (in Exile or Battlefield) -> `Trigger::LastCounterRemoved { kind, by }`.
    pub(super) fn wave29_modal_mana_counter_removed_trigger(
        p: &mut Params,
        zoned: bool,
    ) -> Option<String> {
        if !zoned
            || p.peek("ValidCard") != Some("Card.Self")
            || p.peek("NewCounterAmount") != Some("0")
        {
            return None;
        }
        let kind_code = p.peek("CounterType")?.to_string();
        let kind = counter_kind(&kind_code)?;
        let by = match p.peek("ValidPlayer") {
            None | Some("Player") => "None",
            Some("You") => "Some(PlayerRel::You)",
            Some("Opponent" | "Player.Opponent") => "Some(PlayerRel::EachOpponent)",
            Some(_) => return None,
        };
        p.take("ValidCard");
        p.take("CounterType");
        p.take("NewCounterAmount");
        p.take("ValidPlayer");
        Some(format!(
            "Trigger::LastCounterRemoved {{ kind: {kind}, by: {by} }}"
        ))
    }

    /// `T:Mode$ DamageDone` with no `ValidSource$` and `ValidTarget$ Card.Self`:
    /// lowers to `Trigger::DealsDamageToObject { source: &Filter::Any, recipient: &Filter::This }`
    /// ONLY when noncombat, no `DamageAmount$`, and the `Execute$` chain never
    /// reads `TriggeredSource*` (since `event_player` is `None` for object
    /// damage targets).
    pub(super) fn wave29_modal_mana_damage_no_source(
        &self,
        p: &Params,
        target: Option<&str>,
        damage: DamageHeard,
    ) -> Option<String> {
        if damage != DamageHeard::Any
            || !matches!(target, Some("Card.Self" | "Creature.Self"))
            || p.has("DamageAmount")
        {
            return None;
        }
        let execute = p.peek("Execute")?;
        if self.svar_chain_mentions_triggered_source(execute) {
            return None;
        }
        Some(
            "Trigger::DealsDamageToObject { source: &Filter::Any, recipient: &Filter::This }"
                .to_string(),
        )
    }

    fn svar_chain_mentions_triggered_source(&self, start: &str) -> bool {
        self.svar_chain_mentions(start, "TriggeredSource")
    }

    /// Whether the ability in this svar, or one it leads to, names `word`.
    pub(super) fn svar_chain_mentions(&self, start: &str, word: &str) -> bool {
        let mut visited = HashSet::new();
        let mut stack = vec![start.trim().to_string()];
        while let Some(name) = stack.pop() {
            if !visited.insert(name.clone()) {
                continue;
            }
            let Some(body) = self.svars.get(&name) else {
                continue;
            };
            if body.contains(word) {
                return true;
            }
            if let Some((_, params)) = Params::parse(body) {
                for key in ["SubAbility", "Execute", "ConditionCheckSVar"] {
                    if let Some(next) = params.peek(key) {
                        stack.push(next.trim().to_string());
                    }
                }
            }
        }
        false
    }

    /// Trigger `CheckSVar$` conditions for Wave 29 Lane 5:
    /// - Self `SpellCast` with `CastSA>Count$Adamant_1.<Color>.0.1` ->
    ///   `ManaColorSpentToCast(<Color>) == 0`.
    /// - Self `SpellCast` with `Count$ThisTurnCast_Card.YouCtrl+!CastSaSource`
    ///   -> `SpellsCastThisTurn(You) >= 2`.
    /// - Shared `ReduceCost` / `ChangesZone` conditions (`MostProminentCreatureType`,
    ///   `OpponentHasNoCardsInHand`, `PlayerAttackedYouLastTurn`,
    ///   `AnyPlayerLifeAtMostHalfStarting`).
    pub(super) fn wave29_modal_mana_trigger_svar_condition(
        &self,
        mode: &str,
        trigger: &str,
        var: &str,
        cmp: &str,
    ) -> Option<String> {
        let trimmed = var.trim();
        if mode == "SpellCast" && trigger == "Trigger::SpellCast(&Filter::This)" {
            if let Some(rest) = trimmed.strip_prefix("CastSA>Count$Adamant_1.")
                && let Some(color_name) = rest.strip_suffix(".0.1")
                && matches!(cmp, "GE1" | "EQ1")
                && let Some(color) = Self::adamant_mana_color(color_name)
            {
                return Some(format!(
                    "Condition::AmountCompare {{ left: &Amount::ManaColorSpentToCast(ManaColor::{color}), op: AmountCmp::Equal, right: &Amount::Fixed(0) }}"
                ));
            }
            if let Some(body) = self.svars.get(trimmed)
                && body.trim() == "Count$ThisTurnCast_Card.YouCtrl+!CastSaSource"
                && cmp == "GE1"
            {
                return Some(
                    "Condition::AmountAtLeast(Amount::SpellsCastThisTurn(PlayerRel::You), 2)"
                        .to_string(),
                );
            }
        }
        if mode == "ChangesZone" {
            return self.wave29_modal_mana_svar_condition(trimmed, cmp);
        }
        None
    }

    /// Shared `SVar` condition lowering for `ReduceCost.CheckSVar` and trigger
    /// `CheckSVar$` clauses backed by existing `Condition` variants.
    pub(super) fn wave29_modal_mana_svar_condition(&self, var: &str, cmp: &str) -> Option<String> {
        let body = self
            .svars
            .get(var.trim())
            .map_or(var, String::as_str)
            .trim();
        if body == "PlayerCountOpponents$LowestCardsInHand" && cmp == "EQ0" {
            return Some("Condition::OpponentHasNoCardsInHand".to_string());
        }
        if body == "PlayerCountPlayers$HasPropertyattackedYouTheirLastTurn" && cmp == "GE1" {
            return Some("Condition::PlayerAttackedYouLastTurn".to_string());
        }
        if let Some(rest) = body.strip_prefix("PlayerCountPlayers$ConditionLE")
            && let Some(y_var) = rest.strip_suffix(" LifeTotal")
            && cmp == "GE1"
            && self.svars.get(y_var.trim()).is_some_and(|y| {
                y.trim()
                    == "PlayerCountDefinedPlayer.PlayerUID_RelativePlayerUID$StartingLife/HalfDown"
            })
        {
            return Some("Condition::AnyPlayerLifeAtMostHalfStarting".to_string());
        }
        if body == "Count$MostProminentCreatureType Creature.YouCtrl"
            && let Some(n_str) = cmp.strip_prefix("GE")
            && let Ok(n) = n_str.parse::<u32>()
            && n >= 2
        {
            return Some(format!("Condition::YouControlSharingCreatureType({n})"));
        }
        None
    }

    /// Activation `CheckSVar$` conditions for Wave 29 Lane 5:
    /// - `PlayerCountOpponents$HasPropertywasDealtNonCombatDamageThisTurn`
    /// - `PlayerCount$HasPropertyHasCardsInHand_Card_LE<n>`
    pub(super) fn wave29_modal_mana_activation_svar_condition(
        &self,
        var: &str,
        cmp: &str,
    ) -> Option<String> {
        let body = self
            .svars
            .get(var.trim())
            .map_or(var, String::as_str)
            .trim();
        if body == "PlayerCountOpponents$HasPropertywasDealtNonCombatDamageThisTurn" && cmp == "GE1"
        {
            return Some(
                "Condition::AmountAtLeast(Amount::NonCombatDamageDealtToOpponentsThisTurn, 1)"
                    .to_string(),
            );
        }
        if let Some(n_str) = body.strip_prefix("PlayerCount$HasPropertyHasCardsInHand_Card_LE")
            && cmp == "GE1"
            && let Ok(n) = n_str.parse::<u8>()
        {
            return Some(format!("Condition::APlayerHandSizeAtMost({n})"));
        }
        self.wave29_modal_mana_svar_condition(var, cmp)
    }

    /// Spell cast restriction `CheckSVar$ Count$FinishedUpkeepsThisTurn` beside
    /// `OpponentTurn$ True` ("Cast only during an opponent's turn after their
    /// upkeep step", CR 503–504).
    pub(super) fn wave29_modal_mana_spell_check_svar(
        probe: &mut Params,
        name: &str,
        clauses: &mut Vec<String>,
        claimed: &mut Vec<&'static str>,
    ) -> bool {
        if name.trim() != "Count$FinishedUpkeepsThisTurn" {
            return false;
        }
        if !matches!(probe.peek("SVarCompare"), None | Some("GE1")) {
            return false;
        }
        if probe.take("SVarCompare").is_some() {
            claimed.push("SVarCompare$");
        }
        clauses.push("Condition::Not(&Condition::BeforeStep(StepKind::Draw))".to_string());
        claimed.push("CheckSVar$");
        true
    }

    /// `PresentZone$ Hand | IsPresent$ Card.ActivePlayerCtrl` (without
    /// `PresentPlayer$`) -> compares `Amount::HandSize(PlayerRel::ActivePlayer)`.
    pub(super) fn wave29_modal_mana_active_player_hand_present(
        valid: &str,
        has_you: bool,
        compare: &str,
    ) -> Option<String> {
        if has_you || valid.trim() != "Card.ActivePlayerCtrl" {
            return None;
        }
        if let Some(eq_raw) = compare.strip_prefix("EQ") {
            let n: u32 = eq_raw.parse().ok()?;
            return Some(format!(
                "Condition::AmountCompare {{ left: &Amount::HandSize(PlayerRel::ActivePlayer), op: AmountCmp::Equal, right: &Amount::Fixed({n}) }}"
            ));
        }
        match count_bound(compare)? {
            Bound::AtLeast(n) if n >= 1 => Some(format!(
                "Condition::AmountAtLeast(Amount::HandSize(PlayerRel::ActivePlayer), {n})"
            )),
            Bound::AtMost(n) => Some(format!(
                "Condition::AmountCompare {{ left: &Amount::HandSize(PlayerRel::ActivePlayer), op: AmountCmp::AtMost, right: &Amount::Fixed({n}) }}"
            )),
            Bound::AtLeast(_) => None,
        }
    }

    /// Battlefield self-predicate `IsPresent$` clauses on triggers:
    /// - `Card.Self+counters_GE1_<KIND>` with `EQ0` -> `Not(CountersOnSelf(kind, 1))`
    /// - `Card.Self+with<KW>` with `EQ0` / `EQ1` / `GE1` -> `[Not(]SourceMatches(HasKeyword)[)]`
    /// - `Creature.Self` with `EQ0` / `EQ1` / `GE1` -> `[Not(]SourceMatches(CREATURE)[)]`
    pub(super) fn wave29_modal_mana_self_present_clause(
        p: &mut Params,
        valid: &str,
        compare: &str,
    ) -> RelativePresent {
        let trimmed = valid.trim();
        let negate = match compare {
            "EQ0" => true,
            "EQ1" | "GE1" => false,
            _ => return RelativePresent::NotApplicable,
        };
        let cond = if let Some(kind_code) = trimmed.strip_prefix("Card.Self+counters_GE1_") {
            let Some(kind) = counter_kind(kind_code) else {
                return RelativePresent::NotApplicable;
            };
            format!("Condition::CountersOnSelf({kind}, 1)")
        } else if let Some(kw_raw) = trimmed.strip_prefix("Card.Self+with") {
            let Some(kw_const) = keyword_const(kw_raw.trim()) else {
                return RelativePresent::NotApplicable;
            };
            format!("Condition::SourceMatches(&Filter::HasKeyword({kw_const}))")
        } else if trimmed == "Creature.Self" {
            "Condition::SourceMatches(&Filter::CREATURE)".to_string()
        } else {
            return RelativePresent::NotApplicable;
        };
        p.take("IsPresent");
        p.take("PresentZone");
        p.take("PresentCompare");
        let expr = if negate {
            format!("Condition::Not(&{cond})")
        } else {
            cond
        };
        RelativePresent::Matched(expr)
    }

    /// Conditional `Counter` effects:
    /// 1. `ConditionDefined$ Targeted | ConditionPresent$ Spell.<filter>` ->
    ///    `Effect::IfTargetMatches { filter: &<filter>, then: &[...] }`
    /// 2. Kicked CMC cap (`ConditionCheckSVar$ <Y> | ConditionSVarCompare$ LE<X>`
    ///    where `Y: Targeted$CardManaCost` and `X: Count$Kicked.<hi>.<lo>`) ->
    ///    `Effect::IfKicked { then: &[IfTargetMatches(CmcAtMost(hi))], otherwise: &[IfTargetMatches(CmcAtMost(lo))] }`
    pub(super) fn wave29_modal_mana_counter_effect(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        // Shape 1: `ConditionDefined$ Targeted | ConditionPresent$ Spell.<F>`
        if p.peek("ConditionDefined") == Some("Targeted")
            && p.peek("ConditionPresent").is_some()
            && matches!(p.peek("ConditionCompare"), None | Some("GE1" | "EQ1"))
            && target.is_some_and(|t| t.starts_with("TargetSpec::Spell("))
        {
            let raw_present = p.peek("ConditionPresent")?.trim().to_string();
            let rest = raw_present.strip_prefix("Spell.")?;
            let filter_spec = format!("Card.{rest}");
            let filter_expr = self.filter_expr_in_zone(&filter_spec, true)?;
            let filter_ref = format!("&{}", self.body.filter_static("COND", &filter_expr));
            p.take("ConditionDefined");
            p.take("ConditionPresent");
            p.take("ConditionCompare");
            let inner = self.wave18c_counter_effect(p, target, targets_here, true)?;
            return Some(vec![format!(
                "Effect::IfTargetMatches {{ filter: {filter_ref}, then: &[{}] }}",
                inner.join(", ")
            )]);
        }

        // Shape 2: kicked CMC cap (`Prohibit`).
        if self.has_single_kicker
            && target.is_some_and(|t| t.starts_with("TargetSpec::Spell("))
            && let Some(y_var) = p.peek("ConditionCheckSVar").map(str::to_string)
            && let Some(cmp_raw) = p.peek("ConditionSVarCompare").map(str::to_string)
            && let Some(x_var) = cmp_raw.strip_prefix("LE")
            && self.svars.get(y_var.trim()).map(String::as_str) == Some("Targeted$CardManaCost")
            && let Some(x_body) = self.svars.get(x_var.trim()).map(String::as_str)
            && let Some(rest) = x_body.trim().strip_prefix("Count$Kicked.")
            && let Some((hi_s, lo_s)) = rest.split_once('.')
            && let (Ok(hi), Ok(lo)) = (hi_s.parse::<u8>(), lo_s.parse::<u8>())
        {
            p.take("ConditionCheckSVar");
            p.take("ConditionSVarCompare");
            let inner = self.wave18c_counter_effect(p, target, targets_here, true)?;
            let inner_list = inner.join(", ");
            return Some(vec![format!(
                "Effect::IfKicked {{ then: &[Effect::IfTargetMatches {{ filter: &Filter::CmcAtMost({hi}), then: &[{inner_list}] }}], otherwise: &[Effect::IfTargetMatches {{ filter: &Filter::CmcAtMost({lo}), then: &[{inner_list}] }}] }}"
            )]);
        }

        self.wave18c_counter_effect(p, target, targets_here, true)
    }

    /// Parses `UnlessColor$` for repeated colored mana payments (`Cyclone`:
    /// `UnlessCost$ Y | UnlessColor$ G | UnlessPayer$ You`).
    pub(super) fn wave29_modal_mana_unless_color_price(
        &mut self,
        raw_cost: &str,
        p: &mut Params,
    ) -> Option<Price> {
        let color = p.peek("UnlessColor")?.trim().to_string();
        if !matches!(color.as_str(), "W" | "U" | "B" | "R" | "G" | "C") {
            return None;
        }
        let times = super::atoms::amount(raw_cost, self.svars, self.has_x)?;
        p.take("UnlessColor");
        Some(Price::RepeatedMana {
            each: format!("{{{color}}}"),
            times,
        })
    }

    /// Lowers two-branch `UnlessResolveSubs$` (`WhenPaid` with `!switched` or
    /// `WhenNotPaid` with `switched`) into `PlayerMayPayThenElse` or
    /// `PlayerMayPayManaEachThenElse`.
    pub(super) fn wave29_modal_mana_unless_then_else(
        &mut self,
        unless: Unless,
        effects: &[String],
        sub: &mut Option<String>,
        chain: &mut Chain,
    ) -> Option<String> {
        let Unless {
            payer,
            price,
            switched,
            ..
        } = unless;
        if payer == "ANY_PLAYER" {
            return self.deny("a two-branch unless-cost paid by `Player`".to_string());
        }
        let mut sub_effects = Vec::new();
        self.append_unless_subs(sub, chain, &mut sub_effects)?;
        if effects.is_empty() || sub_effects.is_empty() {
            return self.deny("a two-branch unless-cost with an empty branch".to_string());
        }
        let (paid_list, unpaid_list) = if switched {
            (effects.join(", "), sub_effects.join(", "))
        } else {
            (sub_effects.join(", "), effects.join(", "))
        };
        match price {
            Price::Generic(mana) => Some(format!(
                "Effect::PlayerMayPayThenElse {{ player: {payer}, mana: {mana}, paid: &[{paid_list}], unpaid: &[{unpaid_list}] }}"
            )),
            Price::Printed(cost) => Some(format!(
                "Effect::PlayerMayPayManaEachThenElse {{ player: {payer}, each: mana!(\"{cost}\"), times: Amount::Fixed(1), paid: &[{paid_list}], unpaid: &[{unpaid_list}] }}"
            )),
            Price::RepeatedMana { each, times } => Some(format!(
                "Effect::PlayerMayPayManaEachThenElse {{ player: {payer}, each: mana!(\"{each}\"), times: {times}, paid: &[{paid_list}], unpaid: &[{unpaid_list}] }}"
            )),
            Price::Together(price) => Some(price.effect(payer, &paid_list, &unpaid_list)),
            Price::ItsManaCost => self.deny("the source's own mana cost, paid or not".to_string()),
            Price::Part(part) => match super::lane_faults::Together::of_one(&part) {
                Some(price) => Some(price.effect(payer, &paid_list, &unpaid_list)),
                None => self.deny(format!(
                    "`UnlessResolveSubs$ {}`",
                    if switched { "WhenNotPaid" } else { "WhenPaid" }
                )),
            },
        }
    }
}
