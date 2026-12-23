//! Triggers about one thing done at once: a dilemma faced, a creature that
//! connives, counters put on a permanent, damage dealt at one time.

use super::activated::CharmMode;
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
            // "An instant or sorcery spell you control": the card's ability
            // that triggers when it is cycled deals damage too and is none.
            Some(valid) if valid.split(',').all(names_a_spell) => {
                let expr = self.filter_expr(valid)?;
                let spell = format!("Filter::And(&[Filter::InZone(ZoneRef::Stack), {expr}])");
                format!("&{}", self.body.filter_static("TRIGGER", &spell))
            }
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

/// Whether `spec` is a target that can only be a player.
pub(super) fn is_player_target(spec: &str) -> bool {
    matches!(spec, "TargetSpec::AnyPlayer" | "TargetSpec::AnyOpponent")
        || spec.starts_with("TargetSpec::Player(")
}

/// Whether what `alternative` names is a spell wherever it deals damage: no
/// permanent is an instant or a sorcery.
fn names_a_spell(alternative: &str) -> bool {
    let base = alternative.split('.').next().unwrap_or_default().trim();
    matches!(base, "Instant" | "Sorcery")
}

/// Whether the words beside a modal trigger's choice say no more than its
/// numbers do: `min` of them at least, `either` one number or another, all
/// with `different_players` as their targets.
fn restates_the_choice(
    words: &str,
    min: Option<u8>,
    either: bool,
    different_players: bool,
) -> bool {
    let words = words.trim().trim_start_matches("or more").trim();
    let words = words.trim_start_matches('.').trim().trim_end_matches('.');
    if words == "Each mode must target a different player" {
        return different_players;
    }
    let Some((_, choice)) = words
        .strip_prefix("If ")
        .and_then(|words| words.rsplit_once(", "))
    else {
        return false;
    };
    either
        && match choice.trim_end_matches(" instead") {
            "choose both" => min.is_none(),
            "you may choose both" | "choose one or more" => min == Some(1),
            _ => false,
        }
}

/// How many modes a triggered ability chooses, where it is not simply one.
pub(super) struct SeveralModes {
    /// `TriggerModes::min`.
    min: Option<u8>,
    /// `TriggerModes::max`, an `Amount`.
    max: String,
    /// The most it can be, as far as the script says: no more than the modes.
    most: usize,
    optional: bool,
    pub(super) different_players: bool,
}

/// What a modal trigger chooses.
pub(super) enum Choice {
    One,
    Several(SeveralModes),
}

impl Tx<'_> {
    /// Claims `CharmNum$`, `MinCharmNum$` and `Optional$` of a modal trigger
    /// (CR 603.3c).
    pub(super) fn several_trigger_modes(
        &mut self,
        cp: &mut Params,
        choices: &str,
        trigger: &str,
    ) -> Option<Choice> {
        let count = choices.split(',').count();
        let max = cp.take("CharmNum");
        let min = match cp.take("MinCharmNum") {
            None => None,
            Some(min) => match min.parse::<u8>() {
                Ok(min @ (0 | 1)) => Some(min),
                _ => return self.deny(format!("a modal trigger choosing at least `{min}`")),
            },
        };
        let optional = match cp.take("Optional").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("a modal trigger with `Optional$ {other}`")),
        };
        let raw = max.as_deref().unwrap_or("1").trim().to_string();
        if raw == "1" && !optional && min != Some(0) {
            return Some(Choice::One);
        }
        // Said of the whole choice in words only; the script marks a mode's
        // target (`TargetUnique$`), and not on every card.
        let different_players = self
            .oracle
            .contains("Each mode must target a different player");
        let (max, most) = if let Ok(max) = raw.parse::<usize>() {
            (format!("Amount::Fixed({max})"), max)
        } else {
            (
                self.modes_amount(&raw, count, trigger, different_players)?,
                count,
            )
        };
        if raw == "0" || count > 8 {
            return self.deny(format!("a modal trigger choosing `{raw}` of {count} modes"));
        }
        // What the script says of the choice in words is what its numbers
        // say, or it stays unclaimed.
        if cp.peek("AdditionalDescription").is_some_and(|words| {
            let either = max.starts_with("Amount::IfCondition");
            restates_the_choice(words, min, either, different_players)
        }) {
            cp.take("AdditionalDescription");
        }
        Some(Choice::Several(SeveralModes {
            min,
            max,
            most: most.min(count),
            optional,
            different_players,
        }))
    }

    /// The most modes that may be chosen, counted as they are chosen.
    fn modes_amount(
        &mut self,
        raw: &str,
        count: usize,
        trigger: &str,
        different_players: bool,
    ) -> Option<String> {
        let def = self
            .svars
            .get(raw)
            .map_or(raw, String::as_str)
            .trim()
            .to_string();
        // One mode for each opponent at most, which their different targets
        // see to.
        if def == "PlayerCountOpponents$Amount" {
            if !different_players {
                return self.deny("a mode for each opponent".to_string());
            }
            return Some(format!("Amount::Fixed({count})"));
        }
        // The X of the spell, which only its own entering knows (CR 107.3m).
        if def == "Count$xPaid" {
            if trigger != "Trigger::ETB" {
                return self.deny(format!("a modal trigger choosing `{def}` modes"));
            }
            return Some("Amount::X".to_string());
        }
        let Some(rest) = def.strip_prefix("Count$") else {
            return self.deny(format!("a modal trigger choosing `{def}` modes"));
        };
        // Two numbers and what decides between them.
        if let Some((head, otherwise)) = rest.rsplit_once('.')
            && let Some((head, then)) = head.rsplit_once('.')
            && let (Ok(then), Ok(otherwise)) = (then.parse::<u32>(), otherwise.parse::<u32>())
        {
            let condition = if let Some(compare) = head.strip_prefix("Compare ") {
                let (var, cmp) = compare.rsplit_once(' ')?;
                self.svar_condition_clause(var.trim(), cmp.trim())
                    .filter(|condition| !condition.contains("Condition::XAtLeast"))
            } else if head == "Kicked" {
                Some("Condition::AmountAtLeast(Amount::TimesKicked, 1)".to_string())
            } else {
                Self::named_condition(head).map(str::to_string)
            };
            let Some(condition) = condition else {
                return self.deny(format!("a modal trigger choosing `{def}` modes"));
            };
            return Some(format!(
                "Amount::IfCondition {{ condition: &{condition}, then: &Amount::Fixed({then}), \
                 otherwise: &Amount::Fixed({otherwise}) }}"
            ));
        }
        self.amount_or_count(&def)
    }

    /// The `choose` of a modal trigger, once its modes are read. The engine
    /// asks for three instances of "target" at most, and takes each mode to
    /// have one.
    pub(super) fn several_modes_choice(
        &self,
        several: &SeveralModes,
        modes: &[CharmMode],
    ) -> Option<String> {
        if modes.iter().any(|(_, _, second, _)| *second) {
            return self.deny("a mode with two targets among several modes".to_string());
        }
        let targeting = modes.iter().filter(|(_, target, _, _)| target.is_some());
        if targeting.count().min(several.most) > 3 {
            return self.deny("more than three modes with a target chosen at once".to_string());
        }
        if several.different_players
            && !modes
                .iter()
                .all(|(_, target, _, _)| target.as_deref().is_some_and(is_player_target))
        {
            return self.deny("modes that target different players and something else".to_string());
        }
        let max = &several.max;
        let choose = match (several.min, several.optional, several.different_players) {
            (Some(0), false, false) => format!("&TriggerModes::up_to({max})"),
            (Some(1), false, false) => format!("&TriggerModes::one_to({max})"),
            (None, false, false) => format!("&TriggerModes::exactly({max})"),
            (min, optional, different_players) => format!(
                "&TriggerModes {{ min: {min:?}, max: {max}, optional: {optional}, \
                 different_players: {different_players} }}"
            ),
        };
        Some(format!(", choose = {choose}"))
    }
}
