//! Triggers about counters that come off a permanent, life lost at one time,
//! excess damage, final chapters, a Vehicle that becomes crewed, a card that is
//! foretold and a creature that fights.

use super::{Params, Tx, counter_kind};

impl Tx<'_> {
    /// The event of a mode of this module, or nothing for another mode.
    pub(super) fn lane_removed_event(&mut self, mode: &str, p: &mut Params) -> Option<String> {
        match p.take("Secondary").as_deref() {
            None | Some("True") => {}
            Some(other) => return self.deny(format!("`Secondary$ {other}`")),
        }
        match mode {
            "CounterRemoved" | "CounterRemovedOnce" => self.counters_removed_trigger(mode, p),
            "BecomesCrewed" => {
                let action = match p.take("FirstTimeCrewed").as_deref() {
                    None | Some("False") => "BecomeCrewed",
                    Some("True") => "BecomeCrewedFirst",
                    Some(other) => return self.deny(format!("`FirstTimeCrewed$ {other}`")),
                };
                if p.has("ValidCrewAmount") {
                    return self.deny("a Vehicle crewed by a number of creatures".to_string());
                }
                self.done_by_permanent(action, "ValidCard", p)
            }
            "LifeLostAll" => {
                let who = self.lane_events_player("ValidPlayer", p)?;
                let exactly = match p.take("ValidAmountEach") {
                    None => "None".to_string(),
                    Some(each) => match each.strip_prefix("EQ").map(str::parse::<u8>) {
                        Some(Ok(n)) if n > 0 => format!("Some({n})"),
                        _ => return self.deny(format!("life lost by `{each}` each")),
                    },
                };
                Some(format!(
                    "Trigger::LifeLostAtOnce {{ who: {who}, exactly: {exactly} }}"
                ))
            }
            "ExcessDamage" | "ExcessDamageAll" => {
                let to = self.lane_events_filter("ValidTarget", p)?;
                let combat = match p.take("CombatDamage").as_deref() {
                    None => "None",
                    Some("True") => "Some(true)",
                    Some("False") => "Some(false)",
                    Some(other) => return self.deny(format!("`CombatDamage$ {other}`")),
                };
                let together = mode == "ExcessDamageAll";
                Some(format!(
                    "Trigger::ExcessDamage {{ to: {to}, combat: {combat}, together: {together} }}"
                ))
            }
            "AbilityTriggered" | "AbilityResolves" => self.final_chapter_trigger(mode, p),
            "Foretell" => self.done_by_player("Foretell", p),
            "Fight" => self.done_by_permanent("Fight", "ValidCard", p),
            other => self.deny(format!("trigger mode `{other}`")),
        }
    }

    /// The player who attacks, for a trigger of [`Tx::attacker_is_active`].
    pub(super) fn attacking_player(&self) -> &'static str {
        if self.attacker_is_active {
            "PlayerRel::ActivePlayer"
        } else {
            "PlayerRel::EventPlayer"
        }
    }

    /// "Whenever the final chapter ability of a Saga you control resolves"
    /// and "whenever the final chapter of a Saga you control triggers".
    /// Which event made another ability trigger is not kept.
    fn final_chapter_trigger(&mut self, mode: &str, p: &mut Params) -> Option<String> {
        let which = p.take("ValidSpellAbility").unwrap_or_default();
        let resolves = mode == "AbilityResolves";
        let is_final = match which.as_str() {
            "Triggered.LastChapter" => {
                resolves || p.take("ValidMode").as_deref() == Some("CounterAdded")
            }
            "Ability.LastChapter" => resolves,
            _ => false,
        };
        if !is_final {
            return self.deny(format!("trigger mode `{mode}`"));
        }
        let action = if resolves {
            "FinalChapterResolve"
        } else {
            "FinalChapterTrigger"
        };
        self.done_by_permanent(action, "ValidSource", p)
    }

    /// "Whenever one or more loyalty counters are removed from this" and,
    /// for each of them, "whenever a +1/+1 counter is removed from this".
    fn counters_removed_trigger(&mut self, mode: &str, p: &mut Params) -> Option<String> {
        let Some(kind) = p.take("CounterType").as_deref().and_then(counter_kind) else {
            return self.deny("counters of any kind that are removed".to_string());
        };
        // The last one, of a permanent whose script leaves the battlefield
        // unsaid. Time counters come off a suspended card in exile as well.
        if let Some(left) = p.take("NewCounterAmount") {
            self.require_permanent_keyword(mode)?;
            if left != "0"
                || kind == "CounterKind::Time"
                || p.take("ValidCard").as_deref() != Some("Card.Self")
            {
                return self.deny(format!("counters removed down to {left}"));
            }
            return Some(format!(
                "Trigger::LastCounterRemoved {{ kind: {kind}, by: None }}"
            ));
        }
        let filter = self.lane_events_filter("ValidCard", p)?;
        let each = mode == "CounterRemoved";
        Some(format!(
            "Trigger::CountersRemoved {{ kind: {kind}, filter: {filter}, each: {each} }}"
        ))
    }
}
