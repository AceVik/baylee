//! What an earlier step of the same ability did: "those cards", "a card milled
//! this way", "the creature sacrificed". The readings here are the last ones
//! asked, so a card read before they came is read as it was.

use std::collections::BTreeSet;

use super::constants::counter_kind;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// "Each opponent sacrifices a creature with the greatest power among
    /// creatures that player controls" (*Crackling Doom*), and the same with
    /// the greatest mana value (*Soul Shatter*): the script has every opponent
    /// choose first and all of the chosen sacrificed then, which is what
    /// [`Effect::SacrificeFilter`] does (CR 101.4). Gives the effects and what
    /// the chain goes on with.
    ///
    /// [`Effect::SacrificeFilter`]: baylee_cards_dsl::Effect::SacrificeFilter
    pub(super) fn earlier_strongest_sacrificed(
        &mut self,
        p: &Params,
        sub: Option<&str>,
    ) -> Option<(Vec<String>, Option<String>)> {
        let mut p = p.clone();
        p.drop_prose();
        let who = match p.take("RepeatPlayers")?.as_str() {
            "Player.Opponent" | "Opponent" => "PlayerRel::EachOpponent",
            "Player" => "PlayerRel::EachPlayer",
            _ => return None,
        };
        let (api, mut choose) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if !p.exhausted()
            || api != "ChooseCard"
            || choose.take("Defined").as_deref() != Some("Player.IsRemembered")
            || choose.take("Mandatory").as_deref() != Some("True")
            || choose.take("RememberChosen").as_deref() != Some("True")
        {
            return None;
        }
        let filter = self.earlier_greatest_of_each(&choose.take("Choices")?)?;
        for said_to_the_player in ["Reveal", "AILogic", "ChoiceTitle"] {
            choose.take(said_to_the_player);
        }
        let (api, mut sacrifice) = self.named_step(sub)?;
        if !choose.exhausted()
            || api != "SacrificeAll"
            || sacrifice.take("ValidCards").as_deref() != Some("Card.IsRemembered")
        {
            return None;
        }
        let next = sacrifice.take("SubAbility");
        if !sacrifice.exhausted() {
            return None;
        }
        Some((
            vec![format!(
                "Effect::SacrificeFilter {{ who: {who}, filter: &{filter} }}"
            )],
            next,
        ))
    }

    /// The greatest of their kind among what each player controls.
    fn earlier_greatest_of_each(&mut self, choices: &str) -> Option<String> {
        if choices == "Creature.greatestPowerControlledByRemembered" {
            return Some("Filter::GreatestPowerOfItsController(&Filter::CREATURE)".to_string());
        }
        // "… with the greatest mana value among creatures and planeswalkers
        // that player controls": the number is a count of the same kinds.
        let mut kinds = Vec::new();
        let mut counted = Vec::new();
        for kind in choices.split(',') {
            let (base, atoms) = kind.split_once('.')?;
            let mut theirs = false;
            for atom in atoms.split('+') {
                match atom {
                    "RememberedPlayerCtrl" => theirs = true,
                    "cmcEQX" => {}
                    _ => return None,
                }
            }
            if !theirs || !atoms.contains("cmcEQX") {
                return None;
            }
            kinds.push(base.trim());
            counted.push(format!("{}.RememberedPlayerCtrl", base.trim()));
        }
        let count = format!("Count$Valid {}$GreatestCardManaCost", counted.join(","));
        if self.svars.get("X")?.trim() != count {
            return None;
        }
        let kind = self.filter_expr(&kinds.join(","))?;
        let kind = self.body.filter_static("KIND", &kind);
        Some(format!("Filter::GreatestManaValueOfItsController(&{kind})"))
    }

    /// "During any turn you attacked with three or more creatures, you may
    /// play that card", "you may play it if you control a Kavu": the exiled
    /// card stays playable, and only while this is so for its player. Nothing
    /// is claimed where the permission has no condition, or one that asks
    /// about the permanent that exiled the card: the card in exile is what the
    /// engine asks the condition of.
    pub(super) fn earlier_playable_while(&mut self, said: &mut Params) -> Option<String> {
        let mut probe = said.clone();
        let condition = if let Some(var) = probe.take("CheckSVar") {
            let least = probe
                .take("SVarCompare")
                .unwrap_or_else(|| "GE1".to_string());
            self.svar_condition_clause(&var, &least)?
        } else {
            let valid = probe.take("IsPresent")?;
            self.present_clause(&mut probe, &valid)?
        };
        if ["Source", "Self", "::This", "Attached", "Event", "Another"]
            .iter()
            .any(|word| condition.contains(word))
        {
            return None;
        }
        *said = probe;
        let condition = self.body.condition_static("WHILE", &condition);
        Some(format!("PlayWindow::WhileExiledIf(&{condition})"))
    }

    /// Whether nothing but the chain just read asks what it remembered. Some
    /// scripts forget it in no step of theirs; what the next resolution would
    /// still find there is then nothing a printed sentence speaks of.
    pub(super) fn earlier_asked_only_here(&self, visited: &BTreeSet<String>) -> bool {
        let mut here = visited.clone();
        let mut open: Vec<String> = here.iter().cloned().collect();
        while let Some(name) = open.pop() {
            let Some(body) = self.svars.get(&name) else {
                continue;
            };
            for word in named_in(body) {
                if self.svars.contains_key(word) && here.insert(word.to_string()) {
                    open.push(word.to_string());
                }
            }
        }
        let remembers = |body: &str| body.contains("Remembered");
        let elsewhere = self
            .svars
            .iter()
            .any(|(name, body)| !here.contains(name) && !name.starts_with("AI") && remembers(body));
        let numbers: Vec<&str> = here
            .iter()
            .filter(|name| self.svars.get(*name).is_some_and(|body| remembers(body)))
            .map(String::as_str)
            .collect();
        !elsewhere
            && !self.rules.iter().any(|(kind, body)| {
                remembers(body)
                    || matches!(kind, 'S' | 'R')
                        && named_in(body).any(|word| numbers.contains(&word))
            })
    }

    /// A line no other rule reads, and what follows it.
    pub(super) fn earlier_line(&mut self, spec: &str, chain: &mut Chain) -> Option<()> {
        let (api, mut p) = Params::parse(spec)?;
        p.drop_prose();
        if api != "Effect" || p.has("ValidTgts") {
            return None;
        }
        let next = p.take("SubAbility");
        let effects = self.earlier_said_of_the_spell(&mut p)?;
        chain.effects.extend(effects);
        self.chain_sub_ability(next, chain)
    }

    /// What an ability says of the spell that triggered it: "that creature
    /// enters with X additional +1/+1 counters on it", "exile that card with a
    /// dream counter on it instead of putting it into your graveyard as it
    /// resolves". The script watches for the card's next move from the stack.
    fn earlier_said_of_the_spell(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if self.trigger_mode.as_deref() != Some("SpellCast")
            || p.take("RememberObjects")? != "TriggeredCard"
        {
            return None;
        }
        for key in ["ExileOnMoved", "ForgetOnMoved"] {
            if !matches!(p.take(key).as_deref(), None | Some("Stack")) {
                return None;
            }
        }
        // A spell that is gone is asked nothing, whether or not it is said.
        if p.peek("ConditionDefined") == Some("TriggeredCard") {
            p.take("ConditionDefined");
            let (present, zone) = (p.take("ConditionPresent")?, p.take("ConditionZone"));
            if !matches!(
                (present.as_str(), zone.as_deref()),
                ("Card.inZoneStack", None) | ("Card", Some("Stack"))
            ) {
                return None;
            }
        }
        let number = p.take("SetChosenNumber");
        let name = p.take("ReplacementEffects")?;
        if !p.exhausted() {
            return None;
        }
        let (event, mut move_) = Params::parse(self.svars.get(name.trim())?)?;
        move_.drop_prose();
        if event != "Moved" {
            return None;
        }
        let whose = move_.take("ValidCard")?;
        let to = move_.take("Destination")?;
        let (api, mut with) = self.named_step(move_.take("ReplaceWith").as_deref())?;
        match to.as_str() {
            "Battlefield" => {
                if move_.take("ReplacementResult")? != "Updated"
                    || !move_.exhausted()
                    || whose != "Card.IsRemembered"
                    || api != "PutCounter"
                    || with.take("ETB")? != "True"
                    || with.take("Defined")? != "ReplacedCard"
                {
                    return None;
                }
                let n = with.take("CounterNum").unwrap_or_else(|| "1".to_string());
                let amount = self.earlier_counters_on_the_spell(&n, number.as_deref())?;
                let kinds = with
                    .take("CounterType")
                    .or_else(|| with.take("CounterTypes"))?;
                with.exhausted().then_some(())?;
                kinds
                    .split(',')
                    .map(|kind| {
                        let kind = counter_kind(kind.trim())?;
                        Some(format!(
                            "Effect::EventSpellEntersWith {{ kind: {kind}, amount: {amount} }}"
                        ))
                    })
                    .collect()
            }
            "Graveyard" => {
                if move_.take("Origin")? != "Stack"
                    || move_.take("Fizzle")? != "False"
                    || !move_.exhausted()
                    || number.is_some()
                    || whose != "Card.IsRemembered+YouOwn"
                    || api != "ChangeZone"
                    || with.take("Defined")? != "ReplacedCard"
                    || with.take("Origin")? != "Stack"
                    || with.take("Destination")? != "Exile"
                {
                    return None;
                }
                let counter = match with.take("WithCountersType") {
                    None => "None".to_string(),
                    Some(kind) => format!(
                        "Some(({}, {}))",
                        counter_kind(&kind)?,
                        with.take("WithCountersAmount")
                            .map_or(Some(1), |n| n.parse::<u8>().ok())?
                    ),
                };
                let remembers = with.take("RememberChanged").as_deref() == Some("True");
                let then = match self.named_step(with.take("SubAbility").as_deref()) {
                    None => "Stays",
                    Some((api, step)) if remembers => self.earlier_exiled_spell_then(&api, step)?,
                    Some(_) => return None,
                };
                with.exhausted().then(|| {
                    vec![format!(
                        "Effect::ExileEventSpellAsItResolves(ExiledSpell {{ counter: {counter}, \
                         then: ExiledSpellThen::{then} }})"
                    )]
                })
            }
            _ => None,
        }
    }

    /// How many counters the spell brings: a number, or a count about the
    /// spell itself.
    fn earlier_counters_on_the_spell(&mut self, n: &str, number: Option<&str>) -> Option<String> {
        if n == "Count$ChosenNumber" {
            return self.amount_or_count_ext(number?);
        }
        if number.is_some() {
            return None;
        }
        let Some(count) = self.svars.get(n) else {
            return n.parse::<u16>().ok().map(|n| format!("Amount::Fixed({n})"));
        };
        let less = count.trim().strip_prefix("Remembered$CardManaCost")?;
        if less.is_empty() {
            return Some("Amount::EventManaValue".to_string());
        }
        let less: u32 = less.strip_prefix("/Minus.")?.parse().ok()?;
        Some(format!(
            "Amount::SaturatingSub {{ base: &Amount::EventManaValue, subtract: {less} }}"
        ))
    }

    /// What becomes of the card once the spell was exiled as it resolved.
    fn earlier_exiled_spell_then(&self, api: &str, mut step: Params) -> Option<&'static str> {
        let forgets = self.named_step(step.take("SubAbility").as_deref());
        if forgets.is_some_and(|(api, mut last)| {
            api != "Cleanup"
                || last.take("ClearRemembered").as_deref() != Some("True")
                || !last.exhausted()
        }) {
            return None;
        }
        let then = match api {
            "DelayedTrigger" => {
                let (api, mut back) = self.named_step(step.take("Execute").as_deref())?;
                let returns = step.take("Mode")? == "Phase"
                    && step.take("Phase")? == "End of Turn"
                    && step.take("RememberObjects")? == "Remembered"
                    && api == "ChangeZone"
                    && back.take("Defined")? == "DelayTriggerRememberedLKI"
                    && back.take("Origin")? == "Exile"
                    && back.take("Destination")? == "Hand"
                    && back.exhausted();
                returns.then_some("ReturnsToHandAtNextEndStep")?
            }
            "Pump" => {
                let gains = step.take("Defined")? == "Remembered"
                    && step.take("ConditionDefined")? == "Remembered"
                    && step.take("ConditionPresent")? == "Card.withoutSuspend"
                    && step.take("PumpZone")? == "Exile"
                    && step.take("KW")? == "Suspend"
                    && step.take("Duration")? == "Permanent";
                gains.then_some("GainsSuspend")?
            }
            "AlterAttribute" => {
                let plots =
                    step.take("Defined")? == "Remembered" && step.take("Attributes")? == "Plotted";
                plots.then_some("BecomesPlotted")?
            }
            _ => return None,
        };
        step.exhausted().then_some(then)
    }

    /// One step about what an earlier one remembered, for which no older rule
    /// has the words.
    pub(super) fn earlier_captured_step(&mut self, api: &str, p: &Params) -> Option<Vec<String>> {
        let mut p = p.clone();
        p.take("SubAbility");
        match api {
            "Play" => self.earlier_play(&mut p),
            "Animate" => self.earlier_cards_say_play_me(&mut p, "Remembered", "&Filter::Any"),
            "RepeatEach" => self.earlier_each_of_those_says(&mut p),
            _ => None,
        }
    }

    /// "You may cast any number of spells with total mana value 10 or less
    /// from among them without paying their mana costs", "copy that card. You
    /// may cast the copy".
    fn earlier_play(&mut self, p: &mut Params) -> Option<Vec<String>> {
        self.capture_scope.as_ref()?;
        p.take("DefinedDesc");
        p.take("IfDesc");
        let defined = p.take("Defined");
        let valid = match (defined.as_deref(), p.take("Valid")) {
            (Some("Remembered" | "RememberedCard"), None) => "Card".to_string(),
            (None | Some("Remembered" | "RememberedCard"), Some(valid)) => {
                Self::strip_is_remembered_all_alts(&valid)?
            }
            _ => return None,
        };
        if !matches!(
            p.take("ValidZone").as_deref(),
            None | Some("Exile" | "Graveyard")
        ) || !matches!(p.take("Controller").as_deref(), None | Some("You"))
        {
            return None;
        }
        let copy = match p.take("CopyCard").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let optional = match p.take("Optional").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let count = match p.take("Amount").as_deref() {
            None | Some("1") => "PlayCount::One".to_string(),
            Some("All") => "PlayCount::All".to_string(),
            // How often one card is copied is for who says "three times".
            Some(_) if copy => return None,
            Some(n) => format!("PlayCount::UpTo({})", n.parse::<u8>().ok()?),
        };
        let free = match p.take("WithoutManaCost").as_deref() {
            None => false,
            Some("True") => true,
            Some(_) => return None,
        };
        let cost = match (free, p.take("WithTotalCMC"), p.take("PlayCost")) {
            (false, None, None) => "PlayCostMode::Normal".to_string(),
            (true, None, None) => "PlayCostMode::WithoutPayingManaCost".to_string(),
            (true, Some(most), None) => {
                format!(
                    "PlayCostMode::WithoutPayingWithinTotal({})",
                    most.parse::<u8>().ok()?
                )
            }
            (false, None, Some(generic)) => format!(
                "PlayCostMode::Alternative(mana!(\"{{{}}}\"))",
                generic.parse::<u8>().ok()?
            ),
            _ => return None,
        };
        let cast_only = match p.take("ValidSA").as_deref() {
            // Copies of cards are cast and never played as lands (CR 707.12).
            None if copy || self.zones_only_casts() => true,
            None => false,
            Some("Spell") => true,
            Some(_) => return None,
        };
        if !Self::only_condition_keys_left(p) || !(free || optional) {
            return None;
        }
        let mut atoms = Vec::new();
        for alt in valid.split(',') {
            let kept: Vec<&str> = alt
                .split(['.', '+'])
                .filter(|atom| {
                    // The library the cards came from was yours, and the total
                    // already keeps every single spell within it.
                    !(*atom == "YouOwn" && self.zones_prints(&["your library"])
                        || atom.starts_with("cmcLE") && cost.contains("WithinTotal"))
                })
                .collect();
            let (base, rest) = kept.split_first()?;
            let mut rest = rest.to_vec();
            // What is also a land is no spell (CR 305.9).
            if cast_only && !matches!(*base, "Instant" | "Sorcery") && !rest.contains(&"nonLand") {
                rest.push("nonLand");
            }
            atoms.push(if rest.is_empty() {
                (*base).to_string()
            } else {
                format!("{base}.{}", rest.join("+"))
            });
        }
        let expr = self.filter_expr_in_zone(&atoms.join(","), true)?;
        let filter = self.body.filter_static("PLAYED", &expr);
        let effects = vec![format!(
            "Effect::Play {{ source: PlaySource::Remembered, filter: &{filter}, \
             controller: PlayerRel::You, count: {count}, cost: {cost}, cast_only: {cast_only}, \
             copy: {copy}, exile_instead_of_graveyard: false, optional: {optional} }}"
        )];
        self.wrap_line_condition("Play", p, &mut None, None, effects)
    }

    /// "Creature cards exiled this way gain 'You may cast this card from exile
    /// as long as you control a Lukka planeswalker.'"
    fn earlier_each_of_those_says(&mut self, p: &mut Params) -> Option<Vec<String>> {
        if p.take("UseImprinted")? != "True" || p.take("Zone")? != "Exile" {
            return None;
        }
        let kind = Self::strip_is_remembered_all_alts(&p.take("RepeatCards")?)?;
        let (api, mut says) = self.named_step(p.take("RepeatSubAbility").as_deref())?;
        if api != "Animate" || !p.exhausted() {
            return None;
        }
        let expr = self.filter_expr_in_zone(&kind, true)?;
        let filter = format!("&{}", self.body.filter_static("SAYING", &expr));
        self.earlier_cards_say_play_me(&mut says, "Imprinted", &filter)
    }

    /// The exiled cards get the permission as an ability of their own: "that
    /// card gains 'You may cast this card from exile …'".
    fn earlier_cards_say_play_me(
        &mut self,
        p: &mut Params,
        which: &str,
        filter: &str,
    ) -> Option<Vec<String>> {
        self.capture_scope.as_ref()?;
        if p.take("Defined")? != which || p.take("Duration")? != "Permanent" {
            return None;
        }
        let name = p.take("staticAbilities")?;
        let (mode, mut says) = Params::parse(self.svars.get(name.trim())?)?;
        says.drop_prose();
        if !p.exhausted()
            || mode != "Continuous"
            || says.take("MayPlay")? != "True"
            || says.take("EffectZone")? != "Exile"
            || says.take("AffectedZone")? != "Exile"
        {
            return None;
        }
        let what = match says.take("Affected")?.as_str() {
            "Card.Self" if !self.zones_only_casts() => "play",
            "Card.Self" | "Card.Self+nonLand" => "cast",
            _ => return None,
        };
        let window = if says.exhausted() {
            "PlayWindow::WhileExiled".to_string()
        } else {
            self.earlier_playable_while(&mut says)?
        };
        says.exhausted().then(|| {
            vec![format!(
                "Effect::GrantRememberedExilePermission {{ filter: {filter}, \
                 permission: ExilePermission::{what}({window}) }}"
            )]
        })
    }

    /// "If a land card was milled this way", "if you didn't put a card into
    /// your hand this way": whether one of them is of the kind, as it was
    /// when the earlier step touched it (CR 608.2h).
    pub(super) fn earlier_remembered_condition(
        &mut self,
        p: &mut Params,
        effects: &[String],
    ) -> Option<Vec<String>> {
        let (probe, present, least) = Self::remembered_condition(p)?;
        let some = match least.trim() {
            "GE1" | "GT0" => true,
            "EQ0" | "LT1" | "LE0" => false,
            _ => return None,
        };
        let filter = self.filter_expr_in_zone(&present, true)?;
        let filter = self.body.filter_static("THIS_WAY", &filter);
        *p = probe;
        let (then, otherwise) = if some {
            (effects.join(", "), String::new())
        } else {
            (String::new(), effects.join(", "))
        };
        Some(vec![format!(
            "Effect::IfCondition {{ condition: Condition::RememberedMatches(&{filter}), \
             then: &[{then}], otherwise: &[{otherwise}] }}"
        )])
    }
}

/// The words a line has in its values, one of which may name an `SVar`.
fn named_in(body: &str) -> impl Iterator<Item = &str> {
    body.split([' ', '|', ',', ':', '$', '.', '+', '/', '<', '>', '-'])
        .filter(|word| !word.is_empty())
}
