//! Bounded per-seat opening rules for custom games, including Tower builds.

use serde::{Deserialize, Serialize};

/// Closed set of starting tokens. Presets cannot define new token rules.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AdventureToken {
    /// A white 1/1 Soldier.
    Companion,
    /// A Treasure, initially tapped.
    Treasure,
    /// A Food.
    Food,
}

/// Additional opening effects reserved for the private Adventure table.
/// The generic draw count, hand limit and mulligans stay in [`SeatOpening`].
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdventureStart {
    /// The zero-based seat index.
    pub seat: u8,
    /// Look at this many cards after keeping the opening hand (0–3).
    pub scry: u8,
    /// An actual card from this seat's deck guaranteed in every opening deal.
    pub signature: Option<crate::ids::CardIndex>,
    /// Start with a companion token.
    pub companion: bool,
    /// Start with a tapped Treasure.
    pub treasure: bool,
    /// Start with a Food.
    pub food: bool,
}

pub(super) fn valid_adventure(preset: &super::GamePreset) -> bool {
    let house = &preset.house_rules;
    let effects = &house.adventure;
    if effects.is_empty() {
        return true;
    }
    let supported = match preset.format {
        super::FormatId::Freeform => preset.seats.iter().all(|seat| seat.commanders.is_empty()),
        super::FormatId::Commander => preset.seats.iter().all(|seat| seat.commanders.len() == 1),
        _ => false,
    };
    supported
        && !house.ranked_duel
        && house.challenge_policy_seed.is_none()
        && house.rule_pack.is_none()
        && house.supplies.is_empty()
        && house.scenario.is_none()
        && effects.len() <= preset.seats.len()
        && effects.is_sorted_by(|a, b| a.seat < b.seat)
        && effects.iter().all(|effect| {
            effect.scry <= 3
                && preset
                    .seats
                    .get(usize::from(effect.seat))
                    .is_some_and(|seat| {
                        effect.signature.is_none_or(|card| {
                            seat.starting_hand.is_none()
                                && seat.deck.iter().any(|entry| entry.card == card)
                        })
                    })
        })
}

/// A seat's opening draw, London mulligan allowance and base hand limit.
///
/// The explicit `SeatSpec::starting_hand` still takes precedence for the first
/// hand; redraws use `cards`. Card effects can change `maximum_hand` in play.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct SeatOpening {
    /// Zero-based seat in the preset.
    pub seat: u8,
    /// Cards drawn initially and on every mulligan (1–9; admitted native packs: 1–32).
    pub cards: u8,
    /// Base maximum hand size for cleanup (1–9; admitted native packs: 1–32).
    pub maximum_hand: u8,
    /// Redraws before the London mulligan costs cards (0–7; admitted native packs: 0–32).
    pub free_mulligans: u8,
}

impl SeatOpening {
    fn valid(self, seats: usize, native: bool) -> bool {
        // This is only a structural bound. The selected compiled lookup must
        // still admit the exact pack and derive every resource from its IDs.
        let (hand, mulligans) = if native { (32, 32) } else { (9, 7) };
        usize::from(self.seat) < seats
            && (1..=hand).contains(&self.cards)
            && (1..=hand).contains(&self.maximum_hand)
            && self.free_mulligans <= mulligans
    }
}

pub(super) fn valid_list(rules: &[SeatOpening], seats: usize, native: bool) -> bool {
    rules.len() <= seats
        && rules.iter().enumerate().all(|(i, rule)| {
            rule.valid(seats, native)
                && !rules[..i].iter().any(|previous| previous.seat == rule.seat)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_bounds_do_not_relax_regular_openings_or_duplicate_seats() {
        let regular = SeatOpening {
            seat: 0,
            cards: 9,
            maximum_hand: 9,
            free_mulligans: 7,
        };
        assert!(valid_list(&[regular], 2, false));
        for large in [
            SeatOpening {
                cards: 10,
                ..regular
            },
            SeatOpening {
                maximum_hand: 10,
                ..regular
            },
            SeatOpening {
                free_mulligans: 8,
                ..regular
            },
            SeatOpening {
                cards: 32,
                maximum_hand: 32,
                free_mulligans: 32,
                ..regular
            },
        ] {
            assert!(!valid_list(&[large], 2, false));
            assert!(valid_list(&[large], 2, true));
        }
        for invalid in [
            SeatOpening {
                cards: 33,
                ..regular
            },
            SeatOpening {
                maximum_hand: 33,
                ..regular
            },
            SeatOpening {
                free_mulligans: 33,
                ..regular
            },
            SeatOpening {
                cards: 0,
                ..regular
            },
            SeatOpening {
                maximum_hand: 0,
                ..regular
            },
            SeatOpening { seat: 2, ..regular },
        ] {
            assert!(!valid_list(&[invalid], 2, true));
        }
        assert!(!valid_list(&[regular, regular], 2, true));
    }
}
