//! Generalized `T:Mode$ BecomesTarget` lowering (`Trigger::BecomesTargetEx`,
//! CR 603.2): Valiant (`Valiant$ True`), `FirstTime$ True`, source kind
//! (`Spell`, `Ability`, `Spell.Aura`, `Instant,Sorcery`), source controller
//! (`YouCtrl`, `OppCtrl`), and non-self / player targets.

use super::{Params, Tx};

impl Tx<'_> {
    /// Lowers `T:Mode$ BecomesTarget`, preserving legacy `Trigger::BecomesTarget`,
    /// `Trigger::EnchantedBecomesTarget`, and `Trigger::TargetedByOpponent` forms
    /// when exact so existing pool definitions stay unchanged.
    ///
    /// `once` is `Mode$ BecomesTargetOnce`, "whenever one or more … become the
    /// target": one trigger per targeting (CR 603.2c), which only a
    /// once-each-turn limit makes the same as the one per target written here.
    pub(super) fn wave29_becomes_target_trigger(
        &mut self,
        p: &mut Params,
        once: bool,
    ) -> Option<String> {
        if once && p.peek("ActivationLimit") != Some("1") {
            return self.deny("`BecomesTargetOnce` without `ActivationLimit$ 1`".to_string());
        }
        let Some(valid_target) = p.take("ValidTarget") else {
            return self.deny("a `BecomesTarget` trigger not on `Card.Self`".to_string());
        };
        let valiant = match p.take("Valiant").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`BecomesTarget` with `Valiant$ {other}`")),
        };
        let first_time = match p.take("FirstTime").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`BecomesTarget` with `FirstTime$ {other}`")),
        };
        let first_time_each_turn = valiant || first_time;
        let valid_source = p.take("ValidSource");

        let exec_reads_target = p
            .peek("Execute")
            .and_then(|name| self.svars.get(name.trim()))
            .is_some_and(|body| body.contains("TriggeredTarget"));

        // Preserve exact existing DSL representations for unchanged patterns.
        if !first_time_each_turn {
            match valid_source.as_deref() {
                None => match valid_target.as_str() {
                    "Card.Self" => return Some("Trigger::BecomesTarget".to_string()),
                    "Card.EnchantedBy" | "Card.AttachedBy" => {
                        return Some("Trigger::EnchantedBecomesTarget".to_string());
                    }
                    _ => {}
                },
                Some("SpellAbility.OppCtrl") if !exec_reads_target => {
                    if valid_target == "Card.Self" {
                        return Some(
                            "Trigger::TargetedByOpponent { filter: &Filter::This, you: false }"
                                .to_string(),
                        );
                    }
                    if let Some((Some(filter), you, false)) =
                        self.parse_becomes_target_valid(&valid_target)
                    {
                        return Some(format!(
                            "Trigger::TargetedByOpponent {{ filter: {filter}, you: {you} }}"
                        ));
                    }
                }
                _ => {}
            }
        }

        let (source_expr, controller_expr) =
            self.parse_becomes_target_source(valid_source.as_deref())?;
        let Some((target_opt, you, any_player)) = self.parse_becomes_target_valid(&valid_target)
        else {
            return self.deny(format!("`BecomesTarget` on `{valid_target}`"));
        };
        if target_opt.is_none() && !you && !any_player {
            return self.deny(format!("`BecomesTarget` on `{valid_target}`"));
        }
        // `first_time_each_turn` tracks per-permanent targeting history; refuse
        // player-only first-time triggers rather than dropping the bound.
        if first_time_each_turn && (you || any_player) {
            return self.deny(format!(
                "`BecomesTarget` first-time-each-turn on player target `{valid_target}`"
            ));
        }

        let target_expr = target_opt.map_or_else(|| "None".to_string(), |f| format!("Some({f})"));
        Some(format!(
            "Trigger::BecomesTargetEx {{ target: {target_expr}, you: {you}, \
             any_player: {any_player}, source: {source_expr}, \
             source_controller: {controller_expr}, first_time_each_turn: {first_time_each_turn} }}"
        ))
    }

    fn parse_becomes_target_source(&mut self, raw: Option<&str>) -> Option<(String, &'static str)> {
        match raw {
            None | Some("SpellAbility") => {
                Some(("TargetSourceKind::SpellOrAbility".into(), "None"))
            }
            Some("SpellAbility.YouCtrl") => Some((
                "TargetSourceKind::SpellOrAbility".into(),
                "Some(PlayerRel::You)",
            )),
            Some("SpellAbility.OppCtrl") => Some((
                "TargetSourceKind::SpellOrAbility".into(),
                "Some(PlayerRel::Opponent)",
            )),
            Some("Spell") => Some(("TargetSourceKind::Spell".into(), "None")),
            Some("Spell.YouCtrl") => {
                Some(("TargetSourceKind::Spell".into(), "Some(PlayerRel::You)"))
            }
            Some("Spell.OppCtrl") => Some((
                "TargetSourceKind::Spell".into(),
                "Some(PlayerRel::Opponent)",
            )),
            Some("Ability") => Some(("TargetSourceKind::Ability".into(), "None")),
            // "The target of an activated ability" (CR 602.1).
            Some("Activated") => Some((
                "TargetSourceKind::AbilityMatching(&Filter::ActivatedAbilityFrom(&Filter::Any))"
                    .into(),
                "None",
            )),
            Some("Ability.YouCtrl") => {
                Some(("TargetSourceKind::Ability".into(), "Some(PlayerRel::You)"))
            }
            Some("Ability.OppCtrl") => Some((
                "TargetSourceKind::Ability".into(),
                "Some(PlayerRel::Opponent)",
            )),
            Some("Spell.Aura") => Some((
                "TargetSourceKind::SpellMatching(&Filter::AURA)".into(),
                "None",
            )),
            Some("Spell.Aura+YouCtrl") => Some((
                "TargetSourceKind::SpellMatching(&Filter::AURA)".into(),
                "Some(PlayerRel::You)",
            )),
            Some("Spell.Aura+OppCtrl") => Some((
                "TargetSourceKind::SpellMatching(&Filter::AURA)".into(),
                "Some(PlayerRel::Opponent)",
            )),
            Some("Instant,Sorcery" | "Sorcery,Instant") => Some((
                "TargetSourceKind::SpellMatching(&Filter::INSTANT_OR_SORCERY)".into(),
                "None",
            )),
            Some("Instant.YouCtrl,Sorcery.YouCtrl" | "Sorcery.YouCtrl,Instant.YouCtrl") => Some((
                "TargetSourceKind::SpellMatching(&Filter::INSTANT_OR_SORCERY)".into(),
                "Some(PlayerRel::You)",
            )),
            Some("Instant.OppCtrl,Sorcery.OppCtrl" | "Sorcery.OppCtrl,Instant.OppCtrl") => Some((
                "TargetSourceKind::SpellMatching(&Filter::INSTANT_OR_SORCERY)".into(),
                "Some(PlayerRel::Opponent)",
            )),
            Some(other) => self.deny(format!("`BecomesTarget` with `ValidSource$ {other}`")),
        }
    }

    /// Parses `ValidTarget$` into `(permanent_filter, you, any_player)`.
    fn parse_becomes_target_valid(
        &mut self,
        valid_target: &str,
    ) -> Option<(Option<String>, bool, bool)> {
        let mut you = false;
        let mut any_player = false;
        let mut perms = Vec::new();
        for alt in valid_target.split(',').map(str::trim) {
            if alt == "You" {
                you = true;
                continue;
            }
            if alt == "Player" {
                any_player = true;
                continue;
            }
            if matches!(alt, "Card.EnchantedBy" | "Card.AttachedBy") {
                perms.push("__ATTACHED__".to_string());
                continue;
            }
            if matches!(alt, "Creature.EnchantedBy" | "Creature.AttachedBy") {
                perms.push("__CREATURE_ATTACHED__".to_string());
                continue;
            }
            let (base, atoms) = alt.split_once('.').unwrap_or((alt, ""));
            let kept: Vec<&str> = atoms
                .split('+')
                .map(str::trim)
                .filter(|a| !a.is_empty() && *a != "inZoneBattlefield")
                .collect();
            if matches!(base, "Player" | "You" | "Opponent")
                || kept
                    .iter()
                    .any(|a| a.starts_with("inZone") || matches!(*a, "Player" | "You" | "Opponent"))
            {
                return None;
            }
            if kept.is_empty() {
                perms.push(base.to_string());
            } else {
                perms.push(format!("{base}.{}", kept.join("+")));
            }
        }
        if perms.is_empty() {
            return Some((None, you, any_player));
        }
        let filter = if perms.len() == 1 {
            match perms[0].as_str() {
                "Card.Self" => "&Filter::This".to_string(),
                "__ATTACHED__" => "&Filter::AttachedToBySource".to_string(),
                "__CREATURE_ATTACHED__" => {
                    let name = self.body.filter_static(
                        "TRIGGER",
                        "Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource])",
                    );
                    format!("&{name}")
                }
                single => {
                    let expr = self.filter_expr(single)?;
                    format!("&{}", self.body.filter_static("TRIGGER", &expr))
                }
            }
        } else {
            let mut parts = Vec::with_capacity(perms.len());
            for item in &perms {
                let expr = match item.as_str() {
                    "Card.Self" => "Filter::This".to_string(),
                    "__ATTACHED__" => "Filter::AttachedToBySource".to_string(),
                    "__CREATURE_ATTACHED__" => {
                        "Filter::And(&[Filter::CREATURE, Filter::AttachedToBySource])".to_string()
                    }
                    other => self.filter_expr(other)?,
                };
                parts.push(expr);
            }
            let combined = format!("Filter::Or(&[{}])", parts.join(", "));
            format!("&{}", self.body.filter_static("TRIGGER", &combined))
        };
        Some((Some(filter), you, any_player))
    }
    /// Whether `Defined$ TriggeredTarget` / `TriggeredTargetLKICopy` refers to
    /// `EventObject` for the current trigger.
    pub(super) fn trigger_binds_triggered_target(&self) -> bool {
        matches!(
            self.trigger_mode.as_deref(),
            Some("DamageDone" | "DamageDoneOnce")
        ) || (self.becomes_target_binds_target
            && self.trigger_mode.as_deref() == Some("BecomesTarget"))
    }
}
