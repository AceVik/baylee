//! Trigger wordings of lane "triggers2": an attack on a player, planeswalker
//! or battle the sentence describes, a permanent that leaves for somewhere
//! else than the graveyard, permanents that become tapped together, one
//! ability printed for two events, and "this ability triggers only once".
use super::{Params, Tx};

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
    (rest == same && one != other)
        .then(|| format!("triggered!(Trigger::AnyOf(&[{one}, {other}]), {rest}"))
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

impl Tx<'_> {
    /// A trigger line whose limit counts for more than one line, or for the
    /// whole game. The outer `None` leaves the line to the older readers.
    #[allow(clippy::option_option)]
    pub(super) fn lane_triggers2_triggered(&mut self, spec: &str) -> Option<Option<()>> {
        let (mode, p) = Params::parse(spec)?;
        if let Some(limit) = p.peek("GameActivationLimit") {
            if limit != "1" || p.has("ActivationLimit") {
                return Some(self.deny(format!("`GameActivationLimit$ {limit}`")));
            }
            return Some(self.lane_triggers2_only_once(&without(spec, "GameActivationLimit$ 1")));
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
        if mode == "Surveil"
            && p.peek("Secondary") == Some("True")
            && p.peek("ActivationLimit") == Some("1")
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
    /// turn": the script's second line is the same ability for the other
    /// event, so both are one ability with one limit (CR 603.2).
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

    /// "While you have the most life or are tied for most life".
    pub(super) fn lane_triggers2_check_defined_player(p: &mut Params) -> Option<&'static str> {
        if p.peek("CheckDefinedPlayer") != Some("You.withMostLife") {
            return None;
        }
        p.take("CheckDefinedPlayer");
        Some("Condition::PlayerIs(PlayerRel::You, DefenderIs::Player(PlayerRel::MostLifeOrTied))")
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
fn without(line: &str, param: &str) -> String {
    line.split('|')
        .filter(|part| part.trim() != param)
        .collect::<Vec<_>>()
        .join("|")
}
