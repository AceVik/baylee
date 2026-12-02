//! Wave 28 Lane 4 readers for damage, draw, discard-unless-type, and
//! attached prevention variants (`DealDamage` / `Draw` / `Discard` /
//! `PreventDamage` / `Amount`).
//!
//! 1. `Discard | Mode$ TgtChoose | UnlessType$ <valid>` (*Compulsive Research*,
//!    *Wrench Mind*, *Thirst for Knowledge*, *Bandit's Talent*, etc.) ->
//!    `Effect::PlayerMayPayCostOr` (wrapped in `Effect::RepeatEach` when the
//!    player spec is multi-seat) with `CostPart::Discard(&filter)` and fallback
//!    `Effect::DiscardForPlayers`.
//! 2. `PreventDamage | Defined$ Enchanted|Equipped` (!spell) (*Fylgja*) ->
//!    `Effect::PreventNextDamageToAttached`.
//! 3. `DealDamage | DamageSource$ OriginalHost` in granted abilities (*Blazing
//!    Torch*, *Ninja's Kunai*) -> `Effect::GrantorDealsDamage`.
//! 4. `DealDamage | ValidTgts$ Player | RememberTargets$ True` (*Kaya, Orzhov
//!    Usurper*) binding `Count$ValidExile Card.RememberedPlayerOwn` ->
//!    `Amount::CountOf { filter: &Filter::OwnedBy(PlayerRel::Chosen), zone: ZoneSel::ExileAll }`.
//! 5. Amount extensions:
//!    - `Count$ValidGraveyard <valid>$CardTypes` (*Lucid Dreams*, *Peer Past the
//!      Veil*) -> `Amount::DistinctCardTypesInZone`.
//!    - `Count$ValidHand Card.ActivePlayerCtrl` (including `/NMinus.<k>`, *Storm
//!      World*) -> `Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::HandActivePlayer }`.
//!    - `TargetedPlayer$TotalCommanderCastFromCommandZone` when the chain has a
//!      targeted player (*Commander's Insight*, including `/Plus.<rhs>`) ->
//!      `Amount::CommanderCasts(PlayerRel::Chosen)`.
//!    - `Count$CardCounters.ALL` on non-spell, non-delayed, untargeted chains
//!      (*Savanti Romero, Time's Exile*, *Herald of Ilharg*) ->
//!      `Amount::TotalCountersOnSubject`.

use std::collections::HashSet;

use super::{Params, Tx};

impl Tx<'_> {
    /// Returns `true` if `spec` (or any `SubAbility$`/`TrueSubAbility$`/
    /// `FalseSubAbility$` branch reachable within the same resolution) may
    /// populate `res.targets` with an object target.
    pub(super) fn wave28_tree_may_target_object(&self, root_spec: &str) -> bool {
        let mut seen: HashSet<String> = HashSet::new();
        let mut stack: Vec<String> = vec![root_spec.to_string()];
        while let Some(spec) = stack.pop() {
            let Some((_, p)) = Params::parse(&spec) else {
                return true;
            };
            if let Some(tgts) = p.peek("ValidTgts")
                && !matches!(tgts.trim(), "Player" | "Opponent" | "Player.Opponent")
            {
                return true;
            }
            for key in [
                "SubAbility",
                "TrueSubAbility",
                "FalseSubAbility",
                "ElseSubAbility",
                "UnlessSwitched",
            ] {
                if let Some(name) = p.peek(key) {
                    let trimmed = name.trim();
                    if seen.insert(trimmed.to_string())
                        && let Some(next_spec) = self.svars.get(trimmed)
                    {
                        stack.push(next_spec.clone());
                    }
                }
            }
        }
        false
    }

    /// Lowers `Discard | Mode$ TgtChoose | UnlessType$ <valid>` when there are
    /// no unmodeled modifiers (`Cost$`, `Optional$`, `RememberDiscarded$`,
    /// `AnyNumber$`, `RevealNumber$`, or `DiscardValid$`).
    pub(super) fn wave28_damage_draw_discard_unless_type(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
    ) -> Option<Vec<String>> {
        if p.peek("Mode") != Some("TgtChoose") || !p.has("UnlessType") {
            return None;
        }
        if p.has("Cost")
            || p.has("Optional")
            || p.has("OptionalDecider")
            || p.has("RememberDiscarded")
            || p.has("AnyNumber")
            || p.has("RevealNumber")
            || p.has("DiscardValid")
            || p.has("DiscardValidDesc")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Mode");
        probe.take("IsCurse");
        let unless_raw = probe.take("UnlessType")?;
        let raw_n = probe.take("NumCards").unwrap_or_else(|| "1".to_string());
        let n = self
            .plain_num(&raw_n)
            .and_then(|v| u8::try_from(v).ok())
            .filter(|&v| v >= 1)?;
        let who =
            self.wave11_player_of_line(probe.take("Defined").as_deref(), target, targets_a_player)?;
        if !probe.exhausted() {
            return None;
        }
        let expr = self.filter_expr_in_zone(&unless_raw, true)?;
        let filter_name = self.body.filter_static("DISCARD", &expr);
        *p = probe;
        if Self::is_single_player_rel(who) {
            Some(vec![format!(
                "Effect::PlayerMayPayCostOr {{ player: {who}, \
                 cost: &CostPart::Discard(&{filter_name}), \
                 effect: &Effect::DiscardForPlayers {{ who: {who}, count: {n} }} }}"
            )])
        } else {
            Some(vec![format!(
                "Effect::RepeatEach {{ players: {who}, effects: &[Effect::PlayerMayPayCostOr {{ \
                 player: PlayerRel::EventPlayer, \
                 cost: &CostPart::Discard(&{filter_name}), \
                 effect: &Effect::DiscardForPlayers {{ who: PlayerRel::EventPlayer, count: {n} }} }}] }}"
            )])
        }
    }

    /// Lowers `PreventDamage | Defined$ Enchanted|Equipped` on non-spell
    /// abilities (*Fylgja*) onto `Effect::PreventNextDamageToAttached`.
    pub(super) fn wave28_damage_draw_prevent_damage(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if self.on_a_spell
            || target.is_some()
            || !matches!(p.peek("Defined"), Some("Enchanted" | "Equipped"))
        {
            return None;
        }
        let mut probe = p.clone();
        probe.take("Defined");
        let raw_amount = probe.take("Amount")?;
        if !probe.exhausted() {
            return None;
        }
        let amount = self.amount_or_count_ext(&raw_amount)?;
        *p = probe;
        Some(vec![format!(
            "Effect::PreventNextDamageToAttached {{ amount: {amount} }}"
        )])
    }

    /// Captures single-player `RememberTargets$ True` on `DealDamage` so
    /// downstream `Count$ValidExile Card.RememberedPlayerOwn` expressions bind
    /// to `PlayerRel::Chosen` (*Kaya, Orzhov Usurper*).
    pub(super) fn wave28_damage_draw_prepare_deal_damage(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_a_player: bool,
        single_target: bool,
    ) {
        if p.peek("RememberTargets") == Some("True")
            && target == Some("TargetSpec::Player(PlayerRel::Chosen)")
            && targets_a_player
            && single_target
            && self.current_single_player_rel == Some("PlayerRel::Chosen")
            && !self.in_delayed
            && !p.has("Defined")
            && !p.has("RememberObjects")
        {
            p.take("RememberTargets");
            self.wave28_remembered_target_player = true;
        }
    }

    /// Lowers `DealDamage | DamageSource$ OriginalHost` in granted abilities
    /// (*Blazing Torch*, *Ninja's Kunai*) onto `Effect::GrantorDealsDamage`.
    pub(super) fn wave28_damage_draw_deal_damage_source(
        &mut self,
        damage_source: &str,
        no_prevention: bool,
        num_dmg: &str,
        to: &str,
    ) -> Option<String> {
        if damage_source != "OriginalHost" || self.on_a_spell || no_prevention {
            return None;
        }
        let in_granted_context = self.in_granted_trigger
            || self.svars.values().any(|body| {
                body.trim_start().starts_with("AB$") && body.contains("DamageSource$ OriginalHost")
            });
        if !in_granted_context {
            return None;
        }
        let amount = self.amount_or_count_ext(num_dmg)?;
        Some(format!(
            "Effect::GrantorDealsDamage {{ amount: {amount}, target: {to} }}"
        ))
    }

    /// Wave 28 Lane 4 amount/count extensions (`Count$ValidGraveyard ...$CardTypes`,
    /// `Count$ValidHand Card.ActivePlayerCtrl`,
    /// `TargetedPlayer$TotalCommanderCastFromCommandZone`, untargeted
    /// `Count$CardCounters.ALL`, `Count$ValidExile Card.RememberedPlayerOwn`,
    /// plus `/NMinus.<k>`, `/Plus.<rhs>`, etc.).
    pub(super) fn wave28_damage_draw_amount_ext(
        &mut self,
        raw: &str,
        resolved: &str,
    ) -> Option<String> {
        self.wave28_amount_expr(resolved, 0).or_else(|| {
            if raw.trim() == resolved.trim() {
                None
            } else {
                self.wave28_amount_expr(raw.trim(), 0)
            }
        })
    }

    fn wave28_amount_expr(&mut self, expr: &str, depth: u8) -> Option<String> {
        if depth >= 6 {
            return None;
        }
        let trimmed = expr.trim();
        let resolved = if let Some(var_name) = trimmed.strip_prefix("SVar$")
            && !var_name.contains('/')
        {
            self.svars
                .get(var_name.trim())
                .map_or(trimmed, String::as_str)
                .trim()
                .to_string()
        } else {
            self.svars
                .get(trimmed)
                .map_or(trimmed, String::as_str)
                .trim()
                .to_string()
        };
        if let Some(base) = self.wave28_count_base(&resolved) {
            return Some(base);
        }
        let (lhs, op) = resolved.split_once('/')?;
        let base = if let Some(inner) = self.wave28_count_base(lhs.trim()) {
            inner
        } else if let Some(var_name) = lhs.trim().strip_prefix("SVar$") {
            let var_name = var_name.trim();
            self.wave28_amount_expr(var_name, depth + 1)
                .or_else(|| self.amount_or_count(var_name))?
        } else {
            self.wave28_amount_expr(lhs.trim(), depth + 1)
                .or_else(|| self.amount_or_count(lhs.trim()))?
        };
        self.wave28_apply_op(&base, op.trim(), depth)
    }

    fn wave28_apply_op(&mut self, base: &str, op: &str, depth: u8) -> Option<String> {
        match op {
            "Twice" => Some(format!("Amount::Times {{ base: &{base}, factor: 2 }}")),
            "Thrice" => Some(format!("Amount::Times {{ base: &{base}, factor: 3 }}")),
            "HalfDown" => Some(format!("Amount::Half {{ base: &{base}, round_up: false }}")),
            "HalfUp" => Some(format!("Amount::Half {{ base: &{base}, round_up: true }}")),
            _ => {
                if let Some(rest) = op.strip_prefix("Plus.") {
                    let rest = rest.trim();
                    if let Ok(n) = rest.parse::<u32>() {
                        return Some(if n == 0 {
                            base.to_string()
                        } else {
                            format!("Amount::Plus {{ base: &{base}, offset: {n} }}")
                        });
                    }
                    let rhs = self
                        .wave28_amount_expr(rest, depth + 1)
                        .or_else(|| self.amount_or_count(rest))?;
                    return Some(format!("Amount::Sum {{ left: &{base}, right: &{rhs} }}"));
                }
                if let Some(n) = op
                    .strip_prefix("NMinus.")
                    .and_then(|s| s.trim().parse::<u32>().ok())
                {
                    return Some(format!(
                        "Amount::ConstantMinus {{ constant: {n}, subtract: &{base} }}"
                    ));
                }
                if let Some(n) = op
                    .strip_prefix("Minus.")
                    .and_then(|s| s.trim().parse::<u32>().ok())
                {
                    return Some(if n == 0 {
                        base.to_string()
                    } else {
                        format!("Amount::SaturatingSub {{ base: &{base}, subtract: {n} }}")
                    });
                }
                if let Some(n) = op
                    .strip_prefix("Times.")
                    .and_then(|s| s.trim().parse::<u32>().ok())
                    .filter(|&v| v >= 1)
                {
                    return Some(if n == 1 {
                        base.to_string()
                    } else {
                        format!("Amount::Times {{ base: &{base}, factor: {n} }}")
                    });
                }
                None
            }
        }
    }

    fn wave28_count_base(&self, expr: &str) -> Option<String> {
        if expr == "Count$ValidHand Card.ActivePlayerCtrl" {
            return Some(
                "Amount::CountOf { filter: &Filter::Any, zone: ZoneSel::HandActivePlayer }"
                    .to_string(),
            );
        }
        if expr == "TargetedPlayer$TotalCommanderCastFromCommandZone"
            && let Some(rel @ ("PlayerRel::Chosen" | "PlayerRel::FirstTargetPlayerOrController")) =
                self.current_single_player_rel
        {
            return Some(format!("Amount::CommanderCasts({rel})"));
        }
        if expr == "Count$CardCounters.ALL"
            && self.in_chain_resolution
            && !self.on_a_spell
            && !self.in_delayed
            && !self.current_object_target
            && !self.wave28_chain_has_object_target
            && (self.trigger_mode.is_some() || !self.cost_sacrifices_self)
        {
            return Some("Amount::TotalCountersOnSubject".to_string());
        }
        if expr == "Count$ValidExile Card.RememberedPlayerOwn"
            && self.wave28_remembered_target_player
        {
            return Some(
                "Amount::CountOf { filter: &Filter::OwnedBy(PlayerRel::Chosen), zone: ZoneSel::ExileAll }"
                    .to_string(),
            );
        }
        if let Some(rest) = expr.strip_prefix("Count$ValidGraveyard ") {
            let (raw_valid, suffix) = rest.split_once('$')?;
            if suffix.trim() != "CardTypes" {
                return None;
            }
            let inner = raw_valid.trim();
            if inner.is_empty() || inner.contains('$') {
                return None;
            }
            let (zone, cleaned) = Self::wave28_graveyard_zone_and_filter(inner)?;
            let filter_expr = self.filter_expr_in_zone(&cleaned, true)?;
            return Some(format!(
                "Amount::DistinctCardTypesInZone {{ zone: {zone}, filter: &{filter_expr} }}"
            ));
        }
        None
    }

    fn wave28_graveyard_zone_and_filter(inner: &str) -> Option<(&'static str, String)> {
        if inner.contains(',') {
            return None;
        }
        let Some((base, qual)) = inner.split_once('.') else {
            if inner.contains("Own") || inner.contains("Ctrl") {
                return None;
            }
            return Some(("ZoneSel::GraveyardAll", inner.to_string()));
        };
        let mut kept_you = false;
        let mut kept_opp = false;
        let mut kept = Vec::new();
        for atom in qual.split('+').map(str::trim).filter(|a| !a.is_empty()) {
            if atom == "YouOwn" {
                kept_you = true;
            } else if atom == "OppOwn" {
                kept_opp = true;
            } else if atom.contains("Own") || atom.contains("Ctrl") {
                return None;
            } else {
                kept.push(atom);
            }
        }
        let cleaned = if kept.is_empty() {
            base.trim().to_string()
        } else {
            format!("{}.{}", base.trim(), kept.join("+"))
        };
        match (kept_you, kept_opp) {
            (true, false) => Some(("ZoneSel::GraveyardYou", cleaned)),
            (false, true) => Some(("ZoneSel::GraveyardOpponents", cleaned)),
            (false, false) => Some(("ZoneSel::GraveyardAll", cleaned)),
            (true, true) => None,
        }
    }
}
