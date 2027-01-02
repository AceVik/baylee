//! Triggers a script gives a mode of its own: exploring, each single counter,
//! a copied spell, a shuffled library. And two it asks of the card that
//! moved instead of the ability's source.
use super::lane_triggers2::without;
use super::{Params, Tx, counter_kind};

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
            other => self.deny(format!("trigger mode `{other}`")),
        }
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
