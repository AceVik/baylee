//! Lane "statics": sentences that change one rule of the game
//! (`Modifier::Rule`, `StaticRule` in the DSL).
//!
//! One reader for all of them ([`Tx::lane_rule_static`]): the mode says which
//! rule, its own parameters say of whom, and what every static ability may carry
//! besides (zone, condition, prose) is read once at the end. A form an older
//! reader has stays there, so no card that was read changes its words.

use super::lane_static::LaneRead;
use super::statics::StaticEffectZone;
use super::{Params, Tx};

/// The players a rule is said of.
fn players_named(raw: &str) -> Option<&'static str> {
    Some(match raw {
        "You" => "PlayerRel::You",
        "Player" => "PlayerRel::EachPlayer",
        "Opponent" | "Player.Opponent" => "PlayerRel::EachOpponent",
        "Player.!Active" => "PlayerRel::NonactivePlayers",
        "Player.EnchantedBy" => "PlayerRel::EnchantedPlayer",
        _ => return None,
    })
}

/// Which activated abilities a script's `ValidSA$` names.
fn activations_named(raw: Option<&str>) -> Option<&'static str> {
    Some(match raw {
        None | Some("Activated") => "Activations::Every",
        Some("Activated.!ManaAbility") => "Activations::NotMana",
        Some("Activated.!ManaAbility+!Loyalty") => "Activations::NeitherManaNorLoyalty",
        Some("Activated.Loyalty") => "Activations::Loyalty",
        Some("Activated.hasTapCost") => "Activations::WithTapSymbol",
        Some("Activated.Cycling") => "Activations::Of(ActivatedAbilityKind::Cycling)",
        Some("Activated.PowerUp") => "Activations::Of(ActivatedAbilityKind::PowerUp)",
        Some(_) => return None,
    })
}

/// The player-scoped rule `rule { who, .. }` for the players in `raw`.
pub(super) fn rule_for_players(rule: &str, raw: &str, more: &str) -> Option<String> {
    let who = players_named(raw)?;
    Some(format!(
        "Modifier::Rule(StaticRule::{rule} {{ who: {who}{more} }})"
    ))
}

/// The ability a creature is tapped for to crew a Vehicle.
const CREWING: &str = "Activated.Crew+Vehicle";

/// Whether the mode with these parameters is read here.
fn is_rule(mode: &str, p: &Params) -> bool {
    match mode {
        "IgnoreLegendRule" => !matches!(
            p.peek("ValidCard"),
            Some("Permanent.YouCtrl" | "Card.YouCtrl")
        ),
        "CantAttach" => matches!(p.peek("ValidCard"), Some("Card.Self" | "Card.Equipment")),
        "CanBlockIfShadow"
        | "CanBlockIfReach"
        | "ActivateAbilityAsIfHaste"
        | "NumLoyaltyAct"
        | "CantBeCopied" => true,
        // With `ValidSA$` it is said of one card's own grant (`zone_grants`).
        "CantBeBeamedUp" => !p.has("ValidSA"),
        // Without a defender it is the older cap on all attackers together.
        "AttackRestrict" => p.has("ValidDefender"),
        "Activations" => p.peek("ValidSA") == Some("Activated.PowerUp"),
        // A number said of crewing and saddling both is the older bonus.
        "TapPowerValue" => {
            p.peek("Value") == Some("Toughness") || p.peek("ValidSA") == Some(CREWING)
        }
        "CastWithFlash" => p.peek("ValidSA") == Some("Activated.Equip"),
        // Said of every land and every player it is the older reader's.
        "CantPlayLand" => p.has("Player") || p.has("ValidCard") || p.has("Origin"),
        "CantBeActivated" => {
            matches!(
                p.peek("ValidSA"),
                Some(
                    "Activated.Loyalty"
                        | "Activated.Cycling"
                        | "Activated.PowerUp"
                        | "Activated.hasTapCost"
                        | "Activated.!ManaAbility+!Loyalty"
                )
            ) || p.peek("AffectedZone") == Some("Graveyard")
                || matches!(
                    p.peek("Activator"),
                    Some("Player.!Active" | "Player.EnchantedBy")
                )
                || p.peek("ValidCard") == Some("Card.NamedCard")
                    && matches!(p.peek("ValidSA"), None | Some("Activated"))
        }
        _ => false,
    }
}

impl Tx<'_> {
    /// A static ability that changes one rule of the game for what it names.
    pub(super) fn lane_rule_static(&mut self, mode: &str, p: &Params) -> LaneRead<()> {
        if !is_rule(mode, p) {
            return LaneRead::NotMine;
        }
        LaneRead::Mine(self.read_rule_static(mode, p.clone()))
    }

    /// `Replicate:<mana>` granted to spells on the stack (CR 702.56a).
    pub(super) fn lane_granted_replicate(&self, word: &str) -> Option<String> {
        let mana = word
            .strip_prefix("Replicate:")
            .and_then(|raw| super::printed_mana(raw.trim()))
            .filter(|mana| !mana.contains('X'))
            .filter(|mana| baylee_core::mana::ManaCost::try_parse(mana).is_ok());
        let Some(mana) = mana else {
            return self.deny(format!("a granted `{word}`"));
        };
        Some(format!("Modifier::GrantReplicate(mana!(\"{mana}\"))"))
    }

    /// "Recover [cost]" (CR 702.59a): a trigger of the card in its graveyard,
    /// where a creature that dies with it does not find it (CR 603.10a).
    pub(super) fn lane_recover(&mut self, cost: &str) -> Option<()> {
        let cost = cost.trim();
        let back = "Effect::bounce(TargetSpec::ThisObject)";
        let effects = if let Some(life) = cost
            .strip_prefix("PayLife<")
            .and_then(|life| life.strip_suffix('>'))
        {
            let life = life.split_once('/').map_or(life, |(n, _)| n);
            let Some(life) = self.amount_or_count_ext(life) else {
                return self.deny(format!("keyword `Recover:{cost}`"));
            };
            format!(
                "Effect::PlayerMayPayLifeThen {{ player: PlayerRel::You, life: {life}, \
                 effects: &[{back}] }}, \
                 Effect::IfCondition {{ condition: Condition::SourceInZone(ZoneRef::Graveyard), \
                 then: &[Effect::ExileSource], otherwise: &[] }}"
            )
        } else {
            let mana = super::printed_mana(cost)
                .filter(|mana| baylee_core::mana::ManaCost::try_parse(mana).is_ok());
            let Some(mana) = mana.filter(|_| !cost.contains('X')) else {
                return self.deny(format!("keyword `Recover:{cost}`"));
            };
            format!(
                "Effect::PlayerMayPayManaEachThenElse {{ player: PlayerRel::You, \
                 each: mana!(\"{mana}\"), times: Amount::Fixed(1), paid: &[{back}], \
                 unpaid: &[Effect::ExileSource] }}"
            )
        };
        let filter = self.body.filter_static(
            "RECOVER",
            "Filter::And(&[Filter::CREATURE, Filter::OwnedByYou, Filter::Another])",
        );
        self.body.abilities.push(format!(
            "triggered!(Trigger::Dies(&{filter}), &[{effects}], zone = TriggerZone::Graveyard)"
        ));
        self.body.notes.push("recover".to_string());
        Some(())
    }

    /// "Harmonize [cost]" (CR 702.180a), a rule of the card in its graveyard.
    pub(super) fn lane_harmonize(&mut self, cost: &str) -> Option<()> {
        let (x, rest) = match cost.trim().strip_prefix("X ") {
            Some(rest) => ("{X}", rest),
            None => ("", cost.trim()),
        };
        let mana = super::printed_mana(rest)
            .map(|mana| format!("{x}{mana}"))
            .filter(|mana| baylee_core::mana::ManaCost::try_parse(mana).is_ok());
        let Some(mana) = mana.filter(|_| self.is_spell_card_type()) else {
            return self.deny(format!("keyword `Harmonize:{cost}`"));
        };
        self.body.abilities.push(format!(
            "static_ability!(Filter::This, Modifier::Harmonize(mana!(\"{mana}\")), \
             zone = ZoneRef::Graveyard)"
        ));
        self.body.notes.push("harmonize".to_string());
        Some(())
    }

    /// "Web-slinging [cost]" (CR 702.188a): the spell may be cast for that mana
    /// and a tapped creature its caster controls, returned to its owner's hand,
    /// rather than for its mana cost.
    pub(super) fn lane_web_slinging(&mut self, mana: &str) -> Option<()> {
        if self.has_evoke || !self.body.alternative_costs.is_empty() {
            return self.deny("a second alternative cost beside `Web-slinging`".to_string());
        }
        if mana.contains(['<', 'X']) {
            return self.deny("keyword `Web-slinging`".to_string());
        }
        let before = std::mem::replace(&mut self.in_alternative_cost, true);
        let pieces = self.cost_pieces(&format!(
            "{} Return<1/Creature.YouCtrl+tapped>",
            mana.trim()
        ));
        self.in_alternative_cost = before;
        let (mana, parts) = pieces?;
        if mana.is_empty()
            || !matches!(parts.as_slice(), [part] if part.starts_with("ReturnToHand("))
        {
            return self.deny("keyword `Web-slinging`".to_string());
        }
        let cost = crate::body::cost_literal(&mana, &parts);
        self.body.alternative_costs.push(format!(
            "AlternativeCost {{ cost: {cost}, condition: AltCondition::Always }}"
        ));
        self.body.notes.push("web-slinging".to_string());
        Some(())
    }

    fn read_rule_static(&mut self, mode: &str, mut p: Params) -> Option<()> {
        let refusal = format!("static ability `S: Mode$ {mode}`");
        p.drop_prose();
        if !matches!(p.take("Secondary").as_deref(), None | Some("True")) {
            return self.deny(refusal);
        }
        let zone = if mode == "CantBeCopied" && p.take("EffectZone").as_deref() == Some("Stack") {
            StaticEffectZone::Explicit("ZoneRef::Stack")
        } else {
            self.take_static_effect_zone(&mut p, mode)?
        };
        let Some((filter, rule)) = self.rule_and_subject(mode, &mut p) else {
            return self.deny(refusal);
        };
        let condition = self.static_conditions(&mut p, &refusal)?;
        if !p.exhausted() {
            return self.deny(refusal);
        }
        self.body.abilities.push(Self::format_static_expr(
            &filter,
            &format!("Modifier::Rule(StaticRule::{rule})"),
            zone,
            &condition,
        ));
        Some(())
    }

    /// Whom the ability is about, as its filter, and the rule it changes.
    #[allow(clippy::too_many_lines)] // One arm per kind of line.
    fn rule_and_subject(&mut self, mode: &str, p: &mut Params) -> Option<(String, String)> {
        Some(match mode {
            // "The legend rule doesn't apply", of everything when it names nothing.
            "IgnoreLegendRule" => (
                match p.take("ValidCard") {
                    Some(valid) => self.filter_expr(&valid)?,
                    None => "Filter::Any".to_string(),
                },
                "NoLegendRule".to_string(),
            ),
            // Both wordings, "as though it had shadow" and "as though they
            // didn't have shadow": what a blocker with shadow of its own loses
            // by the second is another line of the same card.
            "CanBlockIfShadow" => {
                if p.take("ValidAttacker").as_deref() != Some("Creature.withShadow") {
                    return None;
                }
                let blocker = p.take("ValidBlocker")?;
                (
                    self.filter_expr(&blocker)?,
                    "BlocksDespiteShadow".to_string(),
                )
            }
            "CanBlockIfReach" => {
                let attackers = p.take("ValidAttacker")?;
                let blocker = p.take("ValidBlocker")?;
                (
                    self.filter_expr(&blocker)?,
                    self.rule_with_filter("BlocksAsThoughWithReach", &attackers)?,
                )
            }
            // "Can be attached only to a legendary creature" is said about the
            // creatures it can't be attached to; "can't be equipped" about
            // every Equipment.
            "CantAttach" => {
                let attachments = p.take("ValidCard")?;
                let hosts = p.take("Target")?;
                (
                    self.filter_expr(&attachments)?,
                    self.rule_with_filter("CantBeAttachedTo", &hosts)?,
                )
            }
            "CantBeBeamedUp" => (
                self.filter_expr(&p.take("ValidCard")?)?,
                "CantBeBeamedUp".to_string(),
            ),
            "AttackRestrict" => {
                let count: u8 = p.take("MaxAttackers")?.parse().ok()?;
                match p.take("ValidDefender").as_deref()? {
                    "Card.Self" => (
                        "Filter::This".to_string(),
                        format!("AttackedByAtMost({count})"),
                    ),
                    "You" => (
                        "Filter::Any".to_string(),
                        format!("YouAreAttackedByAtMost({count})"),
                    ),
                    _ => return None,
                }
            }
            // "… can be activated an additional time", over the once each prints.
            "Activations" => {
                p.take("ValidSA");
                if p.take("MinLimit").as_deref() != Some("2") {
                    return None;
                }
                let valid = p.take("ValidCard")?;
                (self.filter_expr(&valid)?, "PowerUpOnceMore".to_string())
            }
            "TapPowerValue" => {
                let abilities = p.take("ValidSA")?;
                let saddles = match abilities.split_once(',') {
                    None if abilities == CREWING => false,
                    Some((CREWING, "Activated.Saddle+Mount")) => true,
                    _ => return None,
                };
                let value = p.take("Value")?;
                let (toughness, plus) = match value.as_str() {
                    "Toughness" => (true, 0),
                    number => (false, number.parse::<i16>().ok()?),
                };
                let valid = p.take("ValidCard")?;
                (
                    self.filter_expr(&valid)?,
                    format!(
                        "CrewsWith {{ saddles: {saddles}, toughness: {toughness}, plus: {plus} }}"
                    ),
                )
            }
            "NumLoyaltyAct" => {
                if p.take("Twice").as_deref() != Some("True") {
                    return None;
                }
                let valid = p.take("ValidCard")?;
                (self.filter_expr(&valid)?, "LoyaltyTwice".to_string())
            }
            "CantBeCopied" => {
                if p.take("ValidCard").as_deref() != Some("Card.Self") {
                    return None;
                }
                ("Filter::This".to_string(), "CantBeCopied".to_string())
            }
            "CantPlayLand" => {
                let who = players_named(p.take("Player").as_deref().unwrap_or("Player"))?;
                let valid = p.take("ValidCard");
                let cards = self.cards_in(valid.as_deref(), p.take("Origin").as_deref())?;
                (
                    "Filter::Any".to_string(),
                    format!("CantPlayLands {{ who: {who}, cards: &{cards} }}"),
                )
            }
            "CantBeActivated" => {
                let who = players_named(p.take("Activator").as_deref().unwrap_or("Player"))?;
                let which = activations_named(p.take("ValidSA").as_deref())?;
                let valid = p.take("ValidCard");
                let sources = self.cards_in(valid.as_deref(), p.take("AffectedZone").as_deref())?;
                (
                    "Filter::Any".to_string(),
                    format!("CantActivate {{ who: {who}, sources: &{sources}, which: {which} }}"),
                )
            }
            // Said of its controller's equip abilities, whoever's Equipment.
            "CastWithFlash" => {
                p.take("ValidSA");
                if p.take("Caster").as_deref() != Some("You") {
                    return None;
                }
                ("Filter::Any".to_string(), "EquipsAsAnInstant".to_string())
            }
            "ActivateAbilityAsIfHaste" => {
                let valid = p.take("ValidCard")?;
                // The zone is the static's own: a permanent's abilities.
                let valid = valid.replace("+inZoneBattlefield", "");
                (
                    self.filter_expr(&valid)?,
                    "ActivatesAsThoughWithHaste".to_string(),
                )
            }
            _ => return None,
        })
    }

    /// "You may pay {0} rather than pay the equip cost of the first equip
    /// ability you activate each turn": a battlefield `Mode$ AlternativeCost`
    /// about the activated abilities of one keyword.
    pub(super) fn lane_activation_instead(&mut self, p: &Params) -> LaneRead<()> {
        let kind = match p.peek("ValidSA") {
            Some("Activated.Equip") => "Equip",
            Some("Activated.Crew+Vehicle") => "Crew",
            Some("Activated.Cycling") => "Cycling",
            Some("Activated.PowerUp") => "PowerUp",
            _ => return LaneRead::NotMine,
        };
        LaneRead::Mine(self.read_activation_instead(kind, p.clone()))
    }

    fn read_activation_instead(&mut self, kind: &str, mut p: Params) -> Option<()> {
        let refusal = format!("an `AlternativeCost` of the keyword {kind}");
        p.take("ValidSA");
        if p.take("ValidPlayer").as_deref() != Some("You") {
            return self.deny(refusal);
        }
        let filter = match p.take("ValidCard").as_deref() {
            None => "Filter::Any",
            Some("Card.Self") => "Filter::This",
            Some(_) => return self.deny(refusal),
        };
        let Some(raw) = p.take("Cost") else {
            return self.deny(refusal);
        };
        // A cycled card is discarded whatever else is paid: the script spells
        // that out and says beside it that the price is {0}.
        let cycling = kind == "Cycling";
        if cycling != (raw == "Discard<1/CARDNAME>")
            || !matches!(p.take("CostDesc").as_deref(), None | Some("0"))
        {
            return self.deny(refusal);
        }
        let cost = self.parse_activated_cost(&raw, cycling.then_some("Hand"))?;
        let first = p
            .peek("CheckSVar")
            .and_then(|name| self.svars.get(name))
            .is_some_and(|count| {
                count.trim() == format!("Count$ThisTurnActivated_Activated.{kind}+YouCtrl")
            })
            && matches!(p.peek("SVarCompare"), Some("LT1" | "EQ0"));
        if first {
            p.take("CheckSVar");
            p.take("SVarCompare");
        }
        let zone = self.take_static_effect_zone(&mut p, "AlternativeCost")?;
        let condition = self.static_conditions(&mut p, &refusal)?;
        if !p.exhausted() {
            return self.deny(refusal);
        }
        self.body.abilities.push(Self::format_static_expr(
            filter,
            &format!(
                "Modifier::Rule(StaticRule::AlternativeActivationCost {{ \
                 kind: ActivatedAbilityKind::{kind}, cost: &{cost}, first_each_turn: {first} }})"
            ),
            zone,
            &condition,
        ));
        Some(())
    }

    /// The objects `valid` names in the zone a script says beside it, as the
    /// filter of a rule: `Filter::Any` where it names neither.
    fn cards_in(&mut self, valid: Option<&str>, zone: Option<&str>) -> Option<String> {
        let place = match zone {
            None => None,
            Some("Battlefield") => Some("Filter::InZone(ZoneRef::Battlefield)"),
            Some("Hand") => Some("Filter::InZone(ZoneRef::Hand)"),
            Some("Graveyard") => Some("Filter::InZone(ZoneRef::Graveyard)"),
            Some(_) => return None,
        };
        let named = match valid {
            None | Some("Card" | "Land") => None,
            Some(valid) => Some(self.filter_expr_in_zone(valid, zone != Some("Battlefield"))?),
        };
        let expr = match (named, place) {
            (None, None) => "Filter::Any".to_string(),
            (Some(named), None) => named,
            (None, Some(place)) => place.to_string(),
            (Some(named), Some(place)) => format!("Filter::And(&[{place}, {named}])"),
        };
        Some(self.body.filter_static("RULE", &expr))
    }

    /// "Can't attack, block, or crew Vehicles, and its activated abilities
    /// can't be activated unless they're mana abilities": several bans in one
    /// sentence, one of which the older reader of it does not know.
    pub(super) fn lane_joined_bans(&mut self, mode: &str, p: &Params) -> LaneRead<()> {
        let mine = matches!(
            mode,
            "CantAttack,CantBlock,CantCrew" | "CantAttack,CantBlock,CantCrew,CantBeActivated"
        ) || mode == "CantAttack,CantBlock,CantBeActivated"
            && p.peek("ValidSA") == Some("Activated.hasTapCost");
        if !mine {
            return LaneRead::NotMine;
        }
        LaneRead::Mine(self.read_joined_bans(mode, p.clone()))
    }

    fn read_joined_bans(&mut self, mode: &str, mut p: Params) -> Option<()> {
        let refusal = format!("static ability `S: Mode$ {mode}`");
        p.drop_prose();
        let zone = self.take_static_effect_zone(&mut p, mode)?;
        if !matches!(
            p.take("AffectedZone").as_deref(),
            None | Some("Battlefield")
        ) {
            return self.deny(refusal);
        }
        let Some(valid) = p.take("ValidCard") else {
            return self.deny(refusal);
        };
        let filter = self.filter_expr(&valid)?;
        let mut modifiers = vec![
            "Modifier::AddKeyword(KeywordSet::CANT_ATTACK.union(KeywordSet::CANT_BLOCK))"
                .to_string(),
        ];
        if mode.contains("CantCrew") {
            modifiers.push("Modifier::Rule(StaticRule::CantCrew)".to_string());
        }
        if mode.contains("CantBeActivated") {
            modifiers.push(match p.take("ValidSA").as_deref() {
                None | Some("Activated") => "Modifier::CantActivate".to_string(),
                Some("Activated.!ManaAbility") => "Modifier::CantActivateNonMana".to_string(),
                Some("Activated.hasTapCost") => {
                    let sources = self.body.filter_static("RULE", &filter);
                    format!(
                        "Modifier::Rule(StaticRule::CantActivate {{ who: PlayerRel::EachPlayer, \
                         sources: &{sources}, which: Activations::WithTapSymbol }})"
                    )
                }
                Some(_) => return self.deny(refusal),
            });
        }
        let condition = self.static_conditions(&mut p, &refusal)?;
        if !p.exhausted() {
            return self.deny(refusal);
        }
        for modifier in modifiers {
            let filter = if modifier.contains("StaticRule::CantActivate {") {
                "Filter::Any"
            } else {
                filter.as_str()
            };
            self.body.abilities.push(Self::format_static_expr(
                filter, &modifier, zone, &condition,
            ));
        }
        Some(())
    }

    fn rule_with_filter(&mut self, rule: &str, valid: &str) -> Option<String> {
        let expr = self.filter_expr(valid)?;
        let name = self.body.filter_static("RULE", &expr);
        Some(format!("{rule}(&{name})"))
    }

    /// `K:Escalate:2` (CR 702.120a): the modes read afterwards carry the cost.
    /// Only mana, which is what a set of modes can be priced in.
    pub(super) fn lane_escalate(&mut self, cost: &str) -> Option<()> {
        let Some(mana) = super::printed_mana(cost) else {
            return self.deny(format!("escalate at `{cost}`"));
        };
        self.lane_escalate = Some(mana);
        self.body.notes.push("escalate".to_string());
        Some(())
    }

    /// Writes escalate's cost into each of `modes`.
    pub(super) fn lane_escalate_modes(
        &mut self,
        modes: &mut [String],
        several: bool,
    ) -> Option<()> {
        let Some(mana) = self.lane_escalate.take() else {
            return Some(());
        };
        if !several || modes.iter().any(|m| m.contains("additional_cost")) {
            return self.deny("escalate on a spell of one mode or with priced modes".to_string());
        }
        for mode in modes {
            let Some(open) = mode.strip_suffix(')') else {
                return self.deny("escalate on an unread mode".to_string());
            };
            *mode = format!("{open}, additional_cost = Some(mana!(\"{mana}\")), escalate = true)");
        }
        Some(())
    }

    /// Puts what an ascending spell does first in front of its other
    /// instructions (CR 702.131a). Also says no to an escalate cost no list of
    /// modes took.
    pub(super) fn lane_ascend_first(&mut self) -> Option<()> {
        const OPEN: &str = "spell!(&[";
        if self.lane_escalate.is_some() {
            return self.deny("escalate on a spell without modes".to_string());
        }
        if !std::mem::take(&mut self.lane_ascend) {
            return Some(());
        }
        let mut spells =
            self.body.abilities.iter_mut().filter(|ability| {
                ability.contains("spell!(") || ability.contains("AbilityDef::Modal")
            });
        let (Some(only), None) = (spells.next(), spells.next()) else {
            return self.deny("`Ascend` on a spell with more than one text".to_string());
        };
        match only
            .strip_prefix(OPEN)
            .filter(|rest| !rest.starts_with(']'))
        {
            Some(rest) => {
                *only = format!("{OPEN}Effect::Ascend, {rest}");
                Some(())
            }
            None => self.deny("`Ascend` on a spell without a list of effects".to_string()),
        }
    }

    /// Puts paradigm behind the other instructions of its spell: the ability for
    /// the rest of the game, then the exile (CR 702.192a).
    pub(super) fn lane_paradigm_last(&mut self) -> Option<()> {
        if !std::mem::take(&mut self.lane_paradigm) {
            return Some(());
        }
        let longer = match self.body.abilities.as_slice() {
            [only] => super::keywords::append_effect_to_spell_macro(
                only,
                "Effect::Paradigm, Effect::ExileSource",
            ),
            _ => None,
        };
        let Some(longer) = longer else {
            return self.deny("`Paradigm` on a spell with more than one text".to_string());
        };
        self.body.abilities[0] = longer;
        self.body.notes.push("paradigm".to_string());
        Some(())
    }

    /// "Each land card in your hand has cycling {R}", "each Sliver card in each
    /// player's hand has slivercycling {3}" (CR 702.29a): the ability the keyword
    /// is, granted where it works.
    pub(super) fn lane_granted_cycling(&mut self, mode: &str, p: &Params) -> LaneRead<()> {
        if mode != "Continuous"
            || p.peek("AffectedZone") != Some("Hand")
            || !p.peek("AddKeyword").is_some_and(|word| {
                word.starts_with("Cycling:") || word.starts_with("TypeCycling:")
            })
        {
            return LaneRead::NotMine;
        }
        LaneRead::Mine(self.read_granted_cycling(p.clone()))
    }

    fn read_granted_cycling(&mut self, mut p: Params) -> Option<()> {
        p.drop_prose();
        p.take("AffectedZone");
        if !matches!(p.take("EffectZone").as_deref(), None | Some("Battlefield")) {
            return self.deny("cycling granted from another zone".to_string());
        }
        let (Some(affected), Some(word)) = (p.take("Affected"), p.take("AddKeyword")) else {
            return self.deny("cycling granted to nothing".to_string());
        };
        if !p.exhausted() {
            return self.deny(format!("a grant of `{word}` with more to it"));
        }
        let Some(filter) = self.filter_expr_in_zone(&affected, true) else {
            return self.deny(format!("a grant of `{word}` to `{affected}`"));
        };
        match word.split_once(':') {
            Some(("Cycling", rest)) => self.cycling(rest)?,
            Some((_, rest)) => self.typecycling(rest)?,
            None => return None,
        }
        // The keyword's own ability, as the card would print it, not on this
        // card but on those in the hand.
        let ability = self.body.abilities.pop()?;
        let name = self.body.ability_static("GRANTED_ACTIVATED_", &ability);
        self.body.abilities.push(Self::static_expr(
            &filter,
            &format!("Modifier::GrantActivatedDefinition(&{name})"),
        ));
        Some(())
    }

    /// `S:Mode$ ManaConvert` that names what the mana is spent on: "to cast
    /// planeswalker spells", "to activate this creature's abilities"
    /// (`Modifier::SpendManaOn`, CR 609.4b).
    pub(super) fn mana_convert_on(
        &mut self,
        player: Option<&str>,
        card: Option<String>,
        sa: Option<&str>,
        conversion: &str,
        cond: &str,
    ) -> Option<()> {
        const WHY: &str = "static ability `S: Mode$ ManaConvert`";
        let (Some("You"), Some(card), Some(sa)) = (player, card, sa) else {
            return self.deny(WHY.to_string());
        };
        let mut spells = false;
        let mut abilities = false;
        for word in sa.split(',') {
            match word.trim() {
                "Spell" => spells = true,
                "Activated" => abilities = true,
                _ => return self.deny(WHY.to_string()),
            }
        }
        let (from, any_type) = match conversion.split_once("->") {
            Some(("AnyType", "AnyColor")) => ("None".to_string(), false),
            Some(("AnyType", "AnyType")) => ("None".to_string(), true),
            Some((color, "AnyColor")) => match super::protection52::mana_color_const(color) {
                Some(color) => (format!("Some({color})"), false),
                None => return self.deny(WHY.to_string()),
            },
            _ => return self.deny(WHY.to_string()),
        };
        // The payment asks for the caster and the permanent's controller, and
        // a card about to be cast is controlled by nobody yet (CR 109.4).
        let named = card.trim().replace("+YouCtrl", "").replace(".YouCtrl", "");
        let named = named.replace(".+", ".");
        let filter = if named == "Card.Self" {
            "Filter::This".to_string()
        } else {
            self.filter_expr(&named)?
        };
        self.push_static_with_cond(
            "Filter::Any",
            &format!(
                "Modifier::SpendManaOn {{ filter: &{filter}, spells: {spells}, \
                 abilities: {abilities}, from: {from}, any_type: {any_type} }}"
            ),
            cond,
        );
        Some(())
    }
}
