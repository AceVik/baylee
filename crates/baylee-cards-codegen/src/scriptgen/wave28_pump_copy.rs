//! Wave 28 Lane 3 helpers for `CopyPermanent` / `Clone` modifiers (`WithCountersType$`,
//! parameterized `AddKeywords$`, `AddTriggers$`, `AddStaticAbilities$`, `AddAbilities$`,
//! `AddSVars$`) and `Pump` parameter wrappers (`IfDesc$`, `Optional$`, `ConditionPlayerTurn$`,
//! `ConditionPresent2$`, `ValidCard$ Card.Self`, `ThisDefinedAndTgts$ Self`).

use std::collections::{BTreeSet, VecDeque};

use super::{Params, Tx, counter_kind, keyword_const};

impl Tx<'_> {
    /// Handle parameterized `AddKeywords$` on `CopyPermanent` / `Clone` (`Toxic:N`, `Ward:N`,
    /// `Crew:N`, `Equip:<cost>`, `Protection from ...`) alongside standard keyword bits.
    pub(super) fn wave28_copy_mods_pre(
        &mut self,
        p: &mut Params,
        mods: &mut Vec<String>,
    ) -> Option<()> {
        let Some(raw) = p.take("AddKeywords") else {
            return Some(());
        };
        for word in raw.split('&').map(str::trim).filter(|w| !w.is_empty()) {
            if let Some(kw) = keyword_const(word) {
                mods.push(format!("CopyMod::AddKeyword({kw})"));
            } else if let Some(rest) = word.strip_prefix("Toxic:")
                && !rest.contains(':')
                && let Ok(n) = rest.trim().parse::<u8>()
            {
                let ab = self.body.ability_static(
                    "COPY_TOXIC_",
                    &format!("AbilityDef::Toxic {{ poison: {n} }}"),
                );
                mods.push(format!("CopyMod::GrantAbility(&{ab})"));
            } else if let Some(rest) = word.strip_prefix("Ward:")
                && !rest.contains(':')
                && let Ok(n) = rest.trim().parse::<u16>()
                && n <= 10
            {
                let ab = self
                    .body
                    .ability_static("COPY_WARD_", &format!("AbilityDef::Ward {{ mana: {n} }}"));
                mods.push(format!("CopyMod::GrantAbility(&{ab})"));
            } else if let Some(rest) = word.strip_prefix("Crew:")
                && !rest.contains(':')
                && let Ok(n) = rest.trim().parse::<u8>()
            {
                let ab = self
                    .body
                    .ability_static("COPY_CREW_", &format!("crew!({n})"));
                mods.push(format!("CopyMod::GrantAbility(&{ab})"));
            } else if let Some(rest) = word.strip_prefix("Equip:")
                && !rest.contains(':')
                && let Some(cost) = self.cost_expr(rest.trim())
                && cost != "Cost::TAP"
                && !cost.contains("TapSelf")
            {
                let ab = self
                    .body
                    .ability_static("COPY_EQUIP_", &format!("equip!({cost})"));
                mods.push(format!("CopyMod::GrantAbility(&{ab})"));
            } else if word.starts_with("Protection from ")
                && let Some(expr) = self.protection_filter(word)
            {
                let prot = self.body.filter_static("PROT", &expr);
                let ab = self.body.ability_static(
                    "COPY_PROT_",
                    &format!("static_ability!(Filter::This, Modifier::ProtectionFrom(&{prot}))"),
                );
                mods.push(format!("CopyMod::GrantAbility(&{ab})"));
            } else {
                return None;
            }
        }
        Some(())
    }

    /// Lower extended `CopyPermanent` / `Clone` modifiers after `copy_mods_extra`:
    /// - `WithCountersType$` (+ fixed or `X` `WithCountersAmount$`) on token copies
    /// - `AddTriggers$` / `AddStaticAbilities$` / `AddAbilities$` -> `CopyMod::GrantAbility`
    /// - `AddSVars$` when every listed `SVar` belongs to a compiled granted ability or the
    ///   resolving `KeepResolvingAbility` chain.
    pub(super) fn wave28_copy_mods_post(
        &mut self,
        p: &mut Params,
        allow_keep_self_name: bool,
        mods: &mut Vec<String>,
    ) -> Option<()> {
        if let Some(raw_kind) = p.peek("WithCountersType") {
            if allow_keep_self_name {
                return None;
            }
            let kind = counter_kind(raw_kind.trim())?;
            let counter_mod = match p.peek("WithCountersAmount") {
                None => format!("CopyMod::AddCounter({kind}, 1)"),
                Some(raw)
                    if let Ok(n) = raw.trim().parse::<u16>()
                        && n >= 1 =>
                {
                    format!("CopyMod::AddCounter({kind}, {n})")
                }
                Some(raw)
                    if raw.trim() == "X"
                        && self.has_x
                        && self
                            .svars
                            .get("X")
                            .is_some_and(|v| v.trim() == "Count$xPaid") =>
                {
                    format!("CopyMod::AddCounterX({kind})")
                }
                Some(_) => return None,
            };
            p.take("WithCountersType");
            p.take("WithCountersAmount");
            mods.push(counter_mod);
        }

        let mut granted_seeds: Vec<String> = Vec::new();
        if let Some(raw) = p.take("AddTriggers") {
            for name in raw
                .split([',', '&'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let expr = self.wave28_compile_copy_trigger(name)?;
                let ab = self.body.ability_static("COPY_TRIG_", &expr);
                mods.push(format!("CopyMod::GrantAbility(&{ab})"));
                granted_seeds.push(name.to_string());
            }
        }
        if let Some(raw) = p.take("AddStaticAbilities") {
            for name in raw
                .split([',', '&'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let exprs = self.wave28_compile_copy_static(name)?;
                for expr in exprs {
                    let ab = self.body.ability_static("COPY_STATIC_", &expr);
                    mods.push(format!("CopyMod::GrantAbility(&{ab})"));
                }
                granted_seeds.push(name.to_string());
            }
        }
        if let Some(raw) = p.take("AddAbilities") {
            for name in raw
                .split([',', '&'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let expr = self.wave28_compile_copy_activated(name)?;
                let ab = self.body.ability_static("COPY_ACT_", &expr);
                mods.push(format!("CopyMod::GrantAbility(&{ab})"));
                granted_seeds.push(name.to_string());
            }
        }
        if let Some(raw) = p.peek("AddSVars") {
            let listed: Vec<&str> = raw
                .split([',', '&'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            if !listed.is_empty() {
                let mut allowed = self.wave28_collect_reachable_svars(&granted_seeds);
                if mods.iter().any(|m| m == "CopyMod::KeepResolvingAbility") {
                    allowed.extend(self.wave28_resolving_clone_chain_svars(&listed));
                }
                if listed
                    .iter()
                    .all(|name| self.svars.contains_key(*name) && allowed.contains(*name))
                {
                    p.take("AddSVars");
                }
            }
        }
        Some(())
    }

    fn wave28_compile_copy_trigger(&mut self, name: &str) -> Option<String> {
        let line = self.svars.get(name)?.clone();
        if !line.trim_start().starts_with("Mode$") {
            return None;
        }
        let prev_abilities_len = self.body.abilities.len();
        let prev_statics_len = self.body.statics.len();
        let prev_trigger_mode = self.trigger_mode.take();
        let prev_trigger_is_self = std::mem::replace(&mut self.trigger_is_self, false);
        let prev_is_etb_self_trigger = std::mem::replace(&mut self.is_etb_self_trigger, false);
        let prev_trigger_self_etb_kicked =
            std::mem::replace(&mut self.trigger_self_etb_kicked, false);
        let prev_trigger_changes_zone_to_graveyard =
            std::mem::replace(&mut self.trigger_changes_zone_to_graveyard, false);
        let prev_trigger_changes_zone_to_graveyard_or_exile =
            std::mem::replace(&mut self.trigger_changes_zone_to_graveyard_or_exile, false);
        let prev_trigger_blocks_creature =
            std::mem::replace(&mut self.trigger_blocks_creature, false);
        let prev_trigger_becomes_blocked =
            std::mem::replace(&mut self.trigger_becomes_blocked, false);
        let prev_in_graveyard_trigger = std::mem::replace(&mut self.in_graveyard_trigger, false);
        let prev_damage_trigger_binds_source =
            std::mem::replace(&mut self.damage_trigger_binds_source, false);
        let prev_damage_trigger_binds_player =
            std::mem::replace(&mut self.damage_trigger_binds_player, false);
        let prev_damage_trigger_is_combat =
            std::mem::replace(&mut self.damage_trigger_is_combat, false);
        let prev_damage_trigger_source_is_attached =
            std::mem::replace(&mut self.damage_trigger_source_is_attached, false);
        let prev_block_line = self.block_line.take();
        let prev_block_half = self.block_half.take();
        let prev_block_one = std::mem::replace(&mut self.block_line_one_or_more, false);
        let prev_on_a_spell = std::mem::replace(&mut self.on_a_spell, false);
        let prev_in_granted_trigger = std::mem::replace(&mut self.in_granted_trigger, true);
        let ok = self.triggered(&line);
        self.in_granted_trigger = prev_in_granted_trigger;
        self.on_a_spell = prev_on_a_spell;
        self.trigger_mode = prev_trigger_mode;
        self.trigger_is_self = prev_trigger_is_self;
        self.is_etb_self_trigger = prev_is_etb_self_trigger;
        self.trigger_self_etb_kicked = prev_trigger_self_etb_kicked;
        self.trigger_changes_zone_to_graveyard = prev_trigger_changes_zone_to_graveyard;
        self.trigger_changes_zone_to_graveyard_or_exile =
            prev_trigger_changes_zone_to_graveyard_or_exile;
        self.trigger_blocks_creature = prev_trigger_blocks_creature;
        self.trigger_becomes_blocked = prev_trigger_becomes_blocked;
        self.in_graveyard_trigger = prev_in_graveyard_trigger;
        self.damage_trigger_binds_source = prev_damage_trigger_binds_source;
        self.damage_trigger_binds_player = prev_damage_trigger_binds_player;
        self.damage_trigger_is_combat = prev_damage_trigger_is_combat;
        self.damage_trigger_source_is_attached = prev_damage_trigger_source_is_attached;
        let block_ok =
            ok.is_some() && self.block_line.is_none() && self.block_halves_paired().is_some();
        self.block_line = prev_block_line;
        self.block_half = prev_block_half;
        self.block_line_one_or_more = prev_block_one;
        if !block_ok || self.body.abilities.len() != prev_abilities_len + 1 {
            self.body.abilities.truncate(prev_abilities_len);
            self.body.statics.truncate(prev_statics_len);
            return None;
        }
        let ability_expr = self.body.abilities.pop()?;
        if !ability_expr.starts_with("triggered!(")
            && !ability_expr.starts_with("modal_triggered!(")
        {
            self.body.statics.truncate(prev_statics_len);
            return None;
        }
        Some(ability_expr)
    }

    fn wave28_compile_copy_static(&mut self, name: &str) -> Option<Vec<String>> {
        let line = self.svars.get(name)?.clone();
        if !line.trim_start().starts_with("Mode$") {
            return None;
        }
        let prev_abilities_len = self.body.abilities.len();
        let prev_statics_len = self.body.statics.len();
        let prev_block_line = self.block_line.take();
        let ok = match self.try_extra_static(&line) {
            super::saga_ward_convoke::ExtraOutcome::Handled(res) => res,
            super::saga_ward_convoke::ExtraOutcome::Pass => self.static_ability(&line),
        };
        let block_seen = self.block_line.is_some();
        self.block_line = prev_block_line;
        if ok.is_none() || block_seen || self.body.abilities.len() <= prev_abilities_len {
            self.body.abilities.truncate(prev_abilities_len);
            self.body.statics.truncate(prev_statics_len);
            return None;
        }
        let emitted = self.body.abilities.split_off(prev_abilities_len);
        if emitted
            .iter()
            .any(|expr| !expr.starts_with("static_ability!("))
        {
            self.body.statics.truncate(prev_statics_len);
            return None;
        }
        Some(emitted)
    }

    fn wave28_compile_copy_activated(&mut self, name: &str) -> Option<String> {
        let line = self.svars.get(name)?.clone();
        if !line.trim_start().starts_with("AB$") {
            return None;
        }
        let prev_on_a_spell = std::mem::replace(&mut self.on_a_spell, false);
        let parsed = self.parse_activated_spec(&line, false, false);
        self.on_a_spell = prev_on_a_spell;
        let parsed = parsed?;
        if parsed.non_battlefield_zone {
            return None;
        }
        Some(parsed.ability_expr)
    }

    fn wave28_collect_reachable_svars(&self, seeds: &[String]) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut queue = VecDeque::new();
        for seed in seeds {
            if seen.insert(seed.clone()) {
                queue.push_back(seed.clone());
            }
        }
        while let Some(name) = queue.pop_front() {
            let Some(body) = self.svars.get(&name) else {
                continue;
            };
            let Some((_, params)) = Params::parse(body) else {
                continue;
            };
            for (_, val) in params.entries {
                for tok in val.split([',', '&', ' ']).map(str::trim) {
                    let clean = tok.trim_start_matches(['+', '-']);
                    if !clean.is_empty()
                        && self.svars.contains_key(clean)
                        && seen.insert(clean.to_string())
                    {
                        queue.push_back(clean.to_string());
                    }
                }
            }
        }
        seen
    }

    /// Collect `SVars` that form a single `SubAbility$` chain leading into a `Clone` `SVar`,
    /// used when `GainThisAbility$ True` (`CopyMod::KeepResolvingAbility`) also lists the
    /// resolving ability's sub-ability `SVars` in `AddSVars$`.
    fn wave28_resolving_clone_chain_svars(&self, listed: &[&str]) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for &start in listed {
            let mut chain_nodes = Vec::new();
            let mut cursor = Some(start.to_string());
            let mut saw_clone = false;
            let mut visited = BTreeSet::new();
            while let Some(cur) = cursor.take() {
                if !visited.insert(cur.clone()) {
                    break;
                }
                let Some(body) = self.svars.get(&cur) else {
                    break;
                };
                let Some((api, params)) = Params::parse(body) else {
                    break;
                };
                chain_nodes.push(cur);
                if api == "Clone" {
                    saw_clone = true;
                }
                cursor = params.peek("SubAbility").map(|s| s.trim().to_string());
            }
            if saw_clone {
                out.extend(chain_nodes);
            }
        }
        out
    }

    /// Pre-wrapper for `copy_permanent_effect` handling multi-color `ConditionManaSpent$`
    /// and `ConditionManaNotSpent$` (`Mythos of Illuna`).
    pub(super) fn wave28_copy_permanent_pre(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        targets_here: bool,
        targets_a_player: bool,
    ) -> Option<Vec<String>> {
        if !(self.on_a_spell || self.is_etb_self_trigger) {
            return None;
        }
        let (key, negate) = if p.has("ConditionManaNotSpent") {
            ("ConditionManaNotSpent", true)
        } else if let Some(raw) = p.peek("ConditionManaSpent")
            && raw.split_whitespace().count() >= 2
        {
            ("ConditionManaSpent", false)
        } else {
            return None;
        };
        let raw = p.peek(key)?;
        let mut colors = Vec::new();
        for tok in raw.split_whitespace() {
            let color = super::mana_color_const(tok)?;
            if colors.contains(&color) {
                return None;
            }
            colors.push(color);
        }
        if colors.is_empty() {
            return None;
        }
        let mut probe = p.clone();
        probe.take(key);
        probe.take("ConditionDescription");
        let effs =
            self.copy_permanent_effect(&mut probe, target, targets_here, targets_a_player)?;
        if effs.is_empty() {
            return None;
        }
        let base_cond = if colors.len() == 1 {
            format!(
                "Condition::AmountAtLeast(Amount::ManaColorSpentToCast({}), 1)",
                colors[0]
            )
        } else {
            let clauses: Vec<String> = colors
                .iter()
                .map(|c| format!("Condition::AmountAtLeast(Amount::ManaColorSpentToCast({c}), 1)"))
                .collect();
            format!("Condition::All(&[{}])", clauses.join(", "))
        };
        let cond = if negate {
            let cond_static = self.body.condition_static("MANA_COND", &base_cond);
            format!("Condition::Not(&{cond_static})")
        } else {
            base_cond
        };
        *p = probe;
        Some(vec![format!(
            "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
            effs.join(", ")
        )])
    }

    /// Recognize an exact "If this permanent would leave the battlefield, exile it instead"
    /// replacement `SVar` (`Event$ Moved | ActiveZones$ Battlefield | Origin$ Battlefield |
    /// ValidCard$ Card.Self | [ExcludeDestination$ Exile] | ReplaceWith$ <exile>`).
    pub(super) fn wave28_leave_battlefield_exile_replacement(&self, name: &str) -> bool {
        let Some(body) = self.svars.get(name.trim()) else {
            return false;
        };
        if !body.trim_start().starts_with("Event$") {
            return false;
        }
        let Some((event, mut rp)) = Params::parse(body) else {
            return false;
        };
        rp.drop_prose();
        if event != "Moved"
            || rp.take("ActiveZones").as_deref() != Some("Battlefield")
            || rp.take("Origin").as_deref() != Some("Battlefield")
            || rp.take("ValidCard").as_deref() != Some("Card.Self")
            || !matches!(
                rp.take("ExcludeDestination").as_deref(),
                None | Some("Exile")
            )
            || rp.has("Destination")
        {
            return false;
        }
        let Some(replace_with) = rp.take("ReplaceWith") else {
            return false;
        };
        if !rp.exhausted() {
            return false;
        }
        let Some(sub_body) = self.svars.get(replace_with.trim()) else {
            return false;
        };
        let Some((api, mut sp)) = Params::parse(sub_body) else {
            return false;
        };
        sp.drop_prose();
        api == "ChangeZone"
            && sp.take("Origin").as_deref() == Some("Battlefield")
            && sp.take("Destination").as_deref() == Some("Exile")
            && sp.take("Defined").as_deref() == Some("ReplacedCard")
            && sp.exhausted()
    }

    /// Extended `DB$ Animate` follower inside `reanimate_remembered_modified` for
    /// `RemoveAllAbilities$`, `staticAbilities$`, `Triggers$`, and leave-battlefield
    /// exile `Replacements$` (`Retched Wretch`, `Carnage, Crimson Chaos`,
    /// `Geth, Thane of Contracts`, `Llanowar Greenwidow`).
    pub(super) fn wave28_reanimate_animate_step(
        &mut self,
        s_api: &str,
        sp: &mut Params,
        remembered_changed: bool,
        is_targeted: bool,
        modifiers: &mut Vec<String>,
        cursor: &mut Option<String>,
    ) -> bool {
        self.wave28_reanimate_animate_step_inner(
            s_api,
            sp,
            remembered_changed,
            is_targeted,
            modifiers,
            cursor,
        )
        .is_some()
    }

    #[allow(clippy::too_many_lines)]
    fn wave28_reanimate_animate_step_inner(
        &mut self,
        s_api: &str,
        sp: &mut Params,
        remembered_changed: bool,
        is_targeted: bool,
        modifiers: &mut Vec<String>,
        cursor: &mut Option<String>,
    ) -> Option<()> {
        if s_api != "Animate"
            || sp.peek("Duration") != Some("Permanent")
            || sp.has("ValidTgts")
            || sp.has("AtEOT")
            || sp.has("UnlessCost")
        {
            return None;
        }
        let expected_defined = if remembered_changed {
            "Remembered"
        } else if is_targeted {
            "Targeted"
        } else {
            return None;
        };
        if sp.peek("Defined") != Some(expected_defined) {
            return None;
        }
        if !sp.has("RemoveAllAbilities")
            && !sp.has("staticAbilities")
            && !sp.has("StaticAbilities")
            && !sp.has("Triggers")
            && !sp.has("Replacements")
        {
            return None;
        }
        let mut probe = sp.clone();
        probe.take("Defined");
        probe.take("Duration");
        let next = probe.take("SubAbility");
        let mut added = Vec::new();
        if let Some(raw_name) = probe.take("Name") {
            added.push(Self::set_name_modifier(&raw_name)?);
        }
        if let Some(flag) = probe.take("RemoveAllAbilities") {
            if flag != "True" {
                return None;
            }
            added.push("Modifier::LoseAllAbilities".to_string());
        }
        if let Some(raw_stat) = probe
            .take("staticAbilities")
            .or_else(|| probe.take("StaticAbilities"))
        {
            let mods = self.grant_static_modifiers_for_animate(&raw_stat)?;
            added.extend(mods);
        }
        if let Some(kws) = probe.take("Keywords") {
            let bits = Self::pump_keyword_bits(&kws)?;
            added.push(format!("Modifier::AddKeyword({bits})"));
        }
        if let Some(leave) = probe.take("LeaveBattlefield") {
            if leave != "Exile" {
                return None;
            }
            added.push("Modifier::ExileInsteadOfLeavingBattlefield".to_string());
        }
        if let Some(raw_repl) = probe.take("Replacements") {
            let mut saw = false;
            for name in raw_repl.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                if !self.wave28_leave_battlefield_exile_replacement(name) {
                    return None;
                }
                added.push("Modifier::ExileInsteadOfLeavingBattlefield".to_string());
                saw = true;
            }
            if !saw {
                return None;
            }
        }
        if let Some(raw_ab) = probe.take("Abilities") {
            for ab in raw_ab.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let super::statics::GrantedActivated::Modifier(m) =
                    self.build_grant_activated_modifier(ab, "Abilities$", false)?
                else {
                    return None;
                };
                added.push(m);
            }
        }
        if let Some(raw_trig) = probe.take("Triggers") {
            for name in raw_trig.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                added.push(self.build_grant_triggered_modifier(name, "Triggers$")?);
            }
        }
        if let Some(types) = probe.take("Types") {
            for part in types.split('&').map(str::trim).filter(|s| !s.is_empty()) {
                if let Some(ct) = super::card_type_const(part) {
                    added.push(format!("Modifier::AddType({ct})"));
                } else if !part.contains(['.', '+', ',', ' ', '!'])
                    && let Some(expr) = self.filter_expr(part)
                    && let Some(sub_const) = expr
                        .strip_prefix("Filter::HasSubtype(")
                        .and_then(|s| s.strip_suffix(')'))
                {
                    added.push(format!("Modifier::AddSubtype({sub_const})"));
                } else {
                    return None;
                }
            }
        }
        if !probe.exhausted() || added.is_empty() {
            return None;
        }
        *sp = probe;
        modifiers.extend(added);
        *cursor = next;
        Some(())
    }

    /// Pre-wrapper for `pump_effect` handling orthogonal modifiers (`IfDesc$`, `Optional$`,
    /// `ConditionPlayerTurn$`, `ConditionPresent2$`, `ConditionCheckSVar$` for another
    /// instant/sorcery cast this turn, `ValidCard$ Card.Self`, and `ThisDefinedAndTgts$ Self`).
    #[allow(clippy::too_many_lines)]
    pub(super) fn wave28_pump_pre(
        &mut self,
        p: &mut Params,
        target: &str,
        second: bool,
    ) -> Option<Vec<String>> {
        if p.peek("IfDesc") == Some("True") {
            let mut probe = p.clone();
            probe.take("IfDesc");
            let effs = self.pump_effect(&mut probe, target, second)?;
            *p = probe;
            return Some(effs);
        }
        if p.peek("Optional") == Some("True") {
            let mut probe = p.clone();
            probe.take("Optional");
            probe.take("OptionQuestion");
            let effs = self.pump_effect(&mut probe, target, second)?;
            if !effs.is_empty() {
                *p = probe;
                return Some(vec![format!(
                    "Effect::MayDo {{ effects: &[{}] }}",
                    effs.join(", ")
                )]);
            }
            return None;
        }
        if let Some(flag @ ("True" | "False")) = p.peek("ConditionPlayerTurn") {
            let cond = if flag == "True" {
                "Condition::YourTurn"
            } else {
                "Condition::Not(&Condition::YourTurn)"
            };
            let mut probe = p.clone();
            probe.take("ConditionPlayerTurn");
            let effs = self.pump_effect(&mut probe, target, second)?;
            if !effs.is_empty() {
                *p = probe;
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: {cond}, then: &[{}], otherwise: &[] }}",
                    effs.join(", ")
                )]);
            }
            return None;
        }
        if p.has("ConditionPresent2")
            && !p.has("ConditionCompare2")
            && !p.has("ConditionDefined2")
            && !p.has("ConditionZone2")
        {
            let mut probe = p.clone();
            let valid = probe.take("ConditionPresent2")?;
            let expr = self.filter_expr(valid.trim())?;
            let filter = self.body.filter_static("COND", &expr);
            let effs = self.pump_effect(&mut probe, target, second)?;
            if !effs.is_empty() {
                *p = probe;
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: Condition::BattlefieldCount(&{filter}, 1), \
                     then: &[{}], otherwise: &[] }}",
                    effs.join(", ")
                )]);
            }
            return None;
        }
        if self.on_a_spell
            && !self.in_delayed
            && self
                .type_line
                .split_whitespace()
                .any(|w| matches!(w, "Instant" | "Sorcery"))
            && let Some(var) = p.peek("ConditionCheckSVar")
            && let Some(def) = self.svars.get(var.trim()).map(String::as_str)
            && matches!(
                def.trim(),
                "Count$ThisTurnCast_Card.!CastSaSource+Instant+YouCtrl,Card.!CastSaSource+Sorcery+YouCtrl"
                    | "Count$ThisTurnCast_Card.!CastSaSource+Sorcery+YouCtrl,Card.!CastSaSource+Instant+YouCtrl"
                    | "Count$ThisTurnCast_Instant.YouCtrl+!CastSaSource,Sorcery.YouCtrl+!CastSaSource"
            )
            && let Some(bound) = match p.peek("ConditionSVarCompare").map(str::trim) {
                None => Some(1u32),
                Some(cmp) => cmp
                    .strip_prefix("GE")
                    .and_then(|n| n.parse::<u32>().ok())
                    .filter(|&n| n >= 1),
            }
        {
            let mut probe = p.clone();
            probe.take("ConditionCheckSVar");
            probe.take("ConditionSVarCompare");
            probe.take("ConditionDescription");
            let effs = self.pump_effect(&mut probe, target, second)?;
            if !effs.is_empty() {
                *p = probe;
                let base = "Amount::SpellsCastMatchingThisTurn { filter: &Filter::INSTANT_OR_SORCERY, caster: PlayerRel::You }";
                let amt = format!(
                    "Amount::IfCondition {{ condition: &Condition::SourceWasCastByYou, \
                     then: &Amount::SaturatingSub {{ base: &{base}, subtract: 1 }}, \
                     otherwise: &{base} }}"
                );
                return Some(vec![format!(
                    "Effect::IfCondition {{ condition: Condition::AmountAtLeast({amt}, {bound}), \
                     then: &[{}], otherwise: &[] }}",
                    effs.join(", ")
                )]);
            }
            return None;
        }
        if !second
            && !self.on_a_spell
            && target == "TargetSpec::AnyPlayer"
            && !p.has("Defined")
            && p.peek("ValidCard") == Some("Card.Self")
        {
            let mut probe = p.clone();
            probe.take("ValidCard");
            probe
                .entries
                .push(("Defined".to_string(), "Self".to_string()));
            let effs = self.pump_effect(&mut probe, target, second)?;
            *p = probe;
            return Some(effs);
        }
        if !second
            && !self.on_a_spell
            && target.starts_with("TargetSpec::Object(")
            && p.peek("ThisDefinedAndTgts") == Some("Self")
            && matches!(p.peek("Defined"), None | Some("Self"))
        {
            if p.has("KWChoice") {
                return self.wave28_pump_self_and_target_kw_choice(p);
            }
            let mut probe = p.clone();
            probe.take("ThisDefinedAndTgts");
            probe.take("Defined");
            probe
                .entries
                .push(("Defined".to_string(), "Self & Targeted".to_string()));
            let effs = self.pump_effect(&mut probe, target, second)?;
            *p = probe;
            return Some(effs);
        }
        None
    }

    fn wave28_pump_self_and_target_kw_choice(&mut self, p: &mut Params) -> Option<Vec<String>> {
        let mut probe = p.clone();
        probe.take("ThisDefinedAndTgts");
        probe.take("Defined");
        probe.take("IsCurse");
        if probe.has("KW")
            || probe.has("PumpZone")
            || probe.has("CanBlockAmount")
            || probe.has("CanBlockAny")
        {
            return None;
        }
        let power = match probe.take("NumAtt").as_deref().map(str::trim) {
            None => "Amount::Fixed(0)".to_string(),
            Some(raw) => self.pump_side_ext(raw)?,
        };
        let toughness = match probe.take("NumDef").as_deref().map(str::trim) {
            None => "Amount::Fixed(0)".to_string(),
            Some(raw) => self.pump_side_ext(raw)?,
        };
        let duration = match probe.take("Duration").as_deref() {
            None => "Duration::UntilEndOfTurn",
            Some("UntilEndOfCombat") => "Duration::UntilEndOfCombat",
            Some("UntilYourNextTurn") => "Duration::UntilYourNextTurn",
            Some("UntilYourNextUpkeep") => "Duration::UntilYourNextUpkeep",
            Some(_) => return None,
        };
        let kw_raw = probe.take("KWChoice")?;
        if !probe.exhausted() {
            return None;
        }
        let has_pt = power != "Amount::Fixed(0)" || toughness != "Amount::Fixed(0)";
        let mut choices = Vec::new();
        for part in kw_raw.split(',').map(str::trim) {
            if part.is_empty() {
                return None;
            }
            let (kw, mods) = self.pump_kw_and_prevent(part, probe.opponents_only_lure)?;
            let mut parts = Vec::new();
            if has_pt || kw != "KeywordSet::EMPTY" || mods.is_empty() {
                parts.push(format!(
                    "Effect::PumpTarget {{ power: {power}, toughness: {toughness}, \
                     keywords: {kw}, duration: {duration} }}"
                ));
                parts.push(format!(
                    "Effect::PumpFilter {{ filter: &Filter::This, controlled_by: None, \
                     power: {power}, toughness: {toughness}, keywords: {kw}, \
                     duration: {duration} }}"
                ));
            }
            for m in mods {
                parts.push(format!(
                    "Effect::ModifyTargets {{ modifier: {m}, duration: {duration} }}"
                ));
                parts.push(format!(
                    "Effect::ModifySource {{ modifier: {m}, duration: {duration} }}"
                ));
            }
            if parts.is_empty() {
                return None;
            }
            choices.push(format!("Effect::Sequence(&[{}])", parts.join(", ")));
        }
        if choices.len() < 2 {
            return None;
        }
        *p = probe;
        Some(vec![format!(
            "Effect::ChooseOne {{ choices: &[{}] }}",
            choices.join(", ")
        )])
    }
}
