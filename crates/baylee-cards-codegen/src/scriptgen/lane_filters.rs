//! The lane "filters": wordings of filters, amounts and player rules the
//! card language gained together with this file. A function answers `None`
//! for a wording that is not its own, so the reader that called it goes on.

use super::{CardScript, Params, Tx};

impl Tx<'_> {
    /// One atom of a valid-string no older reader has a filter for.
    pub(super) fn lane_filters_atom(&self, atom: &str) -> Option<String> {
        let (negated, name) = atom
            .strip_prefix('!')
            .or_else(|| atom.strip_prefix("non"))
            .map_or((false, atom), |rest| (true, rest));
        let (filter, negated) = match name {
            "IsGoaded" | "goaded" => ("Filter::Goaded", negated),
            "IsRenowned" | "renowned" => ("Filter::Renowned", negated),
            "suspended" => ("Filter::Suspended", negated),
            "Transformed" => ("Filter::Transformed", negated),
            "cmcEven" => ("Filter::ManaValueParity { odd: false }", negated),
            "cmcOdd" => ("Filter::ManaValueParity { odd: true }", negated),
            "Teamwork" => ("Filter::CastUsingTeamwork", negated),
            "attackingAlone" => ("Filter::AttackingAlone", negated),
            "dealtCombatDamagetoAny" => ("Filter::HasDealtCombatDamage", negated),
            _ => {
                if let Some(color) = name.strip_prefix("ManaCostPartial") {
                    let color = color_of(color)?;
                    return (!negated).then(|| format!("Filter::ColorInManaCost({color})"));
                }
                if let Some(attached) = name.strip_prefix("AttachedByValid ") {
                    // One card type or subtype: more would leave open which
                    // of the two permanents a `+` speaks of.
                    if negated || !attached.chars().all(char::is_alphabetic) {
                        return None;
                    }
                    let attached = self.filter_expr(attached)?;
                    return Some(format!("Filter::HasAttached(&{attached})"));
                }
                // "A creature is worthy if it's a legendary non-Villain
                // that's red and/or white."
                if atom == "Worthy" {
                    return self.filter_expr(
                        "Card.Legendary+nonVillain+Red,Card.Legendary+nonVillain+White",
                    );
                }
                return None;
            }
        };
        Some(if negated {
            format!("Filter::Not(&{filter})")
        } else {
            filter.to_string()
        })
    }

    /// An amount no older reader has words for.
    pub(super) fn lane_filters_amount(&mut self, def: &str) -> Option<String> {
        let def = def.trim();
        if def == "Count$YourSpeed" {
            return Some("Amount::YourSpeed".to_string());
        }
        if def == "Count$YourExtraTurns" {
            return Some("Amount::ExtraTurnsBegun".to_string());
        }
        if !self.in_delayed {
            match (self.trigger_mode.as_deref(), def) {
                (Some("CounterAddedOnce"), "TriggerCount$Amount") => {
                    return Some("Amount::EventAmount".to_string());
                }
                (Some("SpellCast" | "ChangesZone"), "TriggeredCard$CardNumColors") => {
                    return Some("Amount::EventColors".to_string());
                }
                (Some("SpellCast"), _) => {
                    if let Some(color) = def.strip_prefix("TriggeredCard$ChromaSource.") {
                        let color = color_of(color)?;
                        return Some(format!("Amount::EventManaSymbols({color})"));
                    }
                }
                _ => {}
            }
        }
        let (valid, kind) = subtypes_among(def.strip_prefix("Count$Valid ")?)?;
        let expr = self.filter_expr(valid)?;
        let name = self.body.filter_static("COUNT", &expr);
        Some(subtype_count(kind, &name))
    }

    /// "Whenever you play a card" speaks of cards, and a copy that is cast is
    /// none (CR 109.1): the scripts write the same words as for "whenever you
    /// cast a spell", so the printed text tells the two apart.
    pub(super) fn lane_filters_played_card(&self, valid: String) -> String {
        if valid == "Card" && self.oracle.to_ascii_lowercase().contains("you play a card") {
            return "Card.nonToken".to_string();
        }
        valid
    }

    /// "Whenever this creature attacks while you control another creature with
    /// a Communicator attached to it": a state the attack is asked in, and not
    /// an "if" that is asked again on resolution (CR 603.4), so it belongs to
    /// the event.
    pub(super) fn lane_filters_attacks_while(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<String> {
        let attached = p
            .peek("IsPresent")?
            .strip_prefix("Card.")?
            .strip_suffix("+AttachedTo Creature.Other+YouCtrl")?
            .to_string();
        if valid != "Card.Self" || p.has("PresentCompare") || p.has("PresentZone") {
            return None;
        }
        let other = self.filter_expr(&format!("Creature.Other+AttachedByValid {attached}"))?;
        p.take("IsPresent");
        let other = self.body.filter_static("CHECK", &other);
        let filter = self.body.filter_static(
            "TRIGGER",
            &format!("Filter::And(&[Filter::This, Filter::ControllerControls(&{other})])"),
        );
        Some(format!("Trigger::Attacks(&{filter})"))
    }

    /// "Each opponent loses life equal to the life that player lost this turn.
    /// You gain life equal to the life lost this way": the script goes from
    /// player to player. Written as one loss, with every amount counted before
    /// anybody's life changes, and one gain of what was lost in all.
    pub(super) fn lane_filters_each_loses_and_you_gain(
        &mut self,
        p: &Params,
    ) -> Option<Vec<String>> {
        let step = |tx: &Self, name: &str, wanted: &str| {
            let (api, mut p) = Params::parse(tx.svars.get(name)?)?;
            p.drop_prose();
            (api == wanted).then_some(p)
        };
        let mut p = p.clone();
        p.drop_prose();
        let who = match p.take("RepeatPlayers")?.as_str() {
            "Player" => "PlayerRel::EachPlayer",
            "Opponent" | "Player.Opponent" => "PlayerRel::EachOpponent",
            _ => return None,
        };
        let mut loses = step(self, &p.take("RepeatSubAbility")?, "LoseLife")?;
        let mut gains = step(self, &loses.take("SubAbility")?, "GainLife")?;
        let own = p.exhausted()
            && loses.take("Defined").as_deref() == Some("Remembered")
            && gains.take("Defined").as_deref() == Some("You")
            && gains.take("LifeAmount").as_deref() == Some("AFLifeLost")
            && gains.exhausted()
            && self.svars.get("AFLifeLost").map(|s| s.trim()) == Some("Number$0");
        let lost = loses.take("LifeAmount")?;
        if !own || !loses.exhausted() {
            return None;
        }
        let amount = match lost.parse::<u32>() {
            Ok(n) => format!("Amount::Fixed({n})"),
            Err(_) => self.scoped_player_amount(&lost, "PlayerRel::Recipient")?,
        };
        Some(vec![
            format!("Effect::LoseLife {{ amount: {amount}, target: {who} }}"),
            "Effect::GainLife { amount: Amount::ThisWay(ThisWay::LifeLost) }".to_string(),
        ])
    }

    /// "If this card is suspended" (CR 702.62b), asked of a card in exile.
    #[allow(clippy::option_option)]
    pub(super) fn lane_filters_present(
        &mut self,
        p: &mut Params,
        valid: &str,
    ) -> Option<Option<String>> {
        if let Some(others) = valid.strip_suffix(BUT_THE_ONE_THAT_ENTERED) {
            return self.lane_filters_others_present(p, others);
        }
        if p.has("PresentPlayer")
            || p.has("PresentDefined")
            || p.peek("PresentZone") != Some("Exile")
            || !matches!(p.peek("PresentCompare"), None | Some("GE1" | "EQ1"))
            || !matches!(valid.trim(), "Card.Self+suspended" | "Card.suspended+Self")
        {
            return None;
        }
        p.take("PresentZone");
        p.take("PresentCompare");
        let name = self.body.filter_static("CHECK", "Filter::Suspended");
        Some(Some(format!("Condition::SourceMatches(&{name})")))
    }

    /// "If you control at least five other Forests" on "whenever a Forest you
    /// control enters": every one but the one the event is about, when it
    /// triggers and again when it resolves (CR 603.4).
    #[allow(clippy::option_option)] // refused, not this one, or a condition
    fn lane_filters_others_present(
        &mut self,
        p: &mut Params,
        others: &str,
    ) -> Option<Option<String>> {
        let least = p
            .peek("PresentCompare")
            .and_then(|compare| compare.strip_prefix("GE"))
            .and_then(|least| least.parse::<u8>().ok())
            .filter(|&least| least > 0)?;
        let yours = !others.contains(',')
            && others
                .split(['.', '+'])
                .skip(1)
                .any(|atom| atom == "YouCtrl");
        if !yours
            || self.trigger_mode.as_deref() != Some("ChangesZone")
            || p.has("PresentPlayer")
            || p.has("PresentDefined")
            || p.has("PresentZone")
        {
            return None;
        }
        let others = self.filter_expr(others)?;
        p.take("PresentCompare");
        let others = self.body.filter_static("CHECK", &others);
        Some(Some(format!(
            "Condition::ControlCountExceptEvent(&{others}, {least})"
        )))
    }

    /// A power, toughness or hand size counted by a number an effect counts
    /// too, or by two counts together. Only numbers that ask for no power, no
    /// toughness and nothing a resolution alone knows: the count is made
    /// while powers are being worked out (CR 613.4a), and in every zone
    /// (CR 604.3).
    pub(super) fn lane_filters_pt_count(&mut self, count: &str) -> Option<String> {
        if let Some(total) = self.counter_total_pt(count) {
            return Some(total);
        }
        if let Some(valid) = count.strip_prefix("Count$ValidBattlefield,Graveyard ") {
            // A card in a graveyard has an owner and no controller
            // (CR 109.4).
            let there = self.pt_count_for_svar(&format!("Count$Valid {valid}"))?;
            let gone = valid.replace("YouCtrl", "YouOwn");
            let gone = self.pt_count_for_svar(&format!("Count$ValidGraveyard {gone}"))?;
            return Some(format!("PtCount::Sum(&{there}, &{gone})"));
        }
        let asked = count.to_ascii_lowercase();
        if asked.contains("power") || asked.contains("toughness") {
            return None;
        }
        if count.starts_with("Count$Valid ") && !count.ends_with("$CardManaCost") {
            // The older reader counts these itself.
            return None;
        }
        let of_exile = count.starts_with("Count$ValidExile ");
        let unclaimed = self.unclaimed.borrow().clone();
        let statics = self.body.statics.len();
        let amount = self.amount_or_count_ext(count).unwrap_or_default();
        let whole = [
            "Amount::Devotion {",
            "Amount::HighestOpponentHandSize",
            "Amount::CardsDrawnThisTurn(",
            "Amount::TotalManaValueInZone {",
            "Amount::DistinctCardTypesInZone {",
            "Amount::YourSpeed",
        ]
        .iter()
        .any(|known| amount.starts_with(known))
            || (of_exile && amount.starts_with("Amount::CountOf {"));
        if !whole {
            *self.unclaimed.borrow_mut() = unclaimed;
            self.body.statics.truncate(statics);
            return None;
        }
        Some(format!("PtCount::Of(&{amount})"))
    }

    /// The change a hand size line makes, for `Modifier::MaxHandSize`:
    /// `SetMaxHandSize$` with a number, `Unlimited` or a count, and
    /// `RaiseMaxHandSize$` with a signed number.
    pub(super) fn lane_filters_hand_size(
        &mut self,
        set: Option<&str>,
        raise: Option<&str>,
    ) -> Option<String> {
        match (set.map(str::trim), raise.map(str::trim)) {
            (Some("Unlimited"), None) => Some("HandSizeChange::Unlimited".to_string()),
            (Some(n), None) => {
                let count = self.pt_count_or_fixed(n)?;
                Some(format!("HandSizeChange::Set({count})"))
            }
            (None, Some(n)) => {
                let n: i16 = n.parse().ok().filter(|n| *n != 0)?;
                let by = u8::try_from(n.unsigned_abs()).ok()?;
                let way = if n > 0 { "Plus" } else { "Minus" };
                Some(format!("HandSizeChange::{way}({by})"))
            }
            _ => None,
        }
    }
}

/// "Other than the one that entered", in the clause of a trigger.
const BUT_THE_ONE_THAT_ENTERED: &str = "+!TheOneThatEntered";

/// "Whenever a Forest you control enters, if you control at least five other
/// Forests": the script counts six when it triggers and asks for five others
/// on resolution. That is one intervening "if" (CR 603.4) and is written as
/// one, with a word of its own ([`BUT_THE_ONE_THAT_ENTERED`]): the script's
/// `!TriggeredCard` beside an effect is asked on resolution alone. Only where
/// both lines are about the same cards and the numbers differ by the one that
/// entered.
pub(super) fn others_in_known_words(script: &mut CardScript) {
    if !script
        .rules
        .iter()
        .any(|(_, spec)| spec.contains("NoResolvingCheck$ True"))
    {
        return;
    }
    let running: Vec<String> = script
        .rules
        .iter()
        .map(|(_, spec)| spec)
        .chain(script.svars.values())
        .flat_map(|line| line.split(" | "))
        .filter_map(|part| {
            part.strip_prefix("Execute$ ")
                .or_else(|| part.strip_prefix("SubAbility$ "))
        })
        .map(str::to_string)
        .collect();
    for (kind, spec) in &mut script.rules {
        if *kind != 'T' || !spec.contains("NoResolvingCheck$ True") {
            continue;
        }
        let mut parts: Vec<String> = spec.split(" | ").map(str::to_string).collect();
        let value = |key: &str| {
            let (_, value) = parts
                .iter()
                .filter_map(|part| part.split_once("$ "))
                .find(|(name, _)| *name == key)?;
            Some(value.to_string())
        };
        let (Some(what), Some(entered), Some(count), Some(run)) = (
            value("IsPresent"),
            value("ValidCard"),
            value("PresentCompare"),
            value("Execute"),
        ) else {
            continue;
        };
        let Some(others) = count
            .strip_prefix("GE")
            .and_then(|count| count.parse::<u8>().ok())
            .and_then(|count| count.checked_sub(1))
        else {
            continue;
        };
        if what != entered || value("Mode").as_deref() != Some("ChangesZone") {
            continue;
        }
        let asked = [
            format!("ConditionPresent$ {what}+!TriggeredCard"),
            format!("ConditionCompare$ GE{others}"),
        ];
        let Some(body) = script.svars.get_mut(&run) else {
            continue;
        };
        let kept: Vec<&str> = body
            .split(" | ")
            .filter(|part| !asked.iter().any(|asked| asked == part))
            .collect();
        if running.iter().filter(|name| **name == run).count() != 1
            || body.split(" | ").count() != kept.len() + asked.len()
        {
            continue;
        }
        *body = kept.join(" | ");
        parts.retain(|part| part != "NoResolvingCheck$ True");
        for part in &mut parts {
            if part.starts_with("IsPresent$ ") {
                *part = format!("IsPresent$ {what}{BUT_THE_ONE_THAT_ENTERED}");
            } else if part.starts_with("PresentCompare$ ") {
                *part = format!("PresentCompare$ GE{others}");
            }
        }
        *spec = parts.join(" | ");
    }
}

/// The parameters of a script line, which stand apart by ` | `. A few lines
/// lost one of the two spaces: the bar still ends a parameter where another
/// one's name and `$` follow it.
pub(super) fn parameters(spec: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (at, _) in spec.match_indices('|') {
        let (before, after) = (&spec[start..at], &spec[at + 1..]);
        let name = after.trim_start();
        let key = name
            .split_once('$')
            .is_some_and(|(key, _)| !key.is_empty() && key.chars().all(char::is_alphanumeric));
        let spaces = (before.ends_with(' '), after.starts_with(' '));
        if spaces == (true, true) || (key && !before.is_empty() && spaces != (false, false)) {
            parts.push(before.strip_suffix(' ').unwrap_or(before));
            start = at + 1 + usize::from(spaces.1);
        }
    }
    parts.push(&spec[start..]);
    parts
}

/// A color by the script's word for it.
fn color_of(name: &str) -> Option<&'static str> {
    Some(match name {
        "White" => "Color::White",
        "Blue" => "Color::Blue",
        "Black" => "Color::Black",
        "Red" => "Color::Red",
        "Green" => "Color::Green",
        _ => return None,
    })
}

/// "Creature types among creatures you control": the creatures, and the kind
/// of subtype that is counted.
pub(super) fn subtypes_among(valid: &str) -> Option<(&str, &'static str)> {
    let (valid, kind) = valid.split_once('$')?;
    let kind = match kind {
        "CreatureType" => "SubtypeKind::Creature",
        "PlaneswalkerType" => "SubtypeKind::Planeswalker",
        _ => return None,
    };
    (!valid.contains('/')).then_some((valid.trim(), kind))
}

/// The amount [`subtypes_among`] reads, over the filter `filter` names.
pub(super) fn subtype_count(kind: &str, filter: &str) -> String {
    format!("Amount::SubtypesAmong {{ kind: {kind}, filter: &{filter} }}")
}

/// Whose hand size or shroud a line about players is about.
pub(super) fn line_players(affected: &str) -> Option<&'static str> {
    Some(match affected.trim() {
        "You" => "PlayerRel::You",
        "Player" => "PlayerRel::EachPlayer",
        "Opponent" | "Player.Opponent" => "PlayerRel::EachOpponent",
        "EnchantedPlayer" | "Player.EnchantedBy" | "Player.EnchantedPlayer" => {
            "PlayerRel::EnchantedPlayer"
        }
        _ => return None,
    })
}

/// Whether a static line forbids casting spells by the parity of their mana
/// value. A spell with {X} in its cost may be begun if some X makes it legal
/// and is asked again once X is chosen (CR 601.3a); the engine asks only
/// before, so such a ban would stop too much or too little.
pub(super) fn bans_casting_by_parity(line: &str) -> bool {
    line.contains("Mode$ CantBeCast") && (line.contains("cmcEven") || line.contains("cmcOdd"))
}

/// "Each opponent sacrifices … Each opponent who can't discards a card": the
/// opponents choose in turn order and sacrifice together, and those who
/// sacrificed nothing then discard together (CR 101.4).
pub(super) fn each_opponent_who_cannot_discards(
    domain: &str,
    filter: &str,
    fallback: &str,
) -> Option<Vec<String>> {
    (domain == "RepeatDomain::EachOpponent"
        && fallback
            == "Effect::DiscardAmountForPlayers { who: PlayerRel::EventPlayer, \
                amount: Amount::Fixed(1) }")
        .then(|| {
            vec![
                format!(
                    "Effect::SacrificeFilter {{ who: PlayerRel::EachOpponent, filter: &{filter} }}"
                ),
                "Effect::DiscardAmountForPlayers { who: PlayerRel::EachOpponent, \
                 amount: Amount::ConstantMinus { constant: 1, \
                 subtract: &Amount::ThisWayBy { what: ThisWay::SacrificedCount, \
                 who: PlayerRel::Recipient } } }"
                    .to_string(),
            ]
        })
}
