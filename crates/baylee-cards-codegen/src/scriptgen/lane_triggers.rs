//! Triggers about one thing done at once: a dilemma faced, a creature that
//! connives, counters put on a permanent, damage dealt at one time, a number
//! of attackers, and what a player casts or activates; and what is done to
//! what set one of them off.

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

/// The smallest and the largest number `compare` ("GE2") allows.
fn number_range(compare: &str) -> Option<(u8, Option<u8>)> {
    let (operator, number) = compare.split_at_checked(2)?;
    let n: u8 = number.parse().ok()?;
    match operator {
        "GE" => Some((n.max(1), None)),
        "GT" => Some((n.checked_add(1)?, None)),
        "EQ" if n > 0 => Some((n, Some(n))),
        "LE" if n > 0 => Some((1, Some(n))),
        _ => None,
    }
}

/// One alternative of a `ValidSA$`: a spell with what it has to be, or an
/// activated ability.
enum CastOrActivated {
    Spell(String),
    Ability {
        loyalty: Option<bool>,
        mana: Option<bool>,
    },
}

fn cast_or_activated(alternative: &str) -> Option<CastOrActivated> {
    let (base, rest) = alternative.split_once('.').unwrap_or((alternative, ""));
    Some(match (base, rest) {
        ("Spell", "") => CastOrActivated::Spell("Card".to_string()),
        ("Spell", "Permanent" | "Instant" | "Sorcery") => CastOrActivated::Spell(rest.to_string()),
        ("Spell", rest) if !rest.contains('.') => CastOrActivated::Spell(format!("Card.{rest}")),
        ("Instant" | "Sorcery", "") => CastOrActivated::Spell(base.to_string()),
        ("Activated", "") => CastOrActivated::Ability {
            loyalty: None,
            mana: None,
        },
        ("Activated", "!ManaAbility") => CastOrActivated::Ability {
            loyalty: None,
            mana: Some(false),
        },
        ("Activated", "Loyalty") => CastOrActivated::Ability {
            loyalty: Some(true),
            mana: None,
        },
        _ => return None,
    })
}

/// The counter `Player.counters_EQ0_<kind>` says the player doesn't have.
fn player_without(player: &str) -> Option<String> {
    let kind = player.strip_prefix("Player.counters_EQ0_")?;
    counter_kind(kind)
}

/// Whether a trigger of this mode has a player who cast or activated.
pub(super) fn has_an_activator(mode: Option<&str>) -> bool {
    matches!(
        mode,
        Some("SpellCast" | "SpellCastOrCopy" | "AbilityCast" | "SpellAbilityCast" | "TapsForMana")
    )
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
            "SpellAbilityCast" => self.spell_or_ability_trigger(p),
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

    /// "If you faced a dilemma this turn", "if an opponent was dealt
    /// noncombat damage last turn". The script counts them, so only "at
    /// least one" and "none" are the clause.
    pub(super) fn lane_triggers_condition(&self, var: &str, compare: &str) -> Option<String> {
        let count = self.svars.get(var.trim()).map_or(var, String::as_str);
        let holds = match count.trim() {
            "Count$YouFaceDilemmaThisTurn" => "Condition::FacedDilemmaThisTurn(PlayerRel::You)",
            "PlayerCountOpponents$HasPropertywasDealtNonCombatDamageLastTurn" => {
                "Condition::NoncombatDamageLastTurn(PlayerRel::EachOpponent)"
            }
            _ => return None,
        };
        match compare.trim() {
            "GE1" | "GT0" => Some(holds.to_string()),
            "EQ0" | "LT1" => Some(format!("Condition::Not(&{holds})")),
            _ => None,
        }
    }

    /// "Whenever an opponent attacks you with two or more creatures".
    pub(super) fn attackers_number_trigger(
        &mut self,
        attackers: Option<&str>,
        attacking_player: Option<&str>,
        attacked: Option<&str>,
        number: &str,
    ) -> Option<String> {
        let Some((min, max)) = number_range(number) else {
            return self.deny(format!("`ValidAttackersAmount$ {number}`"));
        };
        let whose = match attacking_player {
            None | Some("Player") => None,
            Some("You") => Some("YouCtrl"),
            Some("Opponent" | "Player.Opponent") => Some("OppCtrl"),
            Some("Player.Other") => Some("YouDontCtrl"),
            Some(other) => return self.deny(format!("`AttackingPlayer$ {other}`")),
        };
        let whom = match attacked {
            None => None,
            Some("You") => Some("attackingYou"),
            Some(other) => return self.deny(format!("`AttackedTarget$ {other}`")),
        };
        let valid: Vec<String> = attackers
            .unwrap_or("Creature")
            .split(',')
            .map(|alternative| {
                let mut valid = alternative.trim().to_string();
                for atom in [whose, whom].into_iter().flatten() {
                    if !valid.split(['.', '+']).any(|word| word == atom) {
                        valid.push(if valid.contains('.') { '+' } else { '.' });
                        valid.push_str(atom);
                    }
                }
                valid
            })
            .collect();
        let filter = self.lane_triggers_filter(&valid.join(","))?;
        Some(format!(
            "Trigger::AttackersNumber {{ attackers: {filter}, min: {min}, max: {max:?} }}"
        ))
    }

    /// Whose loyalty ability it is, where only `ValidSA$` says so, and how
    /// many counters had to be removed to activate it. What is left of
    /// `valid_sa` is the ability's kind.
    pub(super) fn lane_triggers_loyalty(
        who: &'static str,
        valid_sa: &mut Option<String>,
    ) -> (&'static str, Option<u8>) {
        let Some(rest) = valid_sa
            .as_deref()
            .and_then(|valid| valid.strip_prefix("Activated.Loyalty+"))
        else {
            return (who, None);
        };
        let answer = match rest {
            "OppCtrl" if who == "PlayerRel::EachPlayer" => ("PlayerRel::EachOpponent", None),
            "YouCtrl" if who == "PlayerRel::EachPlayer" => ("PlayerRel::You", None),
            _ => match rest
                .strip_prefix("CountersRemovedToPayGE")
                .and_then(|n| n.parse().ok())
            {
                Some(n) if n > 0 => (who, Some(n)),
                _ => return (who, None),
            },
        };
        *valid_sa = Some("Activated.Loyalty".to_string());
        answer
    }

    /// "Whenever you cast a spell that targets an opponent or a creature an
    /// opponent controls", and any spell cast at permanents that something
    /// is then done to. Nothing where the older trigger says it all.
    pub(super) fn spell_cast_at_trigger(
        &mut self,
        spell: &str,
        who: &str,
        whose: &str,
        targets: &str,
        only: bool,
    ) -> Option<String> {
        let mut players = Vec::new();
        let mut permanents = Vec::new();
        for alternative in targets.split(',').map(str::trim) {
            if let Some(player) = player_of(alternative) {
                players.push(player);
            } else {
                permanents.push(alternative);
            }
        }
        let player = match players[..] {
            [] => "None".to_string(),
            [player] => format!("Some({player})"),
            _ => return self.deny(format!("a spell that targets `{targets}`")),
        };
        let mut kept = Vec::new();
        for alternative in &permanents {
            let (noun, rest) = alternative.split_once('.').unwrap_or((alternative, ""));
            let atoms: Vec<&str> = rest
                .split('+')
                .map(str::trim)
                .filter(|atom| !atom.is_empty() && *atom != "inZoneBattlefield")
                .collect();
            if noun.starts_with("inZone")
                || matches!(noun, "Player" | "Opponent" | "You")
                || atoms.iter().any(|atom| atom.starts_with("inZone"))
            {
                return self.deny(format!("a spell that targets `{targets}`"));
            }
            kept.push(if atoms.is_empty() {
                noun.to_string()
            } else {
                format!("{noun}.{}", atoms.join("+"))
            });
        }
        let permanent = if kept.is_empty() {
            "None".to_string()
        } else {
            format!("Some({})", self.lane_triggers_filter(&kept.join(","))?)
        };
        let spell = if spell == "Card" || (spell.strip_prefix("Card") == Some(whose)) {
            "&Filter::Any".to_string()
        } else {
            let expr = self.filter_expr_in_zone(spell, true)?;
            format!("&{}", self.body.filter_static("TRIGGER", &expr))
        };
        Some(format!(
            "Trigger::SpellCastAt {{ who: {who}, spell: {spell}, player: {player}, \
             permanent: {permanent}, only: {only} }}"
        ))
    }

    /// Whether a spell trigger is about whom or what the spell was cast at:
    /// it names a player other than you, or does something to its targets.
    pub(super) fn is_spell_cast_at(&self, targets: &str, p: &Params) -> bool {
        targets
            .split(',')
            .filter_map(|alternative| player_of(alternative.trim()))
            .any(|rel| rel != "PlayerRel::You")
            || self.names_the_spells_targets(p.peek("Execute"))
    }

    /// Damage dealt to a recipient no other trigger has.
    pub(super) fn damage_to_another(
        &self,
        recipient: Option<&str>,
        combat: bool,
        source: &str,
    ) -> Option<String> {
        match recipient.and_then(player_without) {
            Some(counter) if combat => Some(format!(
                "Trigger::DealsCombatDamageToPlayerWithout {{ source: {source}, \
                 counter: {counter} }}"
            )),
            _ => self.deny(format!(
                "damage dealt to `{}`{}",
                recipient.unwrap_or("anything"),
                if combat { " in combat" } else { "" }
            )),
        }
    }

    /// Whether the chain from `execute` does something to the permanents the
    /// triggering spell targets.
    fn names_the_spells_targets(&self, execute: Option<&str>) -> bool {
        let mut next = execute.map(str::to_string);
        for _ in 0..8 {
            let Some((_, step)) = self.named_step(next.as_deref()) else {
                return false;
            };
            if step.peek("Defined") == Some("TriggeredSpellAbilityTargets") {
                return true;
            }
            next = step.peek("SubAbility").map(str::to_string);
        }
        false
    }

    /// "Whenever an opponent casts a spell with the chosen name or activates
    /// an ability of a source with the chosen name".
    fn spell_or_ability_trigger(&mut self, p: &mut Params) -> Option<String> {
        let by = p
            .take("ValidActivatingPlayer")
            .unwrap_or_else(|| "Player".into());
        let Some(who) = player_of(&by) else {
            return self.deny(format!("a spell or an ability of `{by}`"));
        };
        let Some(kinds) = p.take("ValidSA") else {
            return self.deny("a spell or an ability of any kind".to_string());
        };
        let of = p.take("ValidCard").filter(|valid| valid != "Card");
        let with_x = match p.take("HasXManaCost").as_deref() {
            None => false,
            Some("True") if of.is_none() => true,
            Some(other) => return self.deny(format!("`HasXManaCost$ {other}`")),
        };
        let mut spells = Vec::new();
        let mut ability = None;
        for alternative in kinds.split(',').map(str::trim) {
            match cast_or_activated(alternative) {
                Some(CastOrActivated::Spell(valid)) if with_x => {
                    let more = if valid.contains('.') { '+' } else { '.' };
                    spells.push(format!("{valid}{more}hasXCost"));
                }
                Some(CastOrActivated::Spell(valid)) => spells.push(valid),
                Some(CastOrActivated::Ability { loyalty, mana }) if ability.is_none() => {
                    ability = Some((loyalty, mana));
                }
                _ => return self.deny(format!("`SpellAbilityCast` with `ValidSA$ {kinds}`")),
            }
        }
        let spell = match (&spells[..], of.as_deref()) {
            ([], _) => "None".to_string(),
            ([any], Some(valid)) if any == "Card" => {
                format!("Some({})", self.lane_triggers_cast_filter(valid)?)
            }
            ([any], None) if any == "Card" => "Some(&Filter::Any)".to_string(),
            (_, None) => format!(
                "Some({})",
                self.lane_triggers_cast_filter(&spells.join(","))?
            ),
            _ => return self.deny(format!("`SpellAbilityCast` with `ValidSA$ {kinds}`")),
        };
        let ability = match ability {
            None => "None".to_string(),
            Some((loyalty, mana)) => {
                let source = match of.as_deref() {
                    None => "&Filter::Any".to_string(),
                    Some(valid) => self.lane_triggers_filter(valid)?,
                };
                format!(
                    "Some(ActivatedUse {{ source: {source}, loyalty: {loyalty:?}, mana: {mana:?}, \
                     with_x: {with_x}, kind: None }})"
                )
            }
        };
        Some(format!(
            "Trigger::SpellOrAbility {{ who: {who}, spell: {spell}, ability: {ability} }}"
        ))
    }

    /// "You may have the value of X become 5", of the spell or the ability that
    /// set this one off.
    pub(super) fn x_becomes(&self, p: &mut Params, target: Option<&str>) -> Option<Vec<String>> {
        let of_the_event = matches!(
            self.trigger_mode.as_deref(),
            Some("SpellCast" | "AbilityCast" | "SpellAbilityCast")
        );
        if target.is_some()
            || !of_the_event
            || p.take("Defined").as_deref() != Some("TriggeredSpellAbility")
        {
            return self.deny("another X than that of the triggering spell or ability".to_string());
        }
        let value: u32 = p.take("Value")?.parse().ok()?;
        Some(vec![format!(
            "Effect::EventXBecomes {{ value: Amount::Fixed({value}) }}"
        )])
    }

    /// "Take an extra turn after this one. During that turn, power-up
    /// abilities can't be activated": rules of the game that begin with that
    /// turn's upkeep, before anyone can act in it (CR 502.4). What is left of
    /// the line comes back with it.
    pub(super) fn turn_with_rules(&self, p: &Params) -> Option<(String, Params)> {
        let mut p = p.clone();
        let raw = self.svars.get(&p.take("ExtraTurnDelayedTrigger")?)?;
        let (_, mut when) = Params::parse(&format!("DB$ Trigger | {raw}"))?;
        when.drop_prose();
        let (api, mut then) = self.named_step(Some(&p.take("ExtraTurnDelayedTriggerExecute")?))?;
        if when.take("ThisTurn")? != "True"
            || when.take("Static")? != "True"
            || when.take("Mode")? != "Phase"
            || when.take("Phase")? != "Upkeep"
            || !when.exhausted()
            || api != "Effect"
            || !matches!(then.take("Defined").as_deref(), None | Some("You"))
        {
            return None;
        }
        let mut rules = Vec::new();
        for name in then.take("StaticAbilities")?.split(',') {
            let raw = self.svars.get(name.trim())?;
            let (_, mut rule) = Params::parse(&format!("DB$ Rule | {raw}"))?;
            rule.drop_prose();
            if rule.take("Mode")? != "CantBeActivated"
                || rule.take("ValidCard")? != "Card"
                || rule.take("ValidSA")? != "Activated.PowerUp"
                || !rule.exhausted()
            {
                return None;
            }
            rules.push(
                "Modifier::Rule(StaticRule::CantActivate { who: PlayerRel::EachPlayer, \
                 sources: &Filter::Any, \
                 which: Activations::Of(ActivatedAbilityKind::PowerUp) })",
            );
        }
        let rules = rules.join(", ");
        then.exhausted().then(|| {
            let turn = format!("Effect::ExtraTurnWith {{ during: &[{rules}], end_step: &[] }}");
            (turn, p)
        })
    }

    /// "They may discard their hand. If they do, they draw seven cards and get
    /// a contract counter", said of the player a trigger is about, and what
    /// is then waited for "for as long as they have" that counter.
    pub(super) fn hand_for_cards(&mut self, mut p: Params, chain: &mut Chain) -> Option<()> {
        let about = |p: &mut Params, key: &str| p.take(key).as_deref() == Some("TriggeredTarget");
        let damaged = matches!(
            self.trigger_mode.as_deref(),
            Some("DamageDone" | "DamageDealtOnce")
        );
        p.take("UnlessCost");
        if !damaged
            || !about(&mut p, "Defined")
            || !about(&mut p, "UnlessPayer")
            || p.take("UnlessSwitched")? != "True"
            || p.take("UnlessResolveSubs")? != "WhenPaid"
        {
            return self.deny("a hand discarded as another price".to_string());
        }
        let cards: u8 = p.take("NumCards")?.parse().ok()?;
        let (api, mut put) = self.named_step(p.take("SubAbility").as_deref())?;
        if !p.exhausted() || api != "PutCounter" || !about(&mut put, "Defined") {
            return None;
        }
        let kind = counter_kind(&put.take("CounterType")?)?;
        let count: u8 = put.take("CounterNum")?.parse().ok()?;
        let after = put.take("SubAbility");
        if !put.exhausted() {
            return None;
        }
        let you = "PlayerRel::You";
        chain.effects.push(format!(
            "Effect::AsPlayer {{ who: PlayerRel::EventPlayer, effects: &[Effect::MayDo {{ effects: &[\
             Effect::DiscardHand {{ who: {you} }}, \
             Effect::DrawCards {{ amount: Amount::Fixed({cards}) }}, \
             Effect::PlayerCounters {{ who: {you}, kind: {kind}, amount: Amount::Fixed({count}) }}] }}] }}"
        ));
        if let Some(after) = after {
            let watch = self.while_they_have(&after, &kind)?;
            chain.effects.push(watch);
        }
        Some(())
    }

    /// "For as long as they have a contract counter, when they lose the game,
    /// for each artifact and creature they controlled, create a token that's
    /// a copy of it."
    fn while_they_have(&mut self, step: &str, kind: &str) -> Option<String> {
        let (api, mut watch) = self.named_step(Some(step))?;
        if api != "Effect"
            || watch.take("RememberObjects")? != "TriggeredTarget"
            || watch.take("Duration")? != "Permanent"
        {
            return None;
        }
        let triggers = watch.take("Triggers")?;
        let (loses, ends) = triggers.split_once(',')?;
        let trigger = |name: &str| {
            let raw = self.svars.get(name.trim())?;
            let (_, mut parsed) = Params::parse(&format!("DB$ Trigger | {raw}"))?;
            parsed.drop_prose();
            Some(parsed)
        };
        let (mut loses, mut ends) = (trigger(loses)?, trigger(ends)?);
        // The end of the duration: no counter of that kind left.
        let left = ends.take("CheckDefinedPlayer")?;
        let counter = left
            .strip_prefix("Player.IsRemembered+counters_EQ0_")
            .and_then(counter_kind)?;
        let (remove, _) = self.named_step(ends.take("Execute").as_deref())?;
        let ended = ends.take("Mode")? == "Always"
            && ends.take("Static")? == "True"
            && ends.take("TriggerZones").is_some()
            && ends.exhausted()
            && counter == kind
            && remove == "ChangeZone";
        let (copy, mut copied) = self.named_step(loses.take("Execute").as_deref())?;
        let heard = loses.take("Mode")? == "LosesGame"
            && loses.take("ValidPlayer")? == "Player.IsRemembered"
            && loses.exhausted();
        if !watch.exhausted() || !ended || !heard || copy != "CopyPermanent" {
            return None;
        }
        let of = copied.take("Defined")?;
        let mut kinds = Vec::new();
        for of in of
            .strip_prefix("TriggeredLastStateBattlefieldLKICopy.")?
            .split(',')
        {
            kinds.push(of.trim().strip_suffix("+ControlledBy TriggeredPlayer")?);
        }
        if !copied.exhausted() {
            return None;
        }
        let kinds = self.lane_triggers_filter(&kinds.join(","))?;
        Some(format!(
            "Effect::WhenPlayerLoses {{ who: PlayerRel::EventPlayer, while_counter: Some({kind}), \
             remember: {kinds}, effects: &[Effect::CreateCopyOfEachRemembered] }}"
        ))
    }

    fn lane_triggers_cast_filter(&mut self, valid: &str) -> Option<String> {
        let expr = self.filter_expr_in_zone(valid, true)?;
        Some(format!("&{}", self.body.filter_static("TRIGGER", &expr)))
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

    /// `TriggeredCounterMap$ True` on `PutCounter`: "you may put the same
    /// number and kind of counters on it", and with `CounterMapValues$ 1`
    /// "put one of each of those kinds of counters on", of the counters
    /// [`baylee_cards_dsl::Trigger::CountersPut`] was about.
    pub(super) fn lane_triggers_just_put(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
        aimed: bool,
    ) -> Option<Vec<String>> {
        if self.trigger_mode.as_deref() != Some("CounterPlayerAddedAll")
            || self.in_delayed
            || p.take("TriggeredCounterMap").as_deref() != Some("True")
        {
            return self.deny("counters of an event that puts none".to_string());
        }
        // The ability's controller puts them, so it has to be the player who
        // did.
        if !self.counters_put_by_you
            || !matches!(p.take("Placer").as_deref(), None | Some("TriggeredSource"))
        {
            return self.deny("counters another player puts again".to_string());
        }
        let one_of_each = match p.take("CounterMapValues").as_deref() {
            None => false,
            Some("1") => true,
            Some(_) => return None,
        };
        let on = match p.take("Defined").as_deref() {
            Some("Self") if target.is_none() => "TargetSpec::ThisObject".to_string(),
            None if aimed && target.is_some_and(|t| t.starts_with("TargetSpec::Object(")) => {
                target?.to_string()
            }
            _ => return None,
        };
        let mut effect = format!(
            "Effect::PutAllCountersFrom {{ donor: CounterDonor::JustPut {{ \
             one_of_each: {one_of_each} }}, target: {on} }}"
        );
        match p.take("Optional").as_deref() {
            None => {}
            Some("True") => effect = format!("Effect::MayDo {{ effects: &[{effect}] }}"),
            Some(_) => return None,
        }
        // "If it's not a Kree", asked again as the ability resolves (CR
        // 603.4) and of the creature as it last was where it has left.
        if let Some(var) = p.take("ConditionCheckSVar") {
            let valid = self
                .svars
                .get(var.trim())?
                .trim()
                .strip_prefix("TriggeredObject$Valid ")?
                .to_string();
            let expr = self.filter_expr(valid.trim())?;
            let filter = self.body.filter_static("IT_WAS", &expr);
            let is = format!(
                "Condition::ObjectMatches {{ what: &TargetSpec::EventObject, filter: &{filter} }}"
            );
            let condition = match p.take("ConditionSVarCompare").as_deref() {
                Some("EQ0") => format!("Condition::Not(&{is})"),
                None | Some("GE1") => is,
                Some(_) => return None,
            };
            effect = format!(
                "Effect::IfCondition {{ condition: {condition}, then: &[{effect}], otherwise: &[] }}"
            );
        }
        Some(vec![effect])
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

    /// One step whose object is `TriggeredSources`, what dealt the damage, or
    /// `TriggeredSpellAbilityTargets`, the permanents the spell was cast at:
    /// each of them, and then what follows.
    pub(super) fn lane_triggers_those(
        &mut self,
        api: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        p.take("Defined");
        let on_your_turn = match p.take("ConditionPlayerTurn").as_deref() {
            None => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`ConditionPlayerTurn$ {other}`")),
        };
        let step = match api {
            "Tap" => "Effect::TapEventObject".to_string(),
            "Goad" => "Effect::Goad { target: TargetSpec::EventObject }".to_string(),
            "PutCounter" => {
                let code = p.take("CounterType")?;
                let Some(kind) = counter_kind(&code) else {
                    return self.deny(format!("`{code}` counters on each of those"));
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
            "Untap" => "Effect::WithEventObject(&[Effect::UntapTarget])".to_string(),
            "GainControl" => {
                let duration = match p.take("LoseControl").as_deref() {
                    None => "Duration::Permanent",
                    Some("EOT") => "Duration::UntilEndOfTurn",
                    Some(other) => return self.deny(format!("`LoseControl$ {other}`")),
                };
                format!(
                    "Effect::GainControlEx {{ target: TargetSpec::EventObject, \
                     to: PlayerRel::You, duration: {duration}, untap: false, \
                     haste_until_eot: false }}"
                )
            }
            "Pump" => {
                let mut amount = |key: &str| match p.take(key) {
                    None => Some("Amount::Fixed(0)".to_string()),
                    Some(number) => number
                        .strip_prefix('+')
                        .and_then(|n| n.parse::<u8>().ok())
                        .map(|n| format!("Amount::Fixed({n})")),
                };
                let (Some(power), Some(toughness)) = (amount("NumAtt"), amount("NumDef")) else {
                    return self.deny("a `Pump` of each of those by a counted size".to_string());
                };
                let keywords = match p.take("KW").as_deref() {
                    None => "KeywordSet::EMPTY".to_string(),
                    Some(other) => match Self::pump_keyword_bits(other) {
                        Some(bits) => bits,
                        None => return self.deny(format!("`Pump` with `KW$ {other}`")),
                    },
                };
                format!(
                    "Effect::PumpEventObject {{ power: {power}, toughness: {toughness}, \
                     keywords: {keywords}, duration: Duration::UntilEndOfTurn }}"
                )
            }
            "CopyPermanent" => {
                // Any of them is the one there is.
                if p.take("Choices").is_some_and(|which| which != "Card") {
                    return self.deny("a copy of one of those".to_string());
                }
                let mods = match p.take("NonLegendary").as_deref() {
                    None => "",
                    Some("True") => "CopyMod::RemoveSupertype(SupertypeSet::LEGENDARY)",
                    Some(other) => return self.deny(format!("`NonLegendary$ {other}`")),
                };
                format!(
                    "Effect::CreateTokenCopy {{ target: TargetSpec::EventObject, \
                     controller: PlayerRel::You, amount: Amount::Fixed(1), mods: &[{mods}], \
                     tapped: false, attacking: false, haste_until_eot: false, \
                     cleanup: CopyCleanup::None }}"
                )
            }
            other => return self.deny(format!("`{other}` on each of those")),
        };
        let step = if on_your_turn {
            format!(
                "Effect::IfCondition {{ condition: Condition::YourTurn, then: &[{step}], \
                 otherwise: &[] }}"
            )
        } else {
            step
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
        // "Choose up to that many": the number a reflexive ability keeps.
        if let Some(kept) = self.reflexive_amount(raw) {
            return Some(kept);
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
