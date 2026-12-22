//! Triggers about one thing done at once: a dilemma faced, a creature that
//! connives, counters put on a permanent, damage dealt at one time.

use super::{Chain, Params, Tx, counter_kind};

/// Whether `trigger` binds "that player" to the player dealt the damage.
pub(super) fn binds_damaged_player(trigger: &str) -> bool {
    trigger.starts_with("Trigger::DamageAtOnce {")
        && trigger.contains("to: DealtTo::Player(")
        && trigger.contains("once: OncePer::Recipient")
}

/// Whether `trigger` binds "it" to the one source of the damage.
pub(super) fn binds_damage_source(trigger: &str) -> bool {
    trigger.starts_with("Trigger::DamageAtOnce {") && trigger.contains("once: OncePer::Source")
}

/// The player of a `ValidPlayer$` or a damage trigger's `ValidTarget$`.
fn player_of(valid: &str) -> Option<&'static str> {
    Some(match valid {
        "You" | "Player.You" => "PlayerRel::You",
        "Player" => "PlayerRel::EachPlayer",
        "Opponent" | "Player.Opponent" => "PlayerRel::EachOpponent",
        "Player.Other" => "PlayerRel::EachOtherPlayer",
        "Player.EnchantedBy" => "PlayerRel::EnchantedPlayer",
        _ => return None,
    })
}

impl Tx<'_> {
    /// The event of a mode of this module, or nothing for another mode.
    pub(super) fn lane_triggers_event(&mut self, mode: &str, p: &mut Params) -> Option<String> {
        match mode {
            "FacesDilemma" => {
                let valid = p.take("ValidPlayer").unwrap_or_else(|| "Player".into());
                let Some(who) = player_of(&valid) else {
                    return self.deny(format!("a dilemma faced by `{valid}`"));
                };
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::FaceDilemma, who: {who}, \
                     filter: &Filter::Any }}"
                ))
            }
            "Connives" => {
                let Some(valid) = p.take("ValidCard") else {
                    return self.deny("a `Connives` trigger with no `ValidCard$`".to_string());
                };
                let filter = self.lane_triggers_filter(&valid)?;
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::Connive, \
                     who: PlayerRel::EachPlayer, filter: {filter} }}"
                ))
            }
            "CounterPlayerAddedAll" => self.counters_put_trigger(p),
            // "One or more" of both sides: once for all the damage of a time.
            "DamageAll" => {
                let source = p.take("ValidSource");
                let target = p.take("ValidTarget");
                let combat = Self::lane_triggers_combat(p)?;
                self.damage_at_once(source.as_deref(), target.as_deref(), combat, "Time")
            }
            other => self.deny(format!("trigger mode `{other}`")),
        }
    }

    /// "If you faced a dilemma this turn". The script counts them, so only
    /// "at least one" and "none" are the clause.
    pub(super) fn lane_triggers_condition(&self, var: &str, compare: &str) -> Option<String> {
        let count = self.svars.get(var.trim()).map_or(var, String::as_str);
        if count.trim() != "Count$YouFaceDilemmaThisTurn" {
            return None;
        }
        let faced = "Condition::FacedDilemmaThisTurn(PlayerRel::You)";
        match compare.trim() {
            "GE1" | "GT0" => Some(faced.to_string()),
            "EQ0" | "LT1" => Some(format!("Condition::Not(&{faced})")),
            _ => None,
        }
    }

    fn lane_triggers_filter(&mut self, valid: &str) -> Option<String> {
        if valid == "Card.Self" {
            return Some("&Filter::This".to_string());
        }
        let expr = self.filter_expr(valid)?;
        Some(format!("&{}", self.body.filter_static("TRIGGER", &expr)))
    }

    /// "Whenever you put one or more counters on a Goblin you control". The
    /// kinds of the counters do not matter. The script says that the
    /// permanent is on the battlefield, as every permanent is.
    fn counters_put_trigger(&mut self, p: &mut Params) -> Option<String> {
        let Some(valid) = p.take("ValidObject") else {
            return self.deny("counters put on anything at all".to_string());
        };
        let by = p.take("ValidSource").unwrap_or_else(|| "Player".into());
        let Some(by) = player_of(&by) else {
            return self.deny(format!("counters put by `{by}`"));
        };
        let mut alternatives = Vec::new();
        for alternative in valid.split(',') {
            let (base, atoms) = alternative.split_once('.').unwrap_or((alternative, ""));
            let atoms: Vec<&str> = atoms.split('+').map(str::trim).collect();
            let here = atoms
                .iter()
                .any(|atom| matches!(*atom, "inRealZoneBattlefield" | "inZoneBattlefield"));
            // Without it a card in another zone, a spell or a player counts.
            if !here && !matches!(base.trim(), "Permanent" | "Creature") {
                return self.deny(format!("counters put on `{valid}`"));
            }
            let kept: Vec<&str> = atoms
                .into_iter()
                .filter(|atom| {
                    !atom.is_empty()
                        && !matches!(*atom, "inRealZoneBattlefield" | "inZoneBattlefield")
                })
                .collect();
            alternatives.push(if kept.is_empty() {
                base.trim().to_string()
            } else {
                format!("{}.{}", base.trim(), kept.join("+"))
            });
        }
        let filter = self.lane_triggers_filter(&alternatives.join(","))?;
        Some(format!(
            "Trigger::CountersPut {{ by: {by}, filter: {filter} }}"
        ))
    }

    fn lane_triggers_combat(p: &mut Params) -> Option<&'static str> {
        match p.take("CombatDamage").as_deref() {
            None => Some("None"),
            Some("True") => Some("Some(true)"),
            Some("False") => Some("Some(false)"),
            Some(_) => None,
        }
    }

    /// `Trigger::DamageAtOnce`: what `source` deals to `target` at one time,
    /// `once` for all of it, for each recipient or for each source.
    pub(super) fn damage_at_once(
        &mut self,
        source: Option<&str>,
        target: Option<&str>,
        combat: &str,
        once: &str,
    ) -> Option<String> {
        let source_filter = match source {
            None | Some("Card") => "&Filter::Any".to_string(),
            // An emblem you control is a source you control, like a card.
            Some("Card.YouCtrl,Emblem.YouCtrl") => self.lane_triggers_filter("Card.YouCtrl")?,
            Some(valid) => self.lane_triggers_filter(valid)?,
        };
        let to = match target {
            None => "DealtTo::Anything".to_string(),
            Some(valid) => {
                if let Some(player) = player_of(valid) {
                    format!("DealtTo::Player({player})")
                } else if valid
                    .split([',', '.', '+'])
                    .any(|word| matches!(word.trim(), "Player" | "You" | "Opponent"))
                {
                    return self.deny(format!("damage dealt to `{valid}` at once"));
                } else if valid.split([',', '.', '+']).any(|word| {
                    word.contains("Ctrl")
                        || word.contains("Control")
                        || word.to_lowercase().contains("attacking")
                        || word.to_lowercase().contains("block")
                }) {
                    // It is looked at after it may have died of the damage,
                    // out of combat and back with its owner.
                    return self.deny(format!("damage dealt to `{valid}`, which may be gone"));
                } else {
                    format!("DealtTo::Permanent({})", self.lane_triggers_filter(valid)?)
                }
            }
        };
        Some(format!(
            "Trigger::DamageAtOnce {{ source: {source_filter}, to: {to}, combat: {combat}, \
             once: OncePer::{once} }}"
        ))
    }

    /// One step whose object is `TriggeredSources`: what dealt the damage,
    /// each of them, and then what follows.
    pub(super) fn lane_triggers_those_sources(
        &mut self,
        api: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        p.take("Defined");
        let step = match api {
            "Tap" => "Effect::TapEventObject".to_string(),
            "Goad" => "Effect::Goad { target: TargetSpec::EventObject }".to_string(),
            "PutCounter" => {
                let code = p.take("CounterType")?;
                let Some(kind) = counter_kind(&code) else {
                    return self.deny(format!("`{code}` counters on those sources"));
                };
                let amount = match p.take("CounterNum") {
                    None => "Amount::Fixed(1)".to_string(),
                    Some(number) => self.amount_num(&number)?,
                };
                format!(
                    "Effect::AddCounterFilter {{ filter: &Filter::Reference, kind: {kind}, \
                     amount: {amount} }}"
                )
            }
            other => return self.deny(format!("`{other}` on what dealt the damage")),
        };
        let next = p.take("SubAbility");
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `{api}.{key}`"));
        }
        chain.effects.push(format!(
            "Effect::RepeatEachObject {{ zone: ZoneSel::Battlefield, filter: &Filter::Any, \
             only_found: true, then: &[{step}] }}"
        ));
        let Some(next) = next else {
            return Some(());
        };
        let Some(body) = self.svars.get(next.trim()).cloned() else {
            return self.deny(format!("`SubAbility$ {next}` names no SVar"));
        };
        self.chain(&body, chain)
    }
}
