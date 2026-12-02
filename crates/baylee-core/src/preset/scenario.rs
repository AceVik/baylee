//! Optional tactical-puzzle scenario overrides on [`super::HouseRules`].
//!
//! Omitted on ordinary, ranked, and Tower presets (`skip_serializing_if = "Option::is_none"`),
//! preserving wire bytes and replay hashes identically.

use super::{CardList, DeckEntry, MAX_CARDS_PER_SEAT, PresetError, SeatSpec};
use crate::card_metadata::RulesMetadata;
use serde::{Deserialize, Serialize};

/// One starting-battlefield permanent addressed by `(seat, permanent)`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct BattlefieldSlot {
    /// Zero-based seat index.
    pub seat: usize,
    /// Zero-based index into `seats[seat].starting_battlefield`.
    pub permanent: usize,
}

/// Cards seeded directly into a seat's graveyard before turn 1.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct SeatGraveyard {
    /// Zero-based seat index.
    pub seat: usize,
    /// Cards placed in graveyard order (last entry on top).
    pub cards: Vec<DeckEntry>,
}

/// Turn-1 step in which a scenario starts after skipping mulligans.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioStartStep {
    /// Turn 1, First Main Phase (active player holds priority; skips Untap/Upkeep/Draw).
    FirstMain,
    /// Turn 1, Beginning of Combat (active player holds priority).
    CombatBegin,
}

/// Deterministic tactical-puzzle overrides carried inside [`super::HouseRules`].
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct ScenarioSetup {
    /// Keep every seat's library in exact `SeatSpec::deck` order (`deck[0]` on top,
    /// drawn first) instead of shuffling on setup.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ordered_libraries: bool,
    /// Skip the mulligan window and drop straight into turn 1.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skip_mulligans: bool,
    /// Optional turn-1 step to begin in (implies skipping mulligans).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_step: Option<ScenarioStartStep>,
    /// Cards seeded directly into seat graveyards before turn 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub starting_graveyards: Vec<SeatGraveyard>,
    /// Starting-battlefield permanents that begin tapped.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub starting_tapped: Vec<BattlefieldSlot>,
    /// Starting-battlefield creatures that begin summoning sick on turn 1.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub starting_summoning_sick: Vec<BattlefieldSlot>,
    /// Maximum turn number (`state.turn.number`) in which seat 0 may win.
    /// If seat 0 has not won when turn `max_turns + 1` would begin, seat 0 loses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_turns: Option<u32>,
}

impl ScenarioSetup {
    /// Structural validation against the preset's seats, prints, and rules metadata.
    ///
    /// # Errors
    /// Returns [`PresetError`] on any out-of-range seat, permanent, print, or turn bound.
    pub(super) fn validate(
        &self,
        seats: &[SeatSpec],
        prints_len: usize,
        rules: &RulesMetadata,
    ) -> Result<(), PresetError> {
        if let Some(limit) = self.max_turns
            && !(1..=100).contains(&limit)
        {
            return Err(PresetError::Scenario);
        }
        for slot in self
            .starting_tapped
            .iter()
            .chain(&self.starting_summoning_sick)
        {
            if seats
                .get(slot.seat)
                .is_none_or(|s| slot.permanent >= s.starting_battlefield.len())
            {
                return Err(PresetError::Scenario);
            }
        }
        if self.starting_graveyards.len() > seats.len() {
            return Err(PresetError::Scenario);
        }
        for (idx, gy) in self.starting_graveyards.iter().enumerate() {
            let Some(spec) = seats.get(gy.seat) else {
                return Err(PresetError::Scenario);
            };
            if self.starting_graveyards[..idx]
                .iter()
                .any(|prev| prev.seat == gy.seat)
            {
                return Err(PresetError::Scenario);
            }
            let base_count = spec.deck.len()
                + spec.sideboard.len()
                + spec.starting_hand.as_deref().unwrap_or(&[]).len()
                + spec.starting_battlefield.len()
                + spec.commanders.len();
            let count = base_count.saturating_add(gy.cards.len());
            if count > MAX_CARDS_PER_SEAT {
                return Err(PresetError::TooManyCards {
                    seat: gy.seat,
                    count,
                });
            }
            for (entry, e) in gy.cards.iter().enumerate() {
                if !e.choices.is_valid()
                    || e.rule_print.is_some_and(|id| {
                        rules
                            .prints
                            .get(usize::from(id.get()))
                            .is_none_or(|r| r.card != e.card)
                    })
                {
                    return Err(PresetError::CardMetadata);
                }
                if usize::from(e.print.get()) >= prints_len {
                    return Err(PresetError::PrintOutOfRange {
                        seat: gy.seat,
                        list: CardList::StartingGraveyard,
                        entry,
                        print: e.print.get(),
                    });
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    use crate::preset::HouseRules;

    #[test]
    fn default_house_rules_omits_scenario_field() {
        let json = serde_json::to_value(HouseRules::default()).unwrap();
        assert!(json.get("scenario").is_none());
        let roundtrip: HouseRules = serde_json::from_value(json).unwrap();
        assert_eq!(roundtrip.scenario, None);
    }
}
