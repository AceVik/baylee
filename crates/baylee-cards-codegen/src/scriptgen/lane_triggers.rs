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

/// "If no permanents left the battlefield this turn", "if a source you
/// controlled dealt 5 or more damage this turn", written as a flag.
pub(super) fn turn_so_far_flag(p: &mut Params) -> Option<String> {
    if p.peek("Revolt") == Some("None") {
        p.take("Revolt");
        return Some(
            "Condition::Not(&Condition::AmountAtLeast(Amount::LeftZoneThisTurn { \
             filter: &Filter::Any, from: ZoneRef::Battlefield, \
             owner_or_ctrl: PlayerRel::EachPlayer }, 1))"
                .to_string(),
        );
    }
    let each: u8 = p
        .peek("CheckDefinedPlayer")?
        .strip_prefix("You.damageDoneSingleSource GE")?
        .trim()
        .parse()
        .ok()
        .filter(|&each| each > 0)?;
    p.take("CheckDefinedPlayer");
    Some(format!(
        "Condition::DamageDealtThisTurn {{ by: &Filter::ControlledByYou, to: DealtTo::Anything, \
         combat: None, sources: 1, each: {each} }}"
    ))
}

/// "If at least four mana was spent to cast it" and "if no mana was spent to
/// cast it" of a spell on the stack; behind it nobody knows the payment.
pub(super) fn mana_spent_filter(compared: &str) -> Option<String> {
    let at_least = |n: u8| format!("Filter::ManaFromSpentAtLeast(SpentManaSource::Any, {n})");
    let (cmp, bound) = compared.trim().split_at_checked(2)?;
    match (cmp, bound.trim().parse::<u8>().ok()?) {
        ("GE", n) if n >= 1 => Some(at_least(n)),
        ("EQ", 0) => Some(format!("Filter::Not(&{})", at_least(1))),
        _ => None,
    }
}

/// Whether `trigger` binds "it" to the one source of the damage.
pub(super) fn binds_damage_source(trigger: &str) -> bool {
    trigger.starts_with("Trigger::DamageAtOnce {") && trigger.contains("once: OncePer::Source")
}

/// The player of a `ValidPlayer$` or a damage trigger's `ValidTarget$`.
pub(super) fn player_of(valid: &str) -> Option<&'static str> {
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

/// "Whenever another player attacks with two or more creatures, they draw a
/// card if none of those creatures attacked you": whom they attacked is
/// settled as the ability triggers, whatever leaves combat before it
/// resolves. Only a trigger on the declaration that asks nothing else.
pub(super) fn settled_as_it_triggers(
    trigger: &str,
    effects: String,
    condition: String,
) -> (String, String) {
    let asked = trigger
        .starts_with("Trigger::AttackersNumber {")
        .then(|| effects.strip_prefix("Effect::IfCondition { condition: "))
        .flatten()
        .and_then(|rest| rest.strip_suffix("], otherwise: &[] }"))
        .and_then(|rest| rest.split_once(", then: &["))
        .filter(|(asked, then)| {
            condition.is_empty()
                && asked.starts_with("Condition::BattlefieldCountAtMost(")
                && then.matches("Effect::").count() == 1
        });
    match asked {
        Some((asked, then)) => (
            then.to_string(),
            format!(", condition = Some(Condition::TriggerOnly(&{asked}))"),
        ),
        None => (effects, condition),
    }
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
    pub(super) fn lane_triggers_condition(&mut self, var: &str, compare: &str) -> Option<String> {
        let count = self.svars.get(var.trim()).map_or(var, String::as_str);
        let count = count.trim().to_string();
        if let Some(condition) = self.turn_so_far_condition(&count, compare.trim()) {
            return Some(condition);
        }
        let holds = match count.as_str() {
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

    /// `CheckOnTriggeredCard$`: "if 4 or more damage was dealt to it this
    /// turn" of a creature that died, "if that player had another land enter
    /// the battlefield under their control this turn" of a land that entered.
    fn checked_on_the_card(&mut self, p: &mut Params, trigger: &str) -> Option<String> {
        let (var, compare) = p.peek("CheckOnTriggeredCard")?.trim().split_once(' ')?;
        let (least, _) = number_range(compare.trim()).filter(|(_, most)| most.is_none())?;
        let count = self.svars.get(var)?.trim().to_string();
        let filter = if count == "Count$TotalDamageReceivedThisTurn" {
            trigger
                .starts_with("Trigger::Dies(")
                .then(|| format!("Filter::DealtDamageThisTurnAtLeast({least})"))?
        } else {
            let entered = count
                .strip_prefix("Count$ThisTurnEntered_Battlefield_")?
                .strip_suffix(".ControlledBy CardController")?;
            if !trigger.starts_with("Trigger::EntersBattlefield(") {
                return None;
            }
            let entered = self.lane_triggers_filter(entered)?;
            format!("Filter::ControllerHadEnterThisTurn {{ filter: {entered}, at_least: {least} }}")
        };
        p.take("CheckOnTriggeredCard");
        Some(filter)
    }

    /// What an enters trigger asks beside its filter: "if that creature has
    /// greater power or toughness than this" (CR 702.100a says it of evolve,
    /// *Sharp-Eyed Rookie* of itself), and adamant's three mana of one color.
    pub(super) fn lane_triggers_entry_condition(
        &mut self,
        p: &mut Params,
        trigger: &str,
    ) -> Option<String> {
        if let Some(filter) = self.checked_on_the_card(p, trigger) {
            return Some(format!(
                "Condition::ObjectMatches {{ what: &TargetSpec::EventObject, filter: &{filter} }}"
            ));
        }
        if trigger.starts_with("Trigger::EntersBattlefield(")
            && p.peek("Condition") == Some("Evolve")
        {
            p.take("Condition");
            return Some("Condition::EvolveFromEvent".to_string());
        }
        let color = p.peek("Adamant")?;
        if trigger != "Trigger::ETB" {
            return None;
        }
        let clause = Self::wave16a_adamant_condition(color)?;
        p.take("Adamant");
        Some(clause)
    }

    /// "If that player controls more lands than each other player", asked in
    /// a step of that player's. `valid` is what is counted, `filter` the
    /// same as a filter.
    pub(super) fn active_player_controls_most(
        &self,
        valid: &str,
        filter: &str,
        compare: &str,
    ) -> Option<String> {
        let others = self.svars.get(compare.strip_prefix("GT")?.trim())?.trim();
        let counted = others
            .strip_prefix("PlayerCountDefinedNonTriggeredPlayer$HighestValid ")?
            .trim();
        let base = counted
            .strip_suffix(".YouCtrl")
            .or_else(|| counted.strip_suffix("+YouCtrl"))?;
        (base == valid).then(|| {
            format!(
                "Condition::ControlsMoreThanEachOther {{ who: PlayerRel::ActivePlayer, \
                 filter: &{filter} }}"
            )
        })
    }

    /// The sources of damage a clause counts. An emblem you control is a
    /// source you control, like a card.
    fn damage_source_filter(&mut self, valid: &str) -> Option<String> {
        match valid {
            "Card" => Some("&Filter::Any".to_string()),
            "Card.YouCtrl,Emblem.YouCtrl" => self.lane_triggers_filter("Card.YouCtrl"),
            _ => self.lane_triggers_filter(valid),
        }
    }

    /// To whom or what damage was dealt. A permanent is looked at as it is
    /// now or as it left, so who controls it is not asked.
    fn dealt_to(&mut self, valid: &str) -> Option<String> {
        if matches!(valid, "Player,Permanent" | "Permanent,Player") {
            return Some("DealtTo::Anything".to_string());
        }
        if let Some(player) = player_of(valid) {
            return Some(format!("DealtTo::Player({player})"));
        }
        let words = || valid.split([',', '.', '+']).map(str::trim);
        if words().any(|word| {
            matches!(word, "Player" | "You" | "Opponent")
                || word.contains("Ctrl")
                || word.contains("Control")
        }) {
            return None;
        }
        Some(format!(
            "DealtTo::Permanent({})",
            self.lane_triggers_filter(valid)?
        ))
    }

    /// What was done this turn, and who controls none of something ("if a
    /// player was dealt combat damage by a Zombie this turn").
    fn turn_so_far_condition(&mut self, count: &str, compare: &str) -> Option<String> {
        if let Some(rest) = count.strip_prefix("Count$NumDamageThisTurn ") {
            let (by, to) = rest.trim().split_once(' ')?;
            let sources = number_range(compare).filter(|(_, max)| max.is_none())?.0;
            let by = self.damage_source_filter(by.trim())?;
            let to = self.dealt_to(to.trim())?;
            return Some(format!(
                "Condition::DamageDealtThisTurn {{ by: {by}, to: {to}, combat: None, \
                 sources: {sources}, each: 1 }}"
            ));
        }
        if let Some(rest) = count
            .strip_prefix("PlayerCountDefinedRegistered$HasPropertywasDealtCombatDamageThisTurnBy ")
        {
            // "By a Zombie" is followed by the number of players it asks for.
            let by = rest.strip_suffix(" GE1").unwrap_or(rest).trim();
            if by.contains(' ') || !matches!(compare, "GE1" | "GT0") {
                return None;
            }
            let by = self.damage_source_filter(by)?;
            return Some(format!(
                "Condition::DamageDealtThisTurn {{ by: {by}, \
                 to: DealtTo::Player(PlayerRel::EachPlayer), combat: Some(true), \
                 sources: 1, each: 1 }}"
            ));
        }
        if let Some(valid) = count.strip_prefix("PlayerCountPlayers$LowestValid ") {
            let base = valid
                .trim()
                .strip_suffix(".YouCtrl")
                .or_else(|| valid.trim().strip_suffix("+YouCtrl"))?;
            let most = match compare.split_at_checked(2)? {
                ("EQ", "0") => 0,
                ("LE", n) => n.parse::<u8>().ok()?,
                ("LT", n) => n.parse::<u8>().ok()?.checked_sub(1)?,
                _ => return None,
            };
            let filter = self.lane_triggers_filter(base)?;
            return Some(format!(
                "Condition::APlayerControlsAtMost({filter}, {most})"
            ));
        }
        if let Some(rest) = count.strip_prefix("Count$IsPrime ") {
            // The number that has to be prime, and what the count is if it
            // is one: "and a land entered under your control this turn".
            let parts: Vec<String> = rest.trim().split('.').map(str::to_string).collect();
            let [number, then, otherwise] = parts.as_slice() else {
                return None;
            };
            if otherwise != "0" || !matches!(compare, "GE1" | "GT0") {
                return None;
            }
            let number = self.svars.get(number.as_str())?.trim().to_string();
            // Nothing is remembered before the ability has done anything.
            let number = number.replace("+!IsRemembered", "");
            let amount = self.count_expr(&number)?;
            let also = self.svar_condition_clause(then, "GE1")?;
            return Some(format!(
                "Condition::All(&[Condition::AmountIsPrime({amount}), {also}])"
            ));
        }
        let spells_and_lands = [
            (
                "Count$ThisTurnCast_Card.YouCtrl+!wasCastFromYourHand",
                "PlayerCountPropertyYou$LandsPlayed Card.!inRealZoneHand,Card.YouDontOwn",
                "PlayedFrom::AnywhereButYourHand",
            ),
            (
                "Count$ThisTurnCast_Card.YouCtrl+wasCastFromExile",
                "PlayerCountPropertyYou$LandsPlayed Card.inRealZoneExile",
                "PlayedFrom::Exile",
            ),
        ];
        for (spells, lands, from) in spells_and_lands {
            let Some(plus) = count
                .strip_prefix(spells)
                .and_then(|rest| rest.strip_prefix("/Plus."))
            else {
                continue;
            };
            if self.svars.get(plus.trim()).map(|s| s.trim()) != Some(lands) {
                return None;
            }
            let played = format!("Condition::PlayedThisTurnFrom({from})");
            return match compare {
                "GE1" | "GT0" => Some(played),
                "EQ0" | "LT1" => Some(format!("Condition::Not(&{played})")),
                _ => None,
            };
        }
        None
    }

    /// "If two or more of those creatures are attacking you and/or
    /// planeswalkers you control": how many, asked of the attackers as they
    /// were declared.
    pub(super) fn attackers_at_you_or_yours(&self, p: &mut Params) -> Option<String> {
        if p.has("ValidAttackers") || p.has("ValidAttackersAmount") || p.has("AttackedTarget") {
            return None;
        }
        let count = self.svars.get(p.peek("CheckSVar")?)?.trim();
        if count != "Count$ValidAll Creature.attackingYouOrYourPWLKI" {
            return None;
        }
        p.take("CheckSVar");
        Some(p.take("SVarCompare").unwrap_or_else(|| "GE1".into()))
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
        p: &Params,
    ) -> Option<Option<String>> {
        let mut players = Vec::new();
        let mut permanents = Vec::new();
        for alternative in targets.split(',').map(str::trim) {
            if let Some(player) = player_of(alternative) {
                players.push(player);
            } else {
                permanents.push(alternative);
            }
        }
        let new_player = players.iter().any(|rel| *rel != "PlayerRel::You");
        if !new_player && !self.names_the_spells_targets(p.peek("Execute")) {
            return None;
        }
        let player = match players[..] {
            [] => "None".to_string(),
            [player] => format!("Some({player})"),
            _ => return Some(self.deny(format!("a spell that targets `{targets}`"))),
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
                return Some(self.deny(format!("a spell that targets `{targets}`")));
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
            match self.lane_triggers_filter(&kept.join(",")) {
                Some(filter) => format!("Some({filter})"),
                None => return Some(None),
            }
        };
        let spell = if spell == "Card" || (spell.strip_prefix("Card") == Some(whose)) {
            "&Filter::Any".to_string()
        } else {
            match self.filter_expr_in_zone(spell, true) {
                Some(expr) => format!("&{}", self.body.filter_static("TRIGGER", &expr)),
                None => return Some(None),
            }
        };
        Some(Some(format!(
            "Trigger::SpellCastAt {{ who: {who}, spell: {spell}, player: {player}, \
             permanent: {permanent}, only: {only} }}"
        )))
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
        let mut spells = Vec::new();
        let mut ability = None;
        for alternative in kinds.split(',').map(str::trim) {
            match cast_or_activated(alternative) {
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
                     with_x: false }})"
                )
            }
        };
        Some(format!(
            "Trigger::SpellOrAbility {{ who: {who}, spell: {spell}, ability: {ability} }}"
        ))
    }

    pub(super) fn lane_triggers_cast_filter(&mut self, valid: &str) -> Option<String> {
        let expr = self.filter_expr_in_zone(valid, true)?;
        Some(format!("&{}", self.body.filter_static("TRIGGER", &expr)))
    }

    /// "You may choose new targets for that spell", and "change the target to
    /// enchanted creature if able", of the spell that set the ability off.
    pub(super) fn triggering_spell_change_targets(
        &self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if target.is_some() || self.trigger_mode.as_deref() != Some("SpellCast") {
            return None;
        }
        if !matches!(p.take("TargetType").as_deref(), None | Some("Spell")) {
            return None;
        }
        let optional = p.take("Optional");
        let magnet = p.take("DefinedMagnet");
        Some(vec![match (optional.as_deref(), magnet.as_deref()) {
            (Some("True"), None) => "Effect::MayDo { effects: &[Effect::WithEventObject(&[\
                 Effect::ChooseNewTargets])] }"
                .to_string(),
            (None, Some("Enchanted")) => "Effect::WithEventObject(&[Effect::ChangeTarget { \
                 to: &Filter::AttachedToBySource }])"
                .to_string(),
            _ => return None,
        }])
    }

    pub(super) fn lane_triggers_filter(&mut self, valid: &str) -> Option<String> {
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

    /// "Draw a card, then discard a card" is not optional, also where the
    /// line says `Optional$ True`.
    pub(super) fn drop_a_may_nobody_printed(&self, api: &str, p: &mut Params) {
        if api == "Discard"
            && p.peek("Mode") == Some("TgtChoose")
            && matches!(p.peek("NumCards"), None | Some("1"))
            && p.peek("Optional") == Some("True")
        {
            let printed = self.oracle.to_ascii_lowercase();
            if printed.contains("draw a card, then discard a card.")
                && !printed.contains("may discard")
                && !printed.contains("may draw")
            {
                p.take("Optional");
            }
        }
    }

    /// "You may reveal the top card of your library. If a land card is
    /// revealed this way, put it onto the battlefield tapped": revealing it
    /// is the choice, and nothing after it.
    pub(super) fn may_reveal_the_top_card(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let printed = self.oracle.to_ascii_lowercase();
        if target.is_some()
            || !printed.contains("you may reveal the top card of your library. if a")
            || printed.contains("revealed this way, you may")
        {
            return None;
        }
        let mut line = p.clone();
        let mut is = |key: &str, value: &str| line.take(key).as_deref() == Some(value);
        if !(is("DigNum", "1")
            && is("Reveal", "True")
            && is("Optional", "True")
            && is("ChangeNum", "1")
            && is("DestinationZone", "Battlefield")
            && is("DestinationZone2", "Library")
            && is("LibraryPosition2", "0"))
        {
            return None;
        }
        let tapped = line.take("Tapped").as_deref() == Some("True");
        let valid = line.take("ChangeValid")?;
        if !line.exhausted() {
            return None;
        }
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let filter = self.body.filter_static("REVEALED", &expr);
        *p = line;
        Some(vec![format!(
            "Effect::MayDo {{ effects: &[Effect::PeekAndReveal {{ library: PlayerRel::You, \
             count: Amount::Fixed(1), reveal_all: true, reveal_chosen: false, \
             filter: &{filter}, min_pick: 1, max_pick: 1, \
             picked: PeekPickDest::Battlefield {{ tapped: {tapped} }}, \
             rest: PeekRestDest::StayInOrder, if_picked: &[] }}] }}"
        )])
    }

    /// "Return two creatures you control to their owner's hand": both at one
    /// time, and what there is where there are fewer.
    pub(super) fn return_several_to_hand(
        &mut self,
        p: &mut Params,
        count: i64,
    ) -> Option<Vec<String>> {
        let count = u8::try_from(count).ok().filter(|count| *count > 1)?;
        if !matches!(p.peek("DefinedPlayer"), None | Some("You")) {
            return None;
        }
        let mut line = p.clone();
        line.take("DefinedPlayer");
        let valid = line.take("ChangeType")?;
        if !line.exhausted() {
            return None;
        }
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("RETURN", &expr);
        *p = line;
        Some(vec![format!(
            "Effect::ChooseCard {{ chooser: PlayerRel::You, zone: ChooseZone::Battlefield, \
             filter: &{filter}, min: {count}, max: Amount::Fixed({count}), \
             movement: ChooseMove::Hand, then: &[] }}"
        )])
    }

    /// "Put your choice of a first strike, vigilance or lifelink counter on
    /// this creature / on equipped creature".
    pub(super) fn choice_of_counters(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        let kinds: Option<Vec<String>> = p
            .take("CounterType")?
            .split(',')
            .map(|kind| counter_kind(kind.trim()))
            .collect();
        let attached = match p.take("Defined").as_deref() {
            Some("Self") if target.is_none() && !self.on_a_spell => false,
            Some("Equipped" | "Enchanted") if target.is_none() && !self.on_a_spell => true,
            _ => return self.deny("a choice of counters on something else".to_string()),
        };
        let amount = self.amount_or_count_ext(p.take("CounterNum").as_deref().unwrap_or("1"))?;
        let kinds = kinds?.join(", ");
        Some(vec![if attached {
            format!(
                "Effect::RepeatEachObject {{ zone: ZoneSel::Battlefield, \
                 filter: &Filter::AttachedToBySource, only_found: false, \
                 then: &[Effect::PutCounterChoice {{ target: TargetSpec::EventObject, \
                 choices: &[{kinds}], amount: {amount} }}] }}"
            )
        } else {
            format!(
                "Effect::PutCounterChoice {{ target: TargetSpec::ThisObject, \
                 choices: &[{kinds}], amount: {amount} }}"
            )
        }])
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
        let source_filter = self.lane_triggers_damage_source(source)?;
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

    /// The source of `Trigger::DamageAtOnce` and `Trigger::DamagedBySource`.
    pub(super) fn lane_triggers_damage_source(&mut self, source: Option<&str>) -> Option<String> {
        match source {
            // "An instant or sorcery spell you control": the card's ability
            // that triggers when it is cycled deals damage too and is none.
            Some(valid) if valid.split(',').all(names_a_spell) => {
                let expr = self.filter_expr(valid)?;
                let spell = format!("Filter::And(&[Filter::InZone(ZoneRef::Stack), {expr}])");
                Some(format!("&{}", self.body.filter_static("TRIGGER", &spell)))
            }
            _ => self.damage_source_filter(source.unwrap_or("Card")),
        }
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

    /// Whether the two modes of a trigger are cumulative upkeep with a price
    /// that is something done (CR 702.24a): each puts the age counter on, and
    /// the second sacrifices the permanent.
    pub(super) fn is_cumulative_upkeep_in_modes(&self, choices: &str) -> bool {
        let ages = |name: &str| {
            let line = self.svars.get(name)?;
            let (api, p) = Params::parse(line)?;
            (api == "PutCounter"
                && p.peek("CounterType") == Some("AGE")
                && p.peek("CounterNum") == Some("1")
                && p.peek("Defined") == Some("Self"))
            .then(|| p.peek("SubAbility").map(str::to_string))
            .flatten()
        };
        let sacrifices = |name: &str| {
            self.svars.get(name).is_some_and(|line| {
                Params::parse(line).is_some_and(|(api, mut p)| {
                    api == "Sacrifice"
                        && matches!(p.take("Defined").as_deref(), None | Some("Self"))
                        && p.exhausted()
                })
            })
        };
        let Some((pay, not)) = choices.split_once(',') else {
            return false;
        };
        ages(pay.trim()).is_some() && ages(not.trim()).is_some_and(|rest| sacrifices(rest.trim()))
    }

    /// That ability as the keyword has it: it goes on the stack without a
    /// choice, and whether the price is paid is asked as it resolves, after
    /// the age counter was put on (CR 702.24a).
    pub(super) fn cumulative_upkeep_in_modes(
        &mut self,
        trigger: &str,
        choices: &str,
    ) -> Option<()> {
        if trigger != "Trigger::StepBegin { step: StepKind::Upkeep, whose: PlayerRel::You }" {
            return self.deny("cumulative upkeep in somebody else's upkeep".to_string());
        }
        let modes = self.read_charm_modes(choices)?;
        let age = "Effect::AddCounter { kind: counters::AGE, amount: Amount::Fixed(1) }, ";
        let price = modes.first().and_then(|(mode, target, _, _)| {
            let effects = mode.strip_prefix("mode!(&[")?.strip_suffix("])")?;
            let price = effects.strip_prefix(age)?;
            (target.is_none() && modes.len() == 2).then(|| price.to_string())
        });
        let Some(price) = price else {
            return self.deny("cumulative upkeep with a price of this form".to_string());
        };
        // One question for the whole price, so one instruction for it.
        if Self::split_top_level_items(&price).len() != 1 {
            return self.deny("cumulative upkeep with a price in several parts".to_string());
        }
        let price = as_often_as_age_counters(&price);
        self.body.abilities.push(format!(
            "triggered!({trigger}, &[{age}Effect::ChooseOne {{ choices: &[{price}, \
             Effect::SacrificeSelf] }}], \
             condition = Some(Condition::SourceMatches(&Filter::InZone(ZoneRef::Battlefield))))"
        ));
        Some(())
    }

    /// Whether a static of an Aura or Equipment gives the creature a trigger
    /// the card does not say it has: what a permanent grants stands in
    /// quotation marks, and without any the trigger is the attachment's own.
    pub(super) fn is_trigger_of_the_attachment(&self, spec: &str) -> bool {
        !self.oracle.contains('"')
            && Params::parse(spec).is_some_and(|(mode, p)| {
                mode == "Continuous"
                    && p.has("AddTrigger")
                    && matches!(p.peek("AffectedDefined"), Some("Enchanted" | "Equipped"))
            })
    }

    /// That static without the trigger, and the trigger as the attachment's.
    /// Of the triggers only "whenever a creature dealt damage by enchanted
    /// creature this turn dies" is read, with a counter on that creature.
    pub(super) fn trigger_of_the_attachment(&mut self, spec: &str) -> Option<()> {
        let name = |key: &str| {
            spec.split(" | ")
                .find_map(|part| part.trim().strip_prefix(key))
                .map(|value| value.trim().to_string())
        };
        let granted = name("AddTrigger$").and_then(|name| self.svars.get(name.as_str()).cloned());
        let Some(granted) = granted else {
            return self.deny("a trigger of its own with no `SVar`".to_string());
        };
        let rest: Vec<&str> = spec
            .split(" | ")
            .filter(|part| {
                let part = part.trim();
                !part.starts_with("AddTrigger$") && !part.starts_with("AddSVar$")
            })
            .collect();
        self.static_ability(&rest.join(" | "))?;
        let own = granted.replace(".DamagedBy |", ".DamagedBy Enchanted |");
        self.trigger_mode = None;
        self.on_printed_trigger = true;
        self.triggered(&own)?;
        let on_this = "&[Effect::AddCounter { kind: ";
        let on_that = "&[Effect::AddCounterFilter { filter: &Filter::AttachedToBySource, kind: ";
        let read = self.body.abilities.pop()?;
        if !read.starts_with("triggered!(Trigger::DiesAfterDamageByAttached(")
            || read.matches("Effect::").count() != 1
            || !read.contains(on_this)
        {
            return self.deny("a trigger of its own of another form".to_string());
        }
        self.body.abilities.push(read.replace(on_this, on_that));
        Some(())
    }
}

/// "For each age counter on it" as a plain repetition, the form every finished
/// card with such a price has.
fn as_often_as_age_counters(price: &str) -> String {
    price
        .strip_prefix("Effect::RepeatProcess { effects: &[")
        .and_then(|rest| {
            rest.strip_suffix(
                "], max_times: Some(Amount::CountersOnSource(counters::AGE)), \
                 pre_condition: None, post_condition: None, optional: false, \
                 optional_before_first: false, per_pass_this_way: false }",
            )
        })
        .map_or_else(
            || price.to_string(),
            |once| {
                format!(
                    "Effect::Repeat {{ times: Amount::CountersOnSource(counters::AGE), \
                     effects: &[{once}] }}"
                )
            },
        )
}

/// "This creature or another creature is returned to **your** hand": when one
/// alternative of the `ValidCard$` says whose card it is, the source's own
/// alternative has to say it too, since a card goes to its owner's hand and
/// somebody else may control the source.
pub(super) fn to_your_hand(valid: &str) -> String {
    let alternatives: Vec<&str> = valid.split(',').map(str::trim).collect();
    let owned = |alternative: &&str| {
        alternative
            .split_once('.')
            .is_some_and(|(_, atoms)| atoms.split('+').any(|atom| atom == "YouOwn"))
    };
    if !alternatives.iter().any(owned) {
        return valid.to_string();
    }
    let said: Vec<&str> = alternatives
        .into_iter()
        .map(|it| {
            if it == "Card.Self" {
                "Card.Self+YouOwn"
            } else {
                it
            }
        })
        .collect();
    said.join(",")
}
