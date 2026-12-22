//! Triggers about keyword actions, single counters, cards milled, attachments
//! that come on and off, creatures that crew, spells copied and countered.

use super::lane_triggers::player_of;
use super::{Chain, Params, Tx, counter_kind};

/// Whether what `trigger` is about is another permanent than the one that
/// sets it off, however the clause names that one.
pub(super) fn is_about_another(trigger: &str) -> bool {
    trigger.starts_with("Trigger::Crews {") || trigger.starts_with("Trigger::AttachmentChanges {")
}

/// The trigger mode whose words mean the same as those of a mode of this
/// module: "that player" is the event's player, and a copied spell is the
/// event's object as a cast one is.
pub(super) fn words_of(mode: &str) -> Option<&'static str> {
    Some(match mode {
        "Shuffled" | "LosesGame" | "BecomeMonarch" | "Proliferate" | "DungeonCompleted"
        | "Milled" | "MilledOnce" => "SearchedLibrary",
        "SpellCopy" => "SpellCast",
        "Exiled" => "ChangesZone",
        _ => return None,
    })
}

impl Tx<'_> {
    /// The event of a mode of this module, or nothing for another mode.
    pub(super) fn lane_events_event(&mut self, mode: &str, p: &mut Params) -> Option<String> {
        match p.take("Secondary").as_deref() {
            None | Some("True") => {}
            Some(other) => return self.deny(format!("`Secondary$ {other}`")),
        }
        match mode {
            "Proliferate" => self.done_by_player("Proliferate", p),
            "DungeonCompleted" => self.done_by_player("CompleteDungeon", p),
            "BecomeMonarch" => self.done_by_player("BecomeMonarch", p),
            "LosesGame" => self.done_by_player("LoseGame", p),
            "Shuffled" => {
                // Nothing else shuffles a library while permanents are out.
                if p.take("ShuffleFromEffect")
                    .is_some_and(|from| from != "True")
                {
                    return self.deny("a library shuffled by no effect".to_string());
                }
                self.done_by_player("Shuffle", p)
            }
            "Explores" => {
                let action = match p.take("ValidExplored").as_deref() {
                    None => "Explore",
                    Some("Land") => "ExploreLand",
                    Some("Card.nonLand") => "ExploreNonland",
                    Some(other) => return self.deny(format!("`ValidExplored$ {other}`")),
                };
                self.done_by_permanent(action, "ValidCard", p)
            }
            "BecomeRenowned" => self.done_by_permanent("BecomeRenowned", "ValidCard", p),
            "Evolved" => self.done_by_permanent("Evolve", "ValidCard", p),
            "BecomesSaddled" => {
                if p.take("FirstTimeSaddled").as_deref() != Some("True") {
                    return self.deny("a Mount saddled a second time in a turn".to_string());
                }
                self.done_by_permanent("BecomeSaddled", "ValidSaddled", p)
            }
            "Transformed" => self.done_by_permanent("Transform", "ValidCard", p),
            "RingTemptsYou" => {
                let filter = self.lane_events_filter("ValidCard", p)?;
                if p.take("ValidPlayer").is_some_and(|who| who != "You") {
                    return self.deny("somebody else's Ring-bearer".to_string());
                }
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::ChooseRingBearer, \
                     who: PlayerRel::You, filter: {filter} }}"
                ))
            }
            "SpellCopy" => {
                let who = self.lane_events_player("ValidActivatingPlayer", p)?;
                let filter = match p.take("ValidCard").as_deref() {
                    None | Some("Card") => "&Filter::Any".to_string(),
                    Some(valid) => self.lane_triggers_cast_filter(valid)?,
                };
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::CopySpell, who: {who}, \
                     filter: {filter} }}"
                ))
            }
            "Countered" => {
                let cause = p.take("ValidCause");
                let card = p.take("ValidCard");
                let spell = p.take("ValidSA");
                let action = match (cause.as_deref(), card.as_deref(), spell.as_deref()) {
                    (Some("SpellAbility.YouCtrl"), None, Some("Spell")) => "CounterSpell",
                    (None, Some("Card.wasCastByYou"), Some("Spell")) => "HaveSpellCountered",
                    _ => return self.deny("trigger mode `Countered`".to_string()),
                };
                Some(format!(
                    "Trigger::Performs {{ action: KeywordAction::{action}, who: PlayerRel::You, \
                     filter: &Filter::Any }}"
                ))
            }
            "Exiled" => {
                if p.take("Origin").as_deref() != Some("Battlefield") {
                    return self.deny("a card exiled from anywhere".to_string());
                }
                let filter = self.lane_events_filter("ValidCard", p)?;
                Some(format!("Trigger::ExiledFromBattlefield({filter})"))
            }
            "Milled" | "MilledOnce" | "MilledAll" => {
                let who = self.lane_events_player("ValidPlayer", p)?;
                let filter = match p.take("ValidCard").as_deref() {
                    None | Some("Card") => "&Filter::Any".to_string(),
                    Some(valid) => self.lane_triggers_cast_filter(valid)?,
                };
                let once = match mode {
                    "Milled" => "Card",
                    "MilledOnce" => "Player",
                    _ => "Time",
                };
                Some(format!(
                    "Trigger::CardsMilled {{ who: {who}, filter: {filter}, \
                     once: MilledOnce::{once} }}"
                ))
            }
            "CounterAddedAll" => {
                let filter = self.lane_events_filter("Valid", p)?;
                self.counters_trigger("CountersPutTogether", &filter, p)
            }
            "TokenCreated" | "TokenCreatedOnce" => self.token_created_trigger(mode, p),
            "Attached" | "Unattached" => {
                let apart = mode == "Unattached";
                let (what, host) = if apart {
                    ("ValidAttachment", "ValidObject")
                } else {
                    ("ValidSource", "ValidTarget")
                };
                let attachment = self.lane_events_filter(what, p)?;
                let to = match p.peek(host) {
                    Some("Permanent") => {
                        p.take(host);
                        "&Filter::Any".to_string()
                    }
                    _ => self.lane_events_filter(host, p)?,
                };
                Some(format!(
                    "Trigger::AttachmentChanges {{ attachment: {attachment}, to: {to}, \
                     apart: {apart} }}"
                ))
            }
            "Crewed" | "Saddled" => {
                let crew = self.lane_events_filter("ValidCrew", p)?;
                let vehicles = mode == "Crewed";
                let phases = p.take("Phase");
                let on_your_turn = p.take("PlayerTurn");
                let in_your_main_phase = match (phases.as_deref(), on_your_turn.as_deref()) {
                    (None, None) => false,
                    (Some("Main1,Main2"), Some("True")) => true,
                    _ => return self.deny(format!("`{mode}` in another phase")),
                };
                Some(format!(
                    "Trigger::Crews {{ crew: {crew}, vehicles: {vehicles}, mounts: {}, \
                     in_your_main_phase: {in_your_main_phase} }}",
                    !vehicles
                ))
            }
            other => self.deny(format!("trigger mode `{other}`")),
        }
    }

    /// Every single counter: "whenever a +1/+1 counter is put on this".
    pub(super) fn counter_put_trigger(&mut self, p: &mut Params) -> Option<String> {
        if p.has("CounterAmount") {
            return self.deny("trigger mode `CounterAdded`".to_string());
        }
        let filter = self.lane_events_filter("ValidCard", p)?;
        self.counters_trigger("CounterPut", &filter, p)
    }

    fn counters_trigger(&mut self, event: &str, filter: &str, p: &mut Params) -> Option<String> {
        let by = self.lane_events_player("ValidSource", p)?;
        let kind = match p.take("CounterType") {
            None => "None".to_string(),
            Some(code) => {
                let Some(kind) = counter_kind(&code) else {
                    return self.deny(format!("`{code}` counters put on"));
                };
                format!("Some({kind})")
            }
        };
        Some(format!(
            "Trigger::{event} {{ by: {by}, kind: {kind}, filter: {filter} }}"
        ))
    }

    /// "Whenever you create a token". Its creator is its owner and has it
    /// under their control as it enters (CR 111.2), and nothing else that is
    /// a token enters.
    fn token_created_trigger(&mut self, mode: &str, p: &mut Params) -> Option<String> {
        if p.take("ValidPlayer").is_some_and(|who| who != "You") {
            return self.deny("a token somebody else creates".to_string());
        }
        let valid = p.take("ValidToken").unwrap_or_default();
        let (noun, rest) = valid.split_once('.').unwrap_or((valid.as_str(), ""));
        if noun.is_empty()
            || rest
                .split('+')
                .any(|atom| !matches!(atom, "" | "token" | "YouCtrl" | "YouOwn"))
        {
            return self.deny(format!("a token `{valid}` that is created"));
        }
        if mode == "TokenCreatedOnce" && p.has("OnlyFirst") {
            return self.deny("the first tokens created in a turn".to_string());
        }
        let expr = self.filter_expr(&format!("{noun}.token+YouCtrl"))?;
        let filter = self.body.filter_static("TRIGGER", &expr);
        Some(if mode == "TokenCreated" {
            format!("Trigger::EntersBattlefield(&{filter})")
        } else {
            format!(
                "Trigger::ChangesZoneAll {{ origin: None, \
                 destination: Some(ZoneRef::Battlefield), filter: &{filter}, \
                 exclude_self: false }}"
            )
        })
    }

    /// What is done to the Vehicle a creature crews or the permanent an
    /// attachment comes to or off from.
    pub(super) fn lane_events_it(
        &mut self,
        api: &str,
        mut p: Params,
        chain: &mut Chain,
    ) -> Option<()> {
        p.take("Defined");
        p.drop_prose();
        let step = match api {
            "Tap" => "Effect::TapEventObject".to_string(),
            "SacrificeAll" => {
                if p.take("Controller").as_deref() != Some("You") {
                    return self.deny("a permanent somebody else sacrifices".to_string());
                }
                "Effect::IfEventObjectMatches { filter: &Filter::ControlledBy(PlayerRel::You), \
                 then: &[Effect::SacrificeEvent] }"
                    .to_string()
            }
            "Destroy" => {
                "Effect::Destroy { target: TargetSpec::EventObject, no_regen: false }".to_string()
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
                    return self.deny("a `Pump` of it by a counted size".to_string());
                };
                let keywords = match p.take("KW").as_deref() {
                    None => "KeywordSet::EMPTY",
                    Some("Haste") => "KeywordSet::HASTE",
                    Some("Flying") => "KeywordSet::FLYING",
                    Some("Trample") => "KeywordSet::TRAMPLE",
                    Some("First Strike") => "KeywordSet::FIRST_STRIKE",
                    Some(other) => return self.deny(format!("`Pump` with `KW$ {other}`")),
                };
                format!(
                    "Effect::PumpEventObject {{ power: {power}, toughness: {toughness}, \
                     keywords: {keywords}, duration: Duration::UntilEndOfTurn }}"
                )
            }
            other => return self.deny(format!("`{other}` on what it is about")),
        };
        if let Some(key) = p.first_key() {
            return self.deny(format!("unclaimed parameter `{api}.{key}`"));
        }
        chain.effects.push(step);
        Some(())
    }

    fn done_by_player(&mut self, action: &str, p: &mut Params) -> Option<String> {
        let who = self.lane_events_player("ValidPlayer", p)?;
        Some(format!(
            "Trigger::Performs {{ action: KeywordAction::{action}, who: {who}, \
             filter: &Filter::Any }}"
        ))
    }

    fn done_by_permanent(&mut self, action: &str, key: &str, p: &mut Params) -> Option<String> {
        let filter = self.lane_events_filter(key, p)?;
        Some(format!(
            "Trigger::Performs {{ action: KeywordAction::{action}, who: PlayerRel::EachPlayer, \
             filter: {filter} }}"
        ))
    }

    fn lane_events_player(&self, key: &str, p: &mut Params) -> Option<&'static str> {
        let valid = p.take(key).unwrap_or_else(|| "Player".into());
        player_of(&valid).or_else(|| self.deny(format!("`{key}$ {valid}`")))
    }

    /// The filter of `key`. That a permanent is on the battlefield goes
    /// without saying.
    fn lane_events_filter(&mut self, key: &str, p: &mut Params) -> Option<String> {
        let Some(valid) = p.take(key) else {
            return self.deny(format!("a trigger with no `{key}$`"));
        };
        let valid = valid.replace("+inZoneBattlefield", "");
        self.lane_triggers_filter(&valid)
    }
}
