//! Wordings of the lane "mixed2": filters, targets and conditions the card
//! language learnt for the newest sets. Each function answers `None` for a
//! wording that is not its own, so the reader that called it goes on.

use super::{Chain, Params, Tx};

/// The atoms of one alternative of a valid-string.
fn atoms(alternative: &str) -> Vec<&str> {
    alternative
        .split(['.', '+'])
        .map(str::trim)
        .filter(|atom| !atom.is_empty())
        .collect()
}

impl Tx<'_> {
    /// One atom of a valid-string no older reader has a filter for.
    pub(super) fn lane_mixed2_atom(&self, atom: &str) -> Option<String> {
        self.lane_mixed2_toughness_atom(atom)
            .or_else(|| Self::lane_mixed2_counter_history_atom(atom))
            .or_else(|| Self::lane_mixed2_base_pt_atom(atom))
    }

    /// "With toughness less than or equal to the number of Islands you
    /// control", "with toughness less than this creature's toughness".
    fn lane_mixed2_toughness_atom(&self, atom: &str) -> Option<String> {
        let (cmp, var) = atom.strip_prefix("toughness")?.split_at_checked(2)?;
        if var.is_empty() || !var.chars().all(|c| c.is_ascii_alphabetic()) || var == "Chosen" {
            return None;
        }
        let amount = if self.svars.get(var).map(|def| def.trim()) == Some("Count$CardToughness") {
            // A spell's own toughness is nothing a sweep can be measured by.
            if self.on_a_spell {
                return None;
            }
            "Amount::SourceToughness".to_string()
        } else {
            self.dynamic_filter_amount(var, 0)?
        };
        match cmp {
            "LE" => Some(format!("Filter::ToughnessAtMostAmount(&{amount})")),
            "LT" => Some(format!(
                "Filter::Not(&Filter::ToughnessAtLeastAmount(&{amount}))"
            )),
            "GE" => Some(format!("Filter::ToughnessAtLeastAmount(&{amount})")),
            "GT" => Some(format!(
                "Filter::Not(&Filter::ToughnessAtMostAmount(&{amount}))"
            )),
            _ => None,
        }
    }

    /// "Target triggered ability you control", "target activated or triggered
    /// ability you control from a creature source": the kinds of ability, whose
    /// they are (`ctrl`, a filter reference) and what their source is.
    pub(super) fn lane_mixed2_ability_target(
        &mut self,
        valid: &str,
        ctrl: Option<String>,
        activated: bool,
        triggered: bool,
    ) -> Option<String> {
        // An emblem is a source without a colour and without a card type, and
        // the script lists it apart; "card" beside it is any source.
        let source = match valid {
            "Card" | "Card,Emblem" | "Emblem,Card" => "Filter::Any".to_string(),
            "Card.Colorless,Emblem" => self.filter_expr("Card.Colorless")?,
            _ if valid.contains("Emblem") => return None,
            _ => self.filter_expr(valid)?,
        };
        let kind = match (activated, triggered) {
            (true, true) => "Filter::AbilityFrom",
            (true, false) => "Filter::ActivatedAbilityFrom",
            (false, true) => "Filter::TriggeredAbilityFrom",
            (false, false) => return None,
        };
        let ability = format!("{kind}(&{source})");
        let expr = match ctrl {
            None => ability,
            Some(ctrl) if ctrl.starts_with("&Filter::") => {
                format!("Filter::And(&[{}, {ability}])", &ctrl[1..])
            }
            Some(_) => return None,
        };
        let name = self.body.filter_static("TARGET", &expr);
        Some(format!("TargetSpec::AbilityOnStack(&{name})"))
    }

    /// "That you've put one or more +1/+1 counters on this turn"
    /// (`countersReceivedThisTurn_GE1_P1P1_You`).
    fn lane_mixed2_counter_history_atom(atom: &str) -> Option<String> {
        let rest = atom.strip_prefix("countersReceivedThisTurn_GE1_")?;
        let kind = match rest.strip_suffix("_You")? {
            "Any" => "None".to_string(),
            code => format!("Some({})", super::constants::counter_kind(code)?),
        };
        Some(format!("Filter::YouPutCounterOnThisTurn({kind})"))
    }

    /// "Creature spells you control and creature cards you own in any zone
    /// other than the battlefield or the stack get +3/+3."
    pub(super) fn lane_mixed2_elsewhere_pt(
        &mut self,
        mut p: Params,
        effect_zone: Option<&str>,
    ) -> Option<()> {
        let deny = |tx: &Self| tx.deny("static ability reaching `AffectedZone$ All`".to_string());
        p.take("AffectedZone");
        p.drop_prose();
        let affected = p.take("Affected").unwrap_or_default();
        let mut wanted = [
            (
                ["YouCtrl", "inZoneStack"].as_slice(),
                "Filter::ControlledByYou, Filter::InZone(ZoneRef::Stack)",
            ),
            (
                ["YouOwn", "!inZoneBattlefield", "!inZoneStack"].as_slice(),
                "Filter::OwnedByYou, Filter::InZone(ZoneRef::NotBattlefield), Filter::Not(&Filter::InZone(ZoneRef::Stack))",
            ),
        ]
        .into_iter();
        let mut either = Vec::new();
        for alternative in affected.split(',') {
            let Some((scope, words)) = wanted.next() else {
                return deny(self);
            };
            let (scoped, about): (Vec<_>, Vec<_>) = atoms(alternative)
                .into_iter()
                .partition(|atom| scope.contains(atom));
            let [base, qualities @ ..] = about.as_slice() else {
                return deny(self);
            };
            if scoped.len() != scope.len() {
                return deny(self);
            }
            let valid = if qualities.is_empty() {
                (*base).to_string()
            } else {
                format!("{base}.{}", qualities.join("+"))
            };
            let filter = self.filter_expr_in_zone(&valid, true)?;
            either.push(format!("Filter::And(&[{filter}, {words}])"));
        }
        let mut bonus = |key| p.take(key).map_or(Some(0), |n| n.parse::<i16>().ok());
        let (Some(power), Some(toughness)) = (bonus("AddPower"), bonus("AddToughness")) else {
            return deny(self);
        };
        if wanted.next().is_some() || effect_zone.is_some() || !p.exhausted() {
            return deny(self);
        }
        self.body.abilities.push(format!(
            "static_ability!(Filter::Or(&[{}]), Modifier::ModifyPT({power}, {toughness}))",
            either.join(", ")
        ));
        Some(())
    }

    /// "Ward—Discard a card or pay {2}": whoever does not do the first is
    /// asked for the second, and the spell is countered if they do neither.
    pub(super) fn lane_mixed2_ward_choice(&mut self, first: &str, second: &str) -> Option<String> {
        const COUNTER: &str = "&Effect::CounterTargetSpellOrAbility";
        let first = self.ward_effect_expr(first, true)?;
        let second = self.ward_effect_expr(second, true)?;
        if first.matches(COUNTER).count() != 1 {
            return self.deny("a ward cost that is a choice".to_string());
        }
        Some(first.replace(COUNTER, &format!("&{second}")))
    }

    /// A step with a second "if" beside its own ("if that creature has haste
    /// and this one doesn't"): both are asked at once, before the step.
    pub(super) fn lane_mixed2_second_condition(
        &mut self,
        spec: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        let unread = ["ConditionDefined2", "ConditionCompare2", "ConditionZone2"];
        if let Some(key) = unread.into_iter().find(|key| p.has(key)) {
            return self.deny(format!("a second condition with `{key}$`"));
        }
        let valid = p.take("ConditionPresent2")?;
        let next = p.take("SubAbility");
        let condition = if let Some(atoms) = valid.trim().strip_prefix("Card.Self+") {
            let filter = self.filter_expr(&format!("Card.{atoms}"))?;
            let filter = self.body.filter_static("COND", &filter);
            format!("Condition::SourceMatches(&{filter})")
        } else {
            let filter = self.filter_expr(valid.trim())?;
            let filter = self.body.filter_static("COND", &filter);
            format!("Condition::BattlefieldCount(&{filter}, 1)")
        };
        self.lane_mixed2_step_if(spec, &["ConditionPresent2"], &condition, next, chain)
    }

    /// "If this spell was cast from your hand", or wasn't, on one step. A
    /// copy was not cast (CR 707.10), so it answers the second.
    pub(super) fn lane_mixed2_cast_from_hand_step(
        &mut self,
        spec: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        const CAST: &str = "Condition::All(&[Condition::SourceWasCastByYou, \
             Condition::SourceMatches(&Filter::CastFromHand)])";
        let condition = match p.peek("ConditionCompare").map(str::trim) {
            None | Some("EQ1" | "GE1") => CAST.to_string(),
            Some("EQ0") => format!("Condition::Not(&{CAST})"),
            Some(other) => {
                return self.deny(format!("a spell cast from your hand counted `{other}`"));
            }
        };
        let next = p.take("SubAbility");
        self.lane_mixed2_step_if(
            spec,
            &["ConditionDefined", "ConditionPresent", "ConditionCompare"],
            &condition,
            next,
            chain,
        )
    }

    /// Whether a step asks where this spell was cast from, for the verbs no
    /// older reader asks it of.
    pub(super) fn lane_mixed2_asks_cast_from_hand(api: &str, p: &Params) -> bool {
        matches!(api, "Draw" | "Mana")
            && p.peek("ConditionDefined") == Some("Self")
            && p.peek("ConditionPresent") == Some("Card.wasCastFromYourHand")
    }

    /// The step `spec` without the parameters in `asked`, under `condition`,
    /// and then the step `next`.
    fn lane_mixed2_step_if(
        &mut self,
        spec: &str,
        asked: &[&str],
        condition: &str,
        next: Option<String>,
        chain: &mut Chain,
    ) -> Option<()> {
        let step = spec
            .split(" | ")
            .filter(|part| {
                part.split_once('$').is_none_or(|(key, _)| {
                    key.trim() != "SubAbility" && !asked.contains(&key.trim())
                })
            })
            .collect::<Vec<_>>()
            .join(" | ");
        let before = chain.effects.len();
        self.chain_inner(&step, chain)?;
        let effects = chain.effects.split_off(before);
        if effects.is_empty() {
            return self.deny("a condition on a step without an effect".to_string());
        }
        chain.effects.push(format!(
            "Effect::IfCondition {{ condition: {condition}, then: &[{}], otherwise: &[] }}",
            effects.join(", ")
        ));
        self.chain_sub_ability(next, chain)
    }

    /// "Artifacts and creatures entering don't cause abilities to trigger".
    pub(super) fn lane_mixed2_silent_entries(&mut self, cause: &str) -> Option<()> {
        let entering = self.filter_expr(cause)?;
        let entering = self.body.filter_static("SILENT_ENTRY", &entering);
        self.body.abilities.push(format!(
            "AbilityDef::Replacement(ReplacementRule::EntryTriggerSuppress(&{entering}))"
        ));
        Some(())
    }

    /// "With base power 1", "with power greater than its base power"
    /// (CR 208.4b).
    fn lane_mixed2_base_pt_atom(atom: &str) -> Option<String> {
        match atom {
            "powerGTbasePower" => {
                return Some("Filter::PowerAgainstBase(AmountCmp::GreaterThan)".to_string());
            }
            "powerNOTbasePower" => {
                return Some("Filter::PowerAgainstBase(AmountCmp::NotEqual)".to_string());
            }
            _ => {}
        }
        let (variant, rest) = match atom.strip_prefix("basePower") {
            Some(rest) => ("BasePower", rest),
            None => ("BaseToughness", atom.strip_prefix("baseToughness")?),
        };
        let (cmp, n) = rest.split_at_checked(2)?;
        let cmp = match cmp {
            "EQ" => "Equal",
            "LE" => "AtMost",
            "GE" => "AtLeast",
            _ => return None,
        };
        let n: i16 = n.parse().ok()?;
        Some(format!("Filter::{variant}(AmountCmp::{cmp}, {n})"))
    }

    /// "Whenever another creature you control enters, if it has greater power
    /// or toughness than this creature": the comparison evolve makes
    /// (CR 702.100c), asked as the ability would trigger and again as it
    /// resolves (CR 603.4), about both creatures as they last were on the
    /// battlefield where one has left.
    ///
    /// The script writes it as two alternatives of the entering creature and
    /// repeats them as a condition of the effect; the trigger keeps what the
    /// alternatives share and the effect loses its condition.
    pub(super) fn lane_mixed2_outgrown_entry(&mut self, p: &mut Params) -> Option<&'static str> {
        if p.peek("Destination") != Some("Battlefield") {
            return None;
        }
        let valid = p.peek("ValidCard")?.to_string();
        let shared = self.lane_mixed2_outgrown(&valid)?;
        if !shared.contains(&"Creature") || !shared.contains(&"Other") {
            return None;
        }
        let line = self.svars.get(p.peek("Execute")?.trim())?;
        let (_, asked) = Params::parse(line)?;
        if asked.has("ConditionSVarCompare") || asked.has("ConditionPresent") {
            return None;
        }
        let check = asked.peek("ConditionCheckSVar")?.to_string();
        let again = self.svars.get(&check)?.trim();
        let again = again.strip_prefix("TriggeredCard$Valid ")?.to_string();
        if self.lane_mixed2_outgrown(&again)? != ["Creature"] {
            return None;
        }
        let shared = shared[0].to_string() + "." + &shared[1..].join("+");
        self.outgrown_check = Some(check);
        for (key, value) in &mut p.entries {
            if key == "ValidCard" {
                value.clone_from(&shared);
            }
        }
        Some("Condition::EvolveFromEvent")
    }

    /// What `<T>+powerGT<Y>,<T>+toughnessGT<Z>` share, where `Y` and `Z` are
    /// the power and the toughness of the card itself.
    fn lane_mixed2_outgrown<'v>(&self, valid: &'v str) -> Option<Vec<&'v str>> {
        let (first, second) = valid.split_once(',')?;
        let without = |alternative: &'v str, stat: &str, own: &str| {
            let (compared, rest): (Vec<_>, Vec<_>) = atoms(alternative)
                .into_iter()
                .partition(|atom| atom.starts_with(stat));
            let [atom] = compared.as_slice() else {
                return None;
            };
            let var = atom.strip_prefix(stat)?;
            (self.svars.get(var).map(|def| def.trim()) == Some(own)).then_some(rest)
        };
        let by_power = without(first, "powerGT", "Count$CardPower")?;
        let by_toughness = without(second, "toughnessGT", "Count$CardToughness")?;
        (by_power == by_toughness).then_some(by_power)
    }
}
