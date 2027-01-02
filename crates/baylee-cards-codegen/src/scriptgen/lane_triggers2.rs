//! Trigger wordings of lane "triggers2": an attack on a player, planeswalker
//! or battle the sentence describes, a permanent that leaves for somewhere
//! else than the graveyard, permanents that become tapped together, one
//! ability printed for two events, and "this ability triggers only once".
use super::{Chain, Params, Tx, counter_kind};

/// What a script asks again of the attacked player as the effect happens.
const STILL_THE_MONARCH: [&str; 2] = [
    "ConditionPlayerDefined$ TriggeredDefendingPlayer",
    "ConditionPlayerContains$ Player.isMonarch",
];

/// Whether an executed line of an attack trigger asks once more whether the
/// attacked player is the monarch, which with the event is an intervening
/// "if" (CR 603.4).
fn asks_the_monarch_again(body: &str) -> bool {
    let parts: Vec<&str> = body.split('|').map(str::trim).collect();
    STILL_THE_MONARCH.iter().all(|half| parts.contains(half))
}

/// The two ability texts as one ability for either event, when nothing else
/// tells them apart.
fn either(first: &str, second: &str) -> Option<String> {
    let (one, rest) = split_trigger(first)?;
    let (other, same) = split_trigger(second)?;
    // An event that is looked back at (CR 603.10a) has no place in a list.
    let looks_back = |trigger: &str| {
        ["Dies", "Leaves", "Sacrific", "PutIntoGraveyard"]
            .iter()
            .any(|word| trigger.contains(word))
    };
    // "Whenever you cast or copy" is one event.
    let magecraft = one
        .strip_prefix("Trigger::SpellCast(")
        .filter(|cast| other.strip_prefix("Trigger::SpellCopied(") == Some(cast))
        .map(|cast| format!("Trigger::SpellCastOrCopied({cast}"));
    (rest == same && one != other && !looks_back(one) && !looks_back(other)).then(|| {
        let event = magecraft.unwrap_or_else(|| format!("Trigger::AnyOf(&[{one}, {other}])"));
        format!("triggered!({event}, {rest}")
    })
}

/// A `triggered!` text split into its trigger and what follows the comma.
fn split_trigger(ability: &str) -> Option<(&str, &str)> {
    let inner = ability.trim().strip_prefix("triggered!(")?.trim_start();
    if !inner.starts_with("Trigger::") {
        return None;
    }
    let mut depth = 0_i32;
    for (at, c) in inner.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => return Some((&inner[..at], inner[at + 1..].trim_start())),
            _ => {}
        }
    }
    None
}

/// What a player leaves to chance, as the script asks for it and as the card
/// says it.
const CHANCES: [(&str, &str); 5] = [
    ("DiscardedAll", "discard one or more cards at random"),
    ("BecomesTargetOnce", "select one or more targets at random"),
    ("FacesDilemma", "choose one or more modes at random"),
    ("FlippedCoinOnce", "flip one or more coins"),
    ("RolledDieOnce", "roll one or more dice"),
];

impl Tx<'_> {
    /// "Whenever you discard one or more cards at random, select one or more
    /// targets at random, …, or roll one or more dice": one ability, which the
    /// script writes once for each of the five.
    #[allow(clippy::option_option)]
    fn lane_triggers2_chance(&mut self, mode: &str, spec: &str) -> Option<Option<()>> {
        if !CHANCES.iter().any(|(event, _)| *event == mode) {
            return None;
        }
        let said = self.oracle.to_ascii_lowercase();
        if !CHANCES.iter().all(|(_, sentence)| said.contains(sentence)) {
            return None;
        }
        let whose = if mode == "BecomesTargetOnce" {
            "ValidCause$ Card.YouCtrl"
        } else {
            "ValidPlayer$ You"
        };
        let kept: Vec<&str> = spec
            .split('|')
            .map(str::trim)
            .filter(|part| !part.starts_with("Mode$") && *part != "Random$ True")
            .collect();
        if !kept.contains(&whose) {
            return Some(self.deny(format!("a `{mode}` trigger at random")));
        }
        let again = kept.contains(&"Secondary$ True");
        let kept: Vec<&str> = kept
            .into_iter()
            .filter(|part| *part != whose && *part != "Secondary$ True")
            .collect();
        let from = self.body.abilities.len();
        let line = format!(
            "Mode$ LeavesToChance | ValidPlayer$ You | {}",
            kept.join(" | ")
        );
        if self.triggered(&line).is_none() {
            return Some(None);
        }
        if again {
            // The same ability for the next of the five.
            match &self.body.abilities[..] {
                [.., first, second] if self.body.abilities.len() == from + 1 && first == second => {
                    self.body.abilities.pop();
                }
                _ => return Some(self.deny(format!("a `{mode}` trigger of its own"))),
            }
        }
        Some(Some(()))
    }

    /// A trigger line whose limit counts for more than one line, or for the
    /// whole game. The outer `None` leaves the line to the older readers.
    #[allow(clippy::option_option)]
    pub(super) fn lane_triggers2_triggered(&mut self, spec: &str) -> Option<Option<()>> {
        let (mode, p) = Params::parse(spec)?;
        if let Some(read) = self.lane_triggers2_chance(&mode, spec) {
            return Some(read);
        }
        if let Some(limit) = p.peek("GameActivationLimit") {
            if limit != "1" || p.has("ActivationLimit") {
                return Some(self.deny(format!("`GameActivationLimit$ {limit}`")));
            }
            return Some(self.lane_triggers2_only_once(&without(spec, "GameActivationLimit$ 1")));
        }
        // Writes down how many spells you have cast this game, for the
        // question [`Self::lane_triggers2_first_spell`] reads.
        if mode == "SpellCast"
            && p.peek("ValidCard") == Some("Card.Self")
            && p.peek("Static") == Some("True")
            && let Some(stored) = p
                .peek("Execute")
                .and_then(|name| self.svars.get(name))
                .and_then(|line| Params::parse(line))
                .and_then(|(_, stored)| stored.peek("SVar").map(str::to_string))
            && self.lane_triggers2_counts_casts_into(&stored)
        {
            return Some(Some(()));
        }
        // "Is exiled from the battlefield" under a mode of its own: the same
        // event as the move from there to exile.
        if mode == "Exiled"
            && p.peek("Origin") == Some("Battlefield")
            && !p.has("Destination")
            && !p.has("WhileKeyword")
        {
            return Some(self.triggered(&spec.replacen(
                "Mode$ Exiled",
                "Mode$ ChangesZone | Destination$ Exile",
                1,
            )));
        }
        if p.peek("Secondary") == Some("True")
            && (p.peek("ActivationLimit") == Some("1")
                || mode == "SpellCopy"
                || self.values_counts_its_resolutions(&p))
        {
            return Some(self.lane_triggers2_second_event(&without(spec, "Secondary$ True")));
        }
        None
    }

    /// "This ability triggers only once": the line without that sentence,
    /// and its trigger wrapped.
    fn lane_triggers2_only_once(&mut self, spec: &str) -> Option<()> {
        let from = self.body.abilities.len();
        self.triggered(spec)?;
        let [read] = &self.body.abilities[from..] else {
            return self.deny("a trigger of its own kind that triggers only once".to_string());
        };
        let Some((trigger, rest)) = split_trigger(read) else {
            return self.deny("a trigger of its own kind that triggers only once".to_string());
        };
        // What the engine finds by its trigger alone would not be found
        // inside another one.
        if [
            "Trigger::Attacks(",
            "Trigger::CommittedCrime",
            "Trigger::Expended",
            "Trigger::OneOrMoreCardsDiscarded",
            "Trigger::DiesAfterDamageByThis",
            "first_this_turn: true",
            "first_time_each_turn: true",
        ]
        .iter()
        .any(|kept| trigger.contains(kept))
        {
            return self.deny(format!("`{trigger}` that triggers only once"));
        }
        let once = format!("triggered!(Trigger::OnlyOnce(&{trigger}), {rest}");
        self.body.abilities.truncate(from);
        self.body.abilities.push(once);
        Some(())
    }

    /// "Whenever you scry or surveil, …. This ability triggers only once each
    /// turn", "when this enters and whenever you gain life, …": the script's
    /// second line is the same ability for the other event, so both are one
    /// ability with one limit.
    fn lane_triggers2_second_event(&mut self, spec: &str) -> Option<()> {
        let from = self.body.abilities.len();
        self.triggered(spec)?;
        let folded = match &self.body.abilities[..] {
            [.., first, second] if self.body.abilities.len() == from + 1 && from > 0 => {
                either(first, second)
            }
            _ => None,
        };
        let Some(folded) = folded else {
            return self.deny("a second trigger event sharing one limit".to_string());
        };
        self.body.abilities.truncate(from - 1);
        self.body.abilities.push(folded);
        Some(())
    }

    /// What `Attacked$` says beyond "you": a filter on the attacker.
    pub(super) fn lane_triggers2_attacked(
        &mut self,
        attacked: &str,
        executed: Option<&str>,
    ) -> Option<String> {
        // "Attacks one of your opponents, if that player is the monarch":
        // the event is the attack on an opponent, and the rest is asked as
        // the trigger is put on the stack and again as it resolves.
        let monarch_is_an_if = executed
            .and_then(|name| self.svars.get(name))
            .is_some_and(|body| asks_the_monarch_again(body));
        let mut said = Vec::new();
        for alternative in attacked.split(',').map(str::trim) {
            let what = match alternative {
                "Battle" => "DefenderIs::Battle".to_string(),
                "Player" => "DefenderIs::Player(PlayerRel::EachPlayer)".to_string(),
                "Player.Opponent+isMonarch" if monarch_is_an_if => {
                    "DefenderIs::Player(PlayerRel::EachOpponent)".to_string()
                }
                "Opponent" | "Player.Opponent" => {
                    "DefenderIs::Player(PlayerRel::EachOpponent)".to_string()
                }
                "Player.isMonarch" => "DefenderIs::Monarch".to_string(),
                "Player.withMostLife" => {
                    "DefenderIs::Player(PlayerRel::MostLifeOrTied)".to_string()
                }
                "Player.EnchantedBy" => {
                    "DefenderIs::Player(PlayerRel::EnchantedPlayer)".to_string()
                }
                "Player.hasMoreLifeThanYou" => "DefenderIs::PlayerWithMoreLifeThanYou".to_string(),
                "Planeswalker.OppCtrl" => {
                    "DefenderIs::PlaneswalkerOf(PlayerRel::EachOpponent)".to_string()
                }
                other => {
                    let Some((kind, least)) = other
                        .strip_prefix("Player.controls")
                        .and_then(|rest| rest.split_once("_GE"))
                        .and_then(|(kind, n)| Some((kind, n.parse::<u8>().ok()?)))
                        .filter(|&(_, n)| n >= 1)
                    else {
                        return self.deny(format!("an attack against `{other}`"));
                    };
                    let expr = self.filter_expr(kind)?;
                    let filter = self.body.filter_static("DEFENDERS", &expr);
                    format!("DefenderIs::PlayerControlling(&{filter}, {least})")
                }
            };
            said.push(format!("Filter::AttackingDefender({what})"));
        }
        match &said[..] {
            [one] => Some(one.clone()),
            _ => Some(format!("Filter::Or(&[{}])", said.join(", "))),
        }
    }

    /// "If that player is the monarch", asked by the executed line.
    pub(super) fn lane_triggers2_attacked_player_if(
        &self,
        mode: &str,
        p: &Params,
    ) -> Option<&'static str> {
        (mode == "Attacks"
            && p.peek("Execute")
                .and_then(|name| self.svars.get(name))
                .is_some_and(|body| asks_the_monarch_again(body)))
        .then_some("Condition::AttackedPlayerIs(DefenderIs::Monarch)")
    }

    /// The executed line without what
    /// [`Self::lane_triggers2_attacked_player_if`] has read off it.
    pub(super) fn lane_triggers2_without_monarch(mode: &str, body: String) -> String {
        if mode != "Attacks" || !asks_the_monarch_again(&body) {
            return body;
        }
        STILL_THE_MONARCH
            .iter()
            .fold(body, |body, half| without(&body, half))
    }

    /// `CheckSVar$` of a trigger, in the words of this lane.
    ///
    /// - "If no opponent has more life than that player", of an attack.
    /// - "If this creature isn't prepared" (CR 723.3a).
    pub(super) fn lane_triggers2_svar_condition(
        &self,
        mode: &str,
        var: &str,
        cmp: &str,
    ) -> Option<String> {
        let said = self
            .svars
            .get(var.trim())
            .map_or(var.trim(), |body| body.trim());
        match (said, cmp) {
            ("TriggeredDefendingPlayer$LifeTotal", "GECount$OppGreatestLifeTotal")
                if mode == "Attacks" =>
            {
                Some("Condition::AttackedPlayerIs(DefenderIs::PlayerNoOpponentTops)".to_string())
            }
            ("Count$ValidSelf Card.!IsPrepared", "GE1") => {
                Some("Condition::SourceMatches(&Filter::Not(&Filter::Prepared))".to_string())
            }
            _ => None,
        }
    }

    /// How often you did something this turn: "if you've scried or surveilled
    /// this turn" adds two counts up, "if you cycled two or more cards this
    /// turn" is one. A name stands for what its line says.
    pub(super) fn lane_triggers2_history_amount(&self, said: &str) -> Option<String> {
        let mut deeds = Vec::new();
        self.lane_triggers2_deeds(said, &mut deeds, 0)?;
        // The older readers have an amount for this one alone.
        if deeds == ["TurnDeed::CastFromGraveyard"] {
            return None;
        }
        Some(format!(
            "Amount::TimesDoneThisTurn(PlayerRel::You, &[{}])",
            deeds.join(", ")
        ))
    }

    fn lane_triggers2_deeds(
        &self,
        said: &str,
        deeds: &mut Vec<&'static str>,
        depth: u8,
    ) -> Option<()> {
        let said = said.trim();
        if depth > 4 {
            return None;
        }
        if let Some(body) = self.svars.get(said) {
            return self.lane_triggers2_deeds(body, deeds, depth + 1);
        }
        if let Some((one, more)) = said.split_once("/Plus.") {
            self.lane_triggers2_deeds(one, deeds, depth + 1)?;
            return self.lane_triggers2_deeds(more, deeds, depth + 1);
        }
        deeds.push(match said {
            "Count$YouScryThisTurn" => "TurnDeed::Scry",
            "Count$YouSurveilThisTurn" => "TurnDeed::Surveil",
            "Count$ThisTurnActivated_Activated.Loyalty+YouCtrl" => "TurnDeed::ActivateLoyalty",
            "Count$ThisTurnActivated_Activated.Cycling+YouCtrl" => "TurnDeed::Cycle",
            "Count$ThisTurnActivated_Activated.YouCtrl+inZoneGraveyard" => {
                "TurnDeed::ActivateInGraveyard"
            }
            "Count$ThisTurnCast_Card.YouCtrl+wasCastFromGraveyard" => "TurnDeed::CastFromGraveyard",
            _ => return None,
        });
        Some(())
    }

    /// The same as a condition.
    pub(super) fn lane_triggers2_history_condition(&self, said: &str, cmp: &str) -> Option<String> {
        let amount = self.lane_triggers2_history_amount(said)?;
        match cmp {
            "GT0" => Some(format!("Condition::AmountAtLeast({amount}, 1)")),
            "EQ0" | "LT1" => Some(format!(
                "Condition::Not(&Condition::AmountAtLeast({amount}, 1))"
            )),
            _ => match cmp.strip_prefix("GE").and_then(|n| n.parse::<u32>().ok()) {
                Some(n) => Some(format!("Condition::AmountAtLeast({amount}, {n})")),
                None => Self::wave15_amount_cmp(&amount, cmp),
            },
        }
    }

    /// "An opponent with the most life among your opponents": nobody else can
    /// be attacked, so the rest of the sentence is that none of them has more.
    pub(super) fn lane_triggers2_must_attack(&self, whom: &str) -> Option<&'static str> {
        let value = whom.trim().strip_prefix("Opponent.lifeEQ")?;
        (self.svars.get(value).map(|line| line.trim()) == Some("Count$OppGreatestLifeTotal"))
            .then_some("Modifier::MustAttackDefender(DefenderIs::PlayerNoOpponentTops)")
    }

    /// "If this spell is the first spell you've cast this game": a script
    /// that asks on resolution writes the count down as the spell is cast,
    /// because another spell may follow it.
    pub(super) fn lane_triggers2_first_spell(&self, var: &str, cmp: &str) -> Option<String> {
        let var = var.trim();
        let first = match self.svars.get(var) {
            Some(line) => line.trim() == "Count$YouCastThisGame" && cmp.trim() == "EQ0",
            None => cmp.trim() == "EQ1" && self.lane_triggers2_counts_casts_into(var),
        };
        first.then(|| "Condition::FirstSpellOfGame".to_string())
    }

    /// Whether the spell's own casting stores how many spells you have cast
    /// this game under `name`.
    fn lane_triggers2_counts_casts_into(&self, name: &str) -> bool {
        self.svars.values().any(|line| {
            Params::parse(line).is_some_and(|(api, p)| {
                api == "StoreSVar"
                    && p.peek("SVar") == Some(name)
                    && p.peek("Type") == Some("Calculate")
                    && p.peek("Expression") == Some("Count$YouCastThisGame")
            })
        })
    }

    /// "You may pay {1} and exile a card from your graveyard. When you do, …"
    pub(super) fn lane_triggers2_mana_and_graveyard_card(
        mana: &str,
        filter: &str,
        effects: &str,
    ) -> String {
        format!(
            "Effect::IfCondition {{ condition: Condition::AmountAtLeast(\
             Amount::CountOf {{ filter: {filter}, zone: ZoneSel::GraveyardYou }}, 1), \
             then: &[Effect::PlayerMayPayManaThen {{ player: PlayerRel::You, \
             cost: mana!(\"{mana}\"), effects: &[Effect::ChooseFromYourGraveyard {{ \
             filter: {filter}, destination: SearchDest::Exile, tapped: false, \
             optional: false }}, {effects}] }}], otherwise: &[] }}"
        )
    }

    /// "Creatures they control can't attack Jaces you control this turn", said
    /// of the player whose turn it is: a restriction on what is attacked, for
    /// every creature that player has when attackers are declared
    /// (CR 611.2c).
    pub(super) fn lane_triggers2_cant_attack_yours(
        &mut self,
        p: &mut Params,
        target: Option<&str>,
    ) -> Option<Vec<String>> {
        if target.is_some()
            || self.trigger_mode.as_deref() != Some("Phase")
            || p.peek("RememberObjects") != Some("TriggeredPlayer")
        {
            return None;
        }
        let mut probe = p.clone();
        probe.drop_prose();
        probe.take("RememberObjects");
        let name = probe.take("StaticAbilities")?;
        let body = self.svars.get(name.trim())?.clone();
        let (mode, mut st) = Params::parse(&body)?;
        st.drop_prose();
        if mode != "CantAttack"
            || st.take("ValidCard").as_deref() != Some("Creature.ControlledBy Remembered")
        {
            return None;
        }
        let attacked = st.take("Target")?;
        let (kind, own) = attacked.split_once('.')?;
        if own != "YouCtrl" || !st.exhausted() {
            return None;
        }
        let attacked = self.filter_expr(&format!("Permanent.{kind}+YouCtrl"))?;
        let attacked = self.body.filter_static("ATTACKED", &attacked);
        *p = probe;
        Some(vec![format!(
            "Effect::CreateContinuousEffect {{ layer: Layer::Text, filter: &{attacked}, \
             modifier: Modifier::CantBeAttackedBy(&Filter::ControlledByActivePlayer), \
             duration: Duration::UntilEndOfTurn }}"
        )])
    }

    /// "… attacking one of your opponents", "attacking enchanted player".
    pub(super) fn lane_triggers2_attacking_atom(atom: &str) -> Option<String> {
        let whom = match atom.strip_prefix("attacking ")? {
            "Opponent" => "PlayerRel::EachOpponent",
            "EnchantedPlayer" => "PlayerRel::EnchantedPlayer",
            "Valid Planeswalker.OppCtrl" => {
                return Some(
                    "Filter::AttackingDefender(DefenderIs::PlaneswalkerOf(PlayerRel::EachOpponent))"
                        .to_string(),
                );
            }
            _ => return None,
        };
        Some(format!(
            "Filter::AttackingDefender(DefenderIs::Player({whom}))"
        ))
    }

    /// "… that's tapped and attacking that player": the instruction that says
    /// whom, and the line without the name it gave.
    pub(super) fn lane_triggers2_take_attacked(&self, p: &mut Params) -> Option<String> {
        let (_, said) = p
            .entries
            .iter_mut()
            .find(|(key, _)| matches!(key.as_str(), "TokenAttacking" | "Attacking"))?;
        if matches!(said.as_str(), "True" | "False") {
            return None;
        }
        let (whom, or_planeswalker) = match said.split_once(" & ") {
            Some((whom, theirs)) => {
                let walker = theirs.strip_prefix("Valid Planeswalker.ControlledBy ")?;
                if walker != whom {
                    return None;
                }
                (whom, true)
            }
            None => (said.as_str(), false),
        };
        let mode = self.trigger_mode.as_deref();
        let rel = match whom {
            "TriggeredDefender" | "DefendingPlayer" if mode == Some("Attacks") => {
                "PlayerRel::DefendingPlayer"
            }
            // The attacked player is that trigger's own player.
            "TriggeredAttackedTarget" if mode == Some("AttackersDeclaredAtTarget") => {
                "PlayerRel::EventPlayer"
            }
            "TriggeredTarget" | "TriggeredPlayer" => self.player_rel(Some(whom))?,
            _ => return None,
        };
        "True".clone_into(said);
        Some(format!(
            "Effect::AttacksWhom {{ whom: {rel}, or_planeswalker: {or_planeswalker} }}"
        ))
    }

    /// "You may put a creature card from among them onto the battlefield tapped
    /// and attacking": the card picked joins the attack as it has entered.
    pub(super) fn lane_triggers2_dig_attacking(
        &mut self,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        if p.take("Attacking").as_deref() != Some("True")
            || p.peek("DestinationZone") != Some("Battlefield")
        {
            return self.deny("`Dig` putting an attacker elsewhere".to_string());
        }
        // "Look at the top six cards" is no reveal, whatever the line says.
        let oracle = self.oracle.to_ascii_lowercase();
        if oracle.contains("look at the top") && !oracle.contains("reveal the top") {
            p.take("Reveal");
        }
        let from = chain.effects.len();
        let line = Self::reconstruct_spec("Dig", &p);
        self.chain(&line, chain)?;
        let dug = chain.effects.get_mut(from)?;
        // The narrower look that has no place for what follows the pick.
        let narrow = "Effect::LookAtTopFind { found: Find::BATTLEFIELD_TAPPED, count: ";
        if let Some((before, rest)) = dug.split_once(narrow)
            && let Some((look, after)) = rest.split_once(" }")
            && let Some((count, look)) = look.split_once(", ")
            && let Some((filter, random)) = look.split_once(", random: ")
        {
            *dug = format!(
                "{before}Effect::PeekAndReveal {{ library: PlayerRel::You, \
                 count: Amount::Fixed({count}), reveal_all: false, reveal_chosen: true, {filter}, \
                 min_pick: 0, max_pick: 1, picked: PeekPickDest::Battlefield {{ tapped: true }}, \
                 rest: PeekRestDest::BottomOfLibrary {{ random: {random} }}, if_picked: &[] }}{after}"
            );
        }
        let picked = "if_picked: &[";
        if dug.matches("Effect::PeekAndReveal {").count() != 1
            || dug.matches(picked).count() != 1
            || !dug.contains("picked: PeekPickDest::Battlefield { tapped: true }")
        {
            return self.deny("`Dig` putting an attacker onto the battlefield".to_string());
        }
        let joins = "Effect::JoinAttack(DefinedObjects::Spec(TargetSpec::EventObject))";
        *dug = dug
            .replacen(picked, &format!("{picked}{joins}, "), 1)
            .replacen(&format!("{joins}, ]"), &format!("{joins}]"), 1);
        Some(())
    }

    /// "Return those cards … If a land enters this way, it enters tapped": the
    /// return itself, and whether that sentence stands before it.
    pub(super) fn lane_triggers2_lands_tapped(
        &self,
        api: String,
        p: Params,
    ) -> (String, Params, bool) {
        match self.lane_triggers2_behind_tapped_lands(&api, &p) {
            Some((api, p)) => (api, p, true),
            None => (api, p, false),
        }
    }

    fn lane_triggers2_behind_tapped_lands(
        &self,
        api: &str,
        p: &Params,
    ) -> Option<(String, Params)> {
        let step = |name: Option<String>| {
            let (api, mut p) = Params::parse(self.svars.get(name?.trim())?)?;
            p.drop_prose();
            Some((api, p))
        };
        let mut p = p.clone();
        if api != "Effect"
            || p.take("RememberObjects").as_deref() != Some("DelayTriggerRemembered")
            || p.take("ForgetOnMoved").as_deref() != Some("Exile")
        {
            return None;
        }
        let entry = p.take("ReplacementEffects")?;
        let back = step(p.take("SubAbility"))?;
        let (_, mut entry) =
            Params::parse(&format!("DB$ Entry | {}", self.svars.get(entry.trim())?))?;
        entry.drop_prose();
        let tap = step(entry.take("ReplaceWith"))?;
        let says = |p: &mut Params, said: &[(&str, &str)]| {
            said.iter()
                .all(|(key, value)| p.take(key).as_deref() == Some(*value))
                && p.exhausted()
        };
        let (tap_api, mut tap) = tap;
        (p.exhausted()
            && says(
                &mut entry,
                &[
                    ("Event", "Moved"),
                    ("ValidCard", "Land.IsRemembered"),
                    ("Destination", "Battlefield"),
                    ("ReplacementResult", "Updated"),
                ],
            )
            && tap_api == "Tap"
            && says(&mut tap, &[("Defined", "ReplacedCard"), ("ETB", "True")]))
        .then_some(back)
    }

    /// "While you have the most life or are tied for most life".
    pub(super) fn lane_triggers2_check_defined_player(p: &mut Params) -> Option<&'static str> {
        if p.peek("CheckDefinedPlayer") != Some("You.withMostLife") {
            return None;
        }
        p.take("CheckDefinedPlayer");
        Some("Condition::PlayerIs(PlayerRel::You, DefenderIs::Player(PlayerRel::MostLifeOrTied))")
    }

    /// `T:Mode$ CounterAddedAll`: "one or more +1/+1 counters are put on one
    /// or more Humans you control".
    pub(super) fn lane_triggers2_counters_together(&mut self, p: &mut Params) -> Option<String> {
        let Some(valid) = p.take("Valid") else {
            return self.deny("a `CounterAddedAll` trigger with no `Valid$`".to_string());
        };
        let code = p.take("CounterType").unwrap_or_default();
        let Some(kind) = counter_kind(&code) else {
            return self.deny(format!("a `CounterAddedAll` trigger for `{code}`"));
        };
        let by = match p.take("ValidSource").as_deref() {
            None => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some(other) => return self.deny(format!("`CounterAddedAll` by `{other}`")),
        };
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("TRIGGER", &expr);
        Some(format!(
            "Trigger::CountersPutTogether {{ kind: {kind}, by: {by}, filter: &{filter} }}"
        ))
    }

    /// `T:Mode$ TapAll`: one or more permanents become tapped together.
    pub(super) fn lane_triggers2_tap_all_trigger(&mut self, p: &mut Params) -> Option<String> {
        let Some(valid) = p.take("ValidCards") else {
            return self.deny("a `TapAll` trigger with no `ValidCards$`".to_string());
        };
        let expr = self.filter_expr(&valid)?;
        let filter = self.body.filter_static("TRIGGER", &expr);
        Some(format!("Trigger::OneOrMoreBecomeTapped(&{filter})"))
    }

    /// A move off the battlefield to somewhere the older reader has no
    /// trigger for: "is returned to its owner's hand", "leaves the
    /// battlefield without dying", "dies or is put into the command zone".
    pub(super) fn lane_triggers2_leaves_to(&mut self, dest: &str, filter: &str) -> Option<String> {
        let mut to = Vec::new();
        for zone in dest.split(',').map(str::trim) {
            to.push(match zone {
                "Hand" => "ZoneRef::Hand",
                "Library" => "ZoneRef::Library",
                "Exile" => "ZoneRef::Exile",
                "Command" => "ZoneRef::Command",
                "Graveyard" => "ZoneRef::Graveyard",
                // No game here is played for ante (CR 407.1).
                "Ante" => continue,
                other => {
                    return self.deny(format!("trigger on a move from Battlefield to {other}"));
                }
            });
        }
        Some(format!(
            "Trigger::LeavesBattlefieldTo {{ to: &[{}], filter: {filter} }}",
            to.join(", ")
        ))
    }

    /// "Whenever you cast your fourth noncreature spell each turn": the spell
    /// matches, and it is the `n`th of its caster's this turn that does.
    pub(super) fn lane_triggers2_nth_matching_spell(
        &mut self,
        valid: &str,
        whose: &str,
        n: u8,
    ) -> Option<String> {
        let expr = self.filter_expr_in_zone(&Self::cast_by(valid, whose), true)?;
        let counted = self.body.filter_static("COUNTED_SPELL", &expr);
        let filter = self.body.filter_static(
            "TRIGGER",
            &format!("Filter::And(&[{expr}, Filter::NthMatchingSpellThisTurn({n}, &{counted})])"),
        );
        Some(format!("Trigger::SpellCast(&{filter})"))
    }

    /// "Whenever a player casts a spell, if it isn't that player's turn":
    /// nobody's turn begins or ends while the trigger waits, so asking it of
    /// the event says all of it.
    pub(super) fn lane_triggers2_spell_off_turn(&mut self, p: &mut Params) -> Option<String> {
        for key in ["ValidSA", "TargetsValid", "ActivatorThisTurnCast"] {
            if p.has(key) {
                return self.deny(format!("a spell off its caster's turn with `{key}$`"));
            }
        }
        let valid = p.take("ValidCard").unwrap_or_else(|| "Card".to_string());
        if valid.split(['.', '+', ',']).any(|atom| atom == "Self") {
            return self.deny("a `SpellCast` trigger on the card itself".to_string());
        }
        p.take("ValidActivatingPlayer");
        let off_turn = "Filter::Not(&Filter::ControlledByActivePlayer)";
        let expr = self.filter_expr_in_zone(&valid, true)?;
        let expr = if expr == "Filter::Any" {
            off_turn.to_string()
        } else {
            format!("Filter::And(&[{expr}, {off_turn}])")
        };
        let filter = self.body.filter_static("TRIGGER", &expr);
        Some(format!("Trigger::SpellCast(&{filter})"))
    }

    /// "When you discard this card" (CR 603.10a: it triggers from the hand
    /// it was in, for the player who discarded it).
    pub(super) fn lane_triggers2_discarded_itself(
        &mut self,
        p: &mut Params,
        zoned: bool,
    ) -> Option<String> {
        if zoned || p.has("ValidCause") || p.has("ValidPlayer") {
            return self.deny("a self-`Discarded` trigger without opponent cause".to_string());
        }
        // The card's owner discards it, and is its controller for that.
        if p.peek("TriggerController") == Some("TriggeredCardController") {
            p.take("TriggerController");
        }
        Some("Trigger::DiscardedThis".to_string())
    }
}

/// `line` without the parameter `param`, as written.
pub(super) fn without(line: &str, param: &str) -> String {
    line.split('|')
        .filter(|part| part.trim() != param)
        .collect::<Vec<_>>()
        .join("|")
}
