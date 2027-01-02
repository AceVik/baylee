//! Triggers a script gives a mode of its own: exploring, each single counter,
//! a copied spell, a shuffled library. And two it asks of the card that
//! moved instead of the ability's source.
use super::lane_triggers2::without;
use super::{Params, Tx, counter_kind};

/// "A card for each counter on it", "for each +1/+1 counter on it", of a
/// permanent that left the battlefield.
pub(super) fn counters_on_what_left(count: &str) -> Option<String> {
    let kind = count
        .strip_prefix("TriggeredCard$CardCounters.")
        .or_else(|| count.strip_prefix("TriggeredCardLKICopy$CardCounters."))?;
    Some(match kind {
        "ALL" => "Amount::EventCountersTotal".to_string(),
        kind => format!("Amount::EventCounters({})", counter_kind(kind)?),
    })
}

impl Tx<'_> {
    /// The event of a mode of this module.
    pub(super) fn event_mode(&mut self, mode: &str, p: &mut Params, zoned: bool) -> Option<String> {
        match mode {
            "Explores" => {
                let Some(valid) = p.take("ValidCard") else {
                    return self.deny("an `Explores` trigger with no `ValidCard$`".to_string());
                };
                let action = match p.take("ValidExplored").as_deref() {
                    None => "Explore",
                    Some("Land") => "ExploreLand",
                    Some("Card.nonLand") => "ExploreNonland",
                    Some(other) => return self.deny(format!("explored `{other}`")),
                };
                let filter = self.lane_triggers_filter(&valid)?;
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::{action}, \
                     who: PlayerRel::EachPlayer, filter: {filter} }}"
                ))
            }
            "SpellCopy" => Some(self.spell_cast_or_copy_trigger(p, zoned)?.replacen(
                "Trigger::SpellCastOrCopied(",
                "Trigger::SpellCopied(",
                1,
            )),
            "Shuffled" => {
                // Nothing shuffles a library during a game but a spell or an
                // ability, so that half of the sentence says nothing more.
                // Whose spell it was is not told.
                if !matches!(p.take("ShuffleFromEffect").as_deref(), None | Some("True"))
                    || p.has("ShuffleBySelfControlled")
                {
                    return self.deny("a shuffle by its own player's spell".to_string());
                }
                let who = match p.take("ValidPlayer").as_deref() {
                    None | Some("Player") => "PlayerRel::EachPlayer",
                    Some("You") => "PlayerRel::You",
                    Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
                    Some(other) => return self.deny(format!("a shuffle by `{other}`")),
                };
                Some(format!("Trigger::ShufflesLibrary({who})"))
            }
            "Proliferate" | "DungeonCompleted" | "BecomeMonarch" => {
                let action = match mode {
                    "Proliferate" => "Proliferate",
                    "DungeonCompleted" => "CompleteDungeon",
                    _ => "BecomeMonarch",
                };
                let who = self.event_mode_player(p)?;
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::{action}, who: {who}, \
                     filter: &Filter::Any }}"
                ))
            }
            // Once for each card: "whenever a player mills a nonland card".
            "Milled" => {
                let who = self.event_mode_player(p)?;
                let valid = p.take("ValidCard").unwrap_or_else(|| "Card".to_string());
                let filter = self.lane_triggers_filter(&valid)?;
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::Mill, who: {who}, \
                     filter: {filter} }}"
                ))
            }
            "BecomeRenowned" => {
                let Some(valid) = p.take("ValidCard") else {
                    return self.deny("trigger mode `BecomeRenowned`".to_string());
                };
                let filter = self.lane_triggers_filter(&valid)?;
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::BecomeRenowned, \
                     who: PlayerRel::EachPlayer, filter: {filter} }}"
                ))
            }
            "Countered" => {
                let who = match p.take("ValidCause").as_deref() {
                    Some("SpellAbility.YouCtrl") => "PlayerRel::You",
                    Some("SpellAbility.OppCtrl") => "PlayerRel::EachOpponent",
                    _ => return self.deny("trigger mode `Countered`".to_string()),
                };
                if p.take("ValidSA").as_deref() != Some("Spell") {
                    return self.deny("trigger mode `Countered`".to_string());
                }
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::CounterSpell, who: {who}, \
                     filter: &Filter::Any }}"
                ))
            }
            "TokenCreated" | "TokenCreatedOnce" => self.token_created_trigger(mode, p),
            other => self.deny(format!("trigger mode `{other}`")),
        }
    }

    /// The `ValidPlayer$` of a mode that names nothing else.
    fn event_mode_player(&mut self, p: &mut Params) -> Option<&'static str> {
        Some(match p.take("ValidPlayer").as_deref() {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some(other) => return self.deny(format!("an event of `{other}`")),
        })
    }

    /// "Whenever you create a token". Who creates a token owns it, and it
    /// enters the battlefield (CR 111.2), which nothing else with that owner
    /// and no card does.
    fn token_created_trigger(&mut self, mode: &str, p: &mut Params) -> Option<String> {
        let valid = p.take("ValidToken").unwrap_or_else(|| "Card".to_string());
        let yours = p.take("ValidPlayer");
        if valid.contains(',')
            || !matches!(yours.as_deref(), None | Some("You"))
            || (yours.is_none() && !valid.contains("YouOwn"))
        {
            return self.deny(format!("trigger mode `{mode}`"));
        }
        let (base, words) = valid.split_once('.').unwrap_or((&valid, ""));
        let mut kept: Vec<&str> = words
            .split('+')
            .filter(|word| !matches!(*word, "" | "token" | "YouCtrl" | "YouOwn"))
            .collect();
        kept.extend(["token", "YouOwn"]);
        let filter = self.lane_triggers_filter(&format!("{base}.{}", kept.join("+")))?;
        Some(if mode == "TokenCreated" {
            format!("Trigger::EntersBattlefield({filter})")
        } else {
            format!(
                "Trigger::ChangesZoneAll {{ origin: None, \
                 destination: Some(ZoneRef::Battlefield), filter: {filter}, \
                 exclude_self: false }}"
            )
        })
    }

    /// "Whenever you choose a creature as your Ring-bearer" and "whenever the
    /// Ring tempts you, if you chose a creature other than [this]".
    pub(super) fn ring_bearer_trigger(&mut self, valid: &str, p: &Params) -> Option<String> {
        if p.has("ValidPlayer") || !valid.split(',').all(|one| one.contains("YouCtrl")) {
            return self.deny(format!(
                "a `RingTemptsYou` trigger with `ValidCard$ {valid}`"
            ));
        }
        let filter = self.lane_triggers_filter(valid)?;
        Some(format!("Trigger::RingBearerChosen({filter})"))
    }

    /// "Whenever you get one or more {E}".
    pub(super) fn player_gets_counters_trigger(&mut self, p: &mut Params) -> Option<String> {
        let who = self.event_mode_player(p)?;
        let code = p.take("CounterType").unwrap_or_default();
        if p.has("ValidSource") || p.has("FirstTime") {
            return self.deny("a `CounterAddedOnce` trigger with no `ValidCard$`".to_string());
        }
        let Some(kind) = counter_kind(&code) else {
            return self.deny(format!("a `CounterAddedOnce` trigger for `{code}`"));
        };
        Some(format!(
            "Trigger::GetsPlayerCounters {{ who: {who}, kind: {kind} }}"
        ))
    }

    /// "Whenever you tap an untapped creature an opponent controls". Only
    /// another player's permanents: one's own are tapped by costs and attacks
    /// too, which are not told.
    pub(super) fn player_taps_trigger(&mut self, who: &str, valid: &str) -> Option<String> {
        if who != "You" || !valid.split(',').all(|one| one.contains("OppCtrl")) {
            return self.deny(format!("`{valid}` tapped by `{who}`"));
        }
        let filter = self.lane_triggers_filter(valid)?;
        Some(format!(
            "Trigger::Performs {{ action: KeywordAction::Tap, who: PlayerRel::You, \
             filter: {filter} }}"
        ))
    }

    /// "Two or more creatures you control attack a player": a part of the
    /// event, whose number is the creatures that attack that player.
    pub(super) fn attackers_at_one_player_clause(p: &mut Params) -> Option<String> {
        let least: u32 = p
            .peek("ValidAttackersAmount")?
            .strip_prefix("GE")?
            .parse()
            .ok()?;
        p.take("ValidAttackersAmount");
        Some(format!(
            "Condition::AmountAtLeast(Amount::EventAmount, {least})"
        ))
    }

    /// "Whenever a counter is put on", once for each of them.
    pub(super) fn each_counter_trigger(&mut self, p: &mut Params) -> Option<String> {
        if p.has("CounterAmount") || p.has("ValidSpellAbility") {
            return self.deny("trigger mode `CounterAdded`".to_string());
        }
        let Some(valid) = p.take("ValidCard") else {
            return self.deny("a `CounterAdded` trigger with no `ValidCard$`".to_string());
        };
        let kind = match p.take("CounterType") {
            None => "None".to_string(),
            Some(code) => match counter_kind(&code) {
                Some(kind) => format!("Some({kind})"),
                None => return self.deny(format!("a `CounterAdded` trigger for `{code}`")),
            },
        };
        let by = match p.take("ValidSource").as_deref() {
            None if self.says_you_put_counters() => "PlayerRel::You",
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some(other) => return self.deny(format!("`CounterAdded` by `{other}`")),
        };
        let filter = self.lane_triggers_filter(&valid)?;
        Some(format!(
            "Trigger::EachCounterPut {{ filter: {filter}, kind: {kind}, by: {by} }}"
        ))
    }

    /// A move onto the battlefield out of one other zone.
    pub(super) fn enters_from_trigger(&mut self, origin: &str, filter: &str) -> Option<String> {
        if !matches!(origin, "Graveyard" | "Exile" | "Hand" | "Library") {
            return self.deny(format!("trigger on a move from {origin} to Battlefield"));
        }
        Some(if filter == "&Filter::This" {
            format!("Trigger::EnteredThisFrom(ZoneRef::{origin})")
        } else {
            format!("Trigger::EntersFrom {{ from: ZoneRef::{origin}, filter: {filter} }}")
        })
    }

    /// The same line in the words other readers know: a question to the card
    /// that moved, which is the source itself, is an intervening "if"
    /// (CR 603.4).
    #[allow(clippy::option_option)]
    pub(super) fn asked_of_the_source(&mut self, spec: &str) -> Option<Option<()>> {
        let (_, p) = Params::parse(spec)?;
        if p.peek("ValidCard") != Some("Card.Self") || p.has("CheckSVar") {
            return None;
        }
        let check = p.peek("CheckOnTriggeredCard")?;
        let (name, compared) = check.split_once(' ')?;
        let line = format!(
            "{} | CheckSVar$ {name} | SVarCompare$ {compared}",
            without(spec, &format!("CheckOnTriggeredCard$ {check}"))
        );
        Some(self.triggered(&line))
    }
}
