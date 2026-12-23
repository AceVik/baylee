//! Wordings of the lane "mixed2": filters, targets and conditions the card
//! language learnt for the newest sets. Each function answers `None` for a
//! wording that is not its own, so the reader that called it goes on.

use super::effects::EffectSubject;
use super::{Chain, Params, Tx};

/// The atoms of one alternative of a valid-string.
fn atoms(alternative: &str) -> Vec<&str> {
    alternative
        .split(['.', '+'])
        .map(str::trim)
        .filter(|atom| !atom.is_empty())
        .collect()
}

/// "Saddles Mounts and crews Vehicles as though its power were N greater" has a
/// modifier of its own (`Modifier::CrewSaddlePowerBonus`), older than the rule.
pub(super) fn is_crew_and_saddle_bonus(p: &Params) -> bool {
    p.peek("ValidSA").is_some_and(|sa| sa.contains(','))
        && p.peek("Value")
            .is_some_and(|value| value.parse::<i16>().is_ok())
}

/// What the abilities in `raw` tap a creature for.
fn tap_uses(raw: &str) -> Option<String> {
    let uses: Option<Vec<&str>> = raw
        .split(',')
        .map(|ability| {
            Some(match ability.trim() {
                "Activated.Crew+Vehicle" => "TapUse::CrewVehicle",
                "Activated.Saddle+Mount" => "TapUse::SaddleMount",
                "Activated.Station" => "TapUse::Station",
                "Activated.Station+Spacecraft" => "TapUse::StationSpacecraft",
                _ => return None,
            })
        })
        .collect();
    Some(uses?.join(", "))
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

    /// Notes a static ability of the face that reaches creature spells and
    /// creature cards ([`Tx::lane_mixed2_elsewhere_pt`]).
    pub(super) fn lane_mixed2_find_elsewhere(&mut self, rules: &[(char, String)]) {
        self.has_static_elsewhere = rules
            .iter()
            .filter(|(kind, _)| *kind == 'S')
            .filter_map(|(_, spec)| Params::parse(spec))
            .any(|(_, p)| p.peek("AffectedZone") == Some("All") && p.has("AddPower"));
    }

    /// "Creatures you control" are permanents (CR 109.2). The engine asks a
    /// filter that names no zone about every object it projects, which is the
    /// battlefield and the stack, and all zones once one effect of the game
    /// reaches further. Beside such an effect the zone is therefore said.
    pub(super) fn lane_mixed2_on_the_battlefield(&mut self, p: &mut Params) {
        if !self.has_static_elsewhere || p.has("AffectedZone") || p.has("EffectZone") {
            return;
        }
        for (_, affected) in p.entries.iter_mut().filter(|(key, _)| key == "Affected") {
            *affected = affected
                .split(',')
                .map(|one| {
                    let joint = if one.contains('.') { '+' } else { '.' };
                    format!("{one}{joint}inZoneBattlefield")
                })
                .collect::<Vec<_>>()
                .join(",");
        }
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

    /// "If a triggered ability of that creature triggers, that ability triggers
    /// an additional time", said for a while by an effect.
    pub(super) fn lane_mixed2_triggers_again(
        &mut self,
        st: &mut Params,
        subject: EffectSubject,
        duration: &str,
    ) -> Option<Vec<String>> {
        let valid = st.take("ValidCard")?;
        if !st.exhausted() {
            return None;
        }
        let rule = "Modifier::Rule(StaticRule::TriggersAgain)".to_string();
        self.emit_effect_modifiers(subject, &valid, &[rule], duration)
    }

    /// Whom the ability is about and the rule it changes, for the modes of this
    /// lane ([`Tx::lane_rule_static`]).
    pub(super) fn lane_mixed2_rule_and_subject(
        &mut self,
        mode: &str,
        p: &mut Params,
    ) -> Option<(String, String)> {
        let valid = p.take("ValidCard")?;
        let rule = match mode {
            "IgnorePlaneswalkerZeroLoyaltyRule" => "StaysWithoutLoyalty".to_string(),
            // The rule itself asks for a negative power.
            "CombatDamageNegatePower" => {
                let subject = valid.strip_suffix("+powerLT0")?;
                return Some((
                    self.filter_expr(subject)?,
                    "NegativePowerDealsDamage".to_string(),
                ));
            }
            "TapPowerValue" => {
                let uses = tap_uses(&p.take("ValidSA")?)?;
                let mut value = self.tap_power(&p.take("Value")?)?;
                let mut subject = valid;
                if let Some(whose) = subject.strip_prefix("Creature.powerLTtoughness+")
                    && value == "Toughness"
                {
                    subject = format!("Creature.{whose}");
                    value.push_str("IfGreater");
                }
                return Some((
                    self.filter_expr(&subject)?,
                    format!("TapsWithPower {{ uses: &[{uses}], value: TapPower::{value} }}"),
                ));
            }
            _ => return None,
        };
        Some((self.filter_expr(&valid)?, rule))
    }

    /// What a creature counts for when it is tapped for its power: "using its
    /// toughness", "2 greater", "tripled". The reference adds what it names to
    /// the power, so twice the power more is the triple of it.
    fn tap_power(&self, value: &str) -> Option<String> {
        if value == "Toughness" {
            return Some("Toughness".to_string());
        }
        if let Ok(more) = value.parse::<i16>() {
            return Some(format!("More({more})"));
        }
        let times = match self.svars.get(value)?.trim() {
            "Count$CardPower" => 2,
            "Count$CardPower/Twice" => 3,
            _ => return None,
        };
        Some(format!("Times({times})"))
    }

    /// "If you do, it enters with additional counters on it equal to the same
    /// number and kinds of counters the copied permanent has on it": the step
    /// after a copy on entry, taken with the memory it reads.
    pub(super) fn lane_mixed2_copied_counters(&self, p: &mut Params) -> bool {
        let mut probe = p.clone();
        if probe.take("RememberCloneOrigin").as_deref() != Some("True") {
            return false;
        }
        let step = |name: Option<String>, api: &str| {
            let (is, mut step) = Params::parse(self.svars.get(name?.trim())?)?;
            step.drop_prose();
            (is == api).then_some(step)
        };
        let Some(mut put) = step(probe.take("SubAbility"), "PutCounter") else {
            return false;
        };
        let cleanup = put.take("SubAbility");
        let forgets = cleanup.is_none()
            || step(cleanup, "Cleanup").is_some_and(|mut last| {
                last.take("ClearRemembered").as_deref() == Some("True") && last.exhausted()
            });
        let whole = forgets
            && matches!(put.take("Defined").as_deref(), None | Some("Self"))
            && put.take("ETB").as_deref() == Some("True")
            && put.take("CounterType").as_deref() == Some("EachFromSource")
            && put.take("EachFromSource").as_deref() == Some("Remembered")
            && put.exhausted();
        if whole {
            *p = probe;
        }
        whole
    }

    /// `N` where `count` names the size of the library of `owner` less N.
    pub(super) fn lane_mixed2_all_but(&self, count: &str, owner: &str) -> Option<u32> {
        self.svars
            .get(count.trim())?
            .trim()
            .strip_prefix("Count$ValidLibrary Card.")?
            .strip_prefix(owner)?
            .strip_prefix("/Minus.")?
            .parse()
            .ok()
    }

    pub(super) fn lane_mixed2_exile_all_but(who: &str, keep: u32, face_down: bool) -> String {
        format!("Effect::ExileAllButBottom {{ who: {who}, keep: {keep}, face_down: {face_down} }}")
    }

    /// "Each player exiles all but the bottom six cards of their library face
    /// down", which the reference says player by player.
    pub(super) fn lane_mixed2_each_exiles_all_but(&self, p: &Params) -> Option<String> {
        let mut each = p.clone();
        each.drop_prose();
        if each.take("RepeatPlayers").as_deref() != Some("Player") {
            return None;
        }
        let step = each.take("RepeatSubAbility")?;
        if !each.exhausted() {
            return None;
        }
        let (api, mut dig) = Params::parse(self.svars.get(step.trim())?)?;
        dig.drop_prose();
        dig.take("NoReveal");
        let count = dig.take("DigNum")?;
        let face_down = dig.take("ExileFaceDown").as_deref() == Some("True");
        let whole = api == "Dig"
            && dig.take("ChangeNum").as_deref() == Some("All")
            && dig.take("Defined").as_deref() == Some("Player.IsRemembered")
            && dig.take("DestinationZone").as_deref() == Some("Exile")
            && dig.exhausted();
        let keep = self.lane_mixed2_all_but(&count, "RememberedPlayerCtrl")?;
        whole.then(|| Self::lane_mixed2_exile_all_but("PlayerRel::EachPlayer", keep, face_down))
    }

    /// "Exile all but the bottom card of each opponent's library".
    pub(super) fn lane_mixed2_library_exile_all_but_bottom(p: &mut Params) -> Option<Vec<String>> {
        let mut probe = p.clone();
        let whole = probe.take("Origin").as_deref() == Some("Library")
            && probe.take("Destination").as_deref() == Some("Exile")
            && probe.take("ChangeType").as_deref() == Some("Card.OppOwn+!BottomLibrary");
        if !whole || !probe.exhausted() {
            return None;
        }
        *p = probe;
        Some(vec![Self::lane_mixed2_exile_all_but(
            "PlayerRel::EachOpponent",
            1,
            false,
        )])
    }

    /// "Activate only if there are twenty-five or more loyalty counters among
    /// Jaces you control" on a loyalty ability, as the first of its effects. What
    /// a turn remembers is not asked there: the engine keeps such a record only
    /// for conditions it finds in the usual places.
    pub(super) fn lane_mixed2_loyalty_condition(&self, suffix: &str) -> Option<String> {
        if suffix.is_empty() {
            return Some(String::new());
        }
        match suffix
            .strip_prefix(", condition = Some(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            Some(condition) if !condition.contains("Turn") => Some(format!(
                "Effect::ActivateOnlyIf {{ condition: {condition} }}, "
            )),
            _ => self.deny("an activation condition on a loyalty ability".to_string()),
        }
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

/// A switch the script keeps for "for the first time each turn": on as the
/// permanent enters and as a turn begins, off as the trigger resolves. The
/// engine asks what happened earlier this turn instead, which also answers for
/// what happened before the permanent was there.
impl Tx<'_> {
    /// Finds the switch, if every line about it is one this reader knows.
    pub(super) fn lane_mixed2_find_switch(&mut self, rules: &[(char, String)]) {
        let attacks: Vec<Params> = rules
            .iter()
            .filter(|(kind, _)| *kind == 'T')
            .filter_map(|(_, spec)| Params::parse(spec))
            .filter(|(mode, _)| mode == "AttackersDeclared")
            .map(|(_, p)| p)
            .collect();
        let [attack] = attacks.as_slice() else {
            return;
        };
        let Some(switch) = attack
            .peek("CheckSVar")
            .and_then(|var| self.svars.get(var.trim()))
            .and_then(|def| {
                def.trim()
                    .strip_prefix("Count$Valid Creature.attacking$CardPower/Times.")
            })
            .map(str::to_string)
        else {
            return;
        };
        self.first_time_switch = Some(switch);
        let resets = |mode: &str, p: &Params| {
            mode == "TurnBegin"
                || mode == "ChangesZone"
                    && p.peek("ValidCard") == Some("Card.Self")
                    && p.peek("Destination") == Some("Battlefield")
        };
        let kinds: std::collections::BTreeSet<String> = rules
            .iter()
            .filter(|(kind, spec)| self.lane_mixed2_resets_switch(*kind, spec))
            .filter_map(|(_, spec)| Params::parse(spec))
            .filter(|(mode, p)| resets(mode, p))
            .map(|(mode, _)| mode)
            .collect();
        if kinds.len() != 2 {
            self.first_time_switch = None;
        }
    }

    /// Whether the step writes `value` into the switch and does nothing else.
    pub(super) fn lane_mixed2_sets_switch(&self, p: &Params, value: &str) -> bool {
        let mut p = p.clone();
        p.take("SubAbility");
        self.first_time_switch.is_some()
            && p.take("SVar") == self.first_time_switch
            && p.take("Type").as_deref() == Some("Number")
            && p.take("Expression").as_deref() == Some(value)
            && p.exhausted()
    }

    /// Whether the line only turns the switch on again.
    pub(super) fn lane_mixed2_resets_switch(&self, kind: char, spec: &str) -> bool {
        if kind != 'T' || self.first_time_switch.is_none() {
            return false;
        }
        let Some((mode, mut p)) = Params::parse(spec) else {
            return false;
        };
        p.drop_prose();
        matches!(mode.as_str(), "TurnBegin" | "ChangesZone")
            && p.take("Static").as_deref() == Some("True")
            && p.take("Execute")
                .and_then(|name| self.svars.get(name.trim()))
                .and_then(|body| Params::parse(body))
                .is_some_and(|(api, step)| {
                    api == "StoreSVar"
                        && !step.has("SubAbility")
                        && self.lane_mixed2_sets_switch(&step, "1")
                })
    }

    /// "Whenever you attack with creatures with total power N or greater for the
    /// first time each turn": the number is moved from the check into the
    /// trigger itself.
    pub(super) fn lane_mixed2_first_big_attack(&self, p: &mut Params) {
        if self.first_time_switch.is_none() {
            return;
        }
        let Some(least) = p
            .peek("SVarCompare")
            .and_then(|cmp| cmp.strip_prefix("GE"))
            .filter(|n| n.parse::<u32>().is_ok_and(|n| n > 0))
            .map(str::to_string)
        else {
            return;
        };
        if p.peek("NoResolvingCheck") == Some("True") {
            p.take("NoResolvingCheck");
            p.take("CheckSVar");
            p.take("SVarCompare");
            p.entries.push(("FirstTotalPower".to_string(), least));
        }
    }

    pub(super) fn lane_mixed2_first_big_attack_trigger(
        &mut self,
        least: &str,
        p: &mut Params,
    ) -> Option<String> {
        let yours = p.take("AttackingPlayer").as_deref() == Some("You");
        match p.take("ValidAttackers").as_deref() {
            Some("Creature.YouCtrl") => {}
            Some("Creature") | None if yours => {}
            _ => return self.deny("a total attacking power of other creatures".to_string()),
        }
        Some(format!("Trigger::FirstAttackWithTotalPower({least})"))
    }
}

impl Tx<'_> {
    /// "When you cast that spell, if another player spent mana to cast it": the
    /// spell is one of yours, or your first of the turn, and "that player" is
    /// the one who spent it.
    pub(super) fn lane_mixed2_helped_spell_trigger(&mut self, p: &mut Params) -> Option<String> {
        const YOURS: &str = "Filter::ControlledByYou";
        p.take("ValidSA");
        let any = matches!(p.take("ValidCard").as_deref(), None | Some("Card"));
        if !any || p.take("ValidActivatingPlayer").as_deref() != Some("You") {
            return self.deny("a spell somebody helped to pay for".to_string());
        }
        let filter = match p.take("ActivatorThisTurnCast").as_deref() {
            None => YOURS.to_string(),
            Some("EQ1") => {
                format!("Filter::And(&[{YOURS}, Filter::FirstMatchingSpellThisTurn(&{YOURS})])")
            }
            Some(other) => {
                return self.deny(format!("a spell somebody helped to pay for, `{other}`"));
            }
        };
        // "That player" is no longer the caster.
        self.trigger_mode = Some("SpellCastWithHelp".to_string());
        let filter = self.body.filter_static("TRIGGER", &filter);
        Some(format!("Trigger::SpellCastWithHelp(&{filter})"))
    }
}

/// A cost announced before the target that replaces its restriction: a gift
/// promised, or the spell's own optional cost paid.
impl Tx<'_> {
    /// Whether the face has an optional cost whose payment may replace its
    /// target. One with mana is left out: `casting::requirement_is_reachable_for`
    /// asks only for what is not mana.
    pub(super) fn lane_mixed2_replacing_cost(&self) -> bool {
        self.body
            .optional_cost
            .as_ref()
            .is_some_and(|cost| !cost.contains(['{', '"']))
    }

    /// What `Count$OptionalGenericCostPaid.<paid>.<not>` counts either way.
    pub(super) fn lane_mixed2_paid_pair(&self, var: &str) -> Option<(u32, u32)> {
        let (paid, not) = self
            .svars
            .get(var)?
            .strip_prefix("Count$OptionalGenericCostPaid.")?
            .split_once('.')?;
        Some((paid.trim().parse().ok()?, not.trim().parse().ok()?))
    }

    /// One target with either restriction. The two are of one kind, and in the
    /// graveyard of one player.
    pub(super) fn lane_mixed2_either_target(
        &mut self,
        ordinary: &str,
        paid: &str,
        gift: bool,
    ) -> Option<String> {
        fn parts(spec: &str) -> Option<(&str, &str, &str)> {
            let (kind, rest) = spec.split_once('(')?;
            let rest = rest.strip_suffix(')')?;
            match kind {
                "TargetSpec::Object" | "TargetSpec::Spell" => Some((kind, rest, "")),
                "TargetSpec::CardInGraveyard" => {
                    let at = rest.rfind(", PlayerRel::")?;
                    Some((kind, &rest[..at], &rest[at..]))
                }
                _ => None,
            }
        }
        let (kind, without, whose) = parts(ordinary)?;
        let (other_kind, with, others) = parts(paid)?;
        if kind != other_kind || whose != others {
            return None;
        }
        let (name, filter) = if gift {
            (
                "GIFT",
                format!("Filter::ByGift {{ ordinary: {without}, promised: {with} }}"),
            )
        } else {
            (
                "PAID",
                format!("Filter::ByOptionalCost {{ ordinary: {without}, paid: {with} }}"),
            )
        };
        let filter = self.body.filter_static(name, &filter);
        Some(format!("{kind}(&{filter}{whose})"))
    }
}
