//! Rules that belong to one game type. The preset holds public settings.
//! A type's changing state belongs here, inside the engine.

use super::{GameState, SetupError};
use crate::win::{EndReason, GameResult, Victor};
use baylee_core::ids::{PlayerId, SeatSet};
use baylee_core::preset::{PresetError, SpecialGameType, star_enemies};

/// Star needs only the original positions. Seats are never renumbered.
#[derive(Clone)]
pub(super) enum VariantState {
    Star,
}

// Diagnostics may name the game, never the contents of a secret deal.
impl std::fmt::Debug for VariantState {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Star => out.write_str("Star"),
        }
    }
}

impl VariantState {
    pub(super) fn from_type(kind: &SpecialGameType) -> Result<Self, SetupError> {
        match kind {
            SpecialGameType::Star => Ok(Self::Star),
            SpecialGameType::Traitor(_)
            | SpecialGameType::Emperor
            | SpecialGameType::Archenemy
            | SpecialGameType::HiddenTeams(_) => Err(PresetError::UnsupportedGameType.into()),
        }
    }

    // Keep the tag stable as variants with their own state are added.
    pub(super) fn hash_into(&self, hash: &mut crate::hasher::Hasher) {
        match self {
            Self::Star => hash.u16(1400),
        }
    }

    pub(super) fn is_opponent(&self, other: PlayerId, player: PlayerId) -> bool {
        match self {
            Self::Star => star_enemies(player).contains(other),
        }
    }
}

impl GameState {
    /// The variant decides its own winners after each departure event.
    pub(crate) const fn has_variant(&self) -> bool {
        self.variant.is_some()
    }

    /// Sharing a total need not imply sharing a turn. Only Giant shares
    /// either at present.
    pub(super) fn life_partner(&self, player: PlayerId) -> Option<PlayerId> {
        match self.variant {
            None => self.other_head(player),
            Some(VariantState::Star) => None,
        }
    }

    /// Called once after *all* the losses in one event have taken effect.
    /// An earlier ending, including a win replacing a draw, stands.
    pub(crate) fn after_departures(&mut self) {
        if self.game_end.is_some() {
            return;
        }
        if let Some(variant) = &self.variant {
            let remaining = self
                .players
                .iter()
                .filter(|p| !p.has_lost())
                .map(|p| p.id)
                .collect();
            self.game_end = match variant {
                VariantState::Star => star_result(remaining),
            };
        }
    }
}

/// CR 104.2a applies even if an effect forbids winning. Each survivor
/// checks the two original opponents, independently of the other winners.
fn star_result(remaining: SeatSet) -> Option<GameResult> {
    if remaining.is_empty() {
        return Some(GameResult {
            winner: None,
            reason: EndReason::Draw,
        });
    }
    let winners: SeatSet = remaining
        .iter()
        .filter(|&seat| {
            !star_enemies(seat)
                .iter()
                .any(|enemy| remaining.contains(enemy))
        })
        .collect();
    let first = winners.iter().next()?;
    let victor = if winners.len() == 1 {
        Victor::Player(first)
    } else {
        Victor::Seats(winners)
    };
    Some(GameResult {
        winner: Some(victor),
        reason: EndReason::Star,
    })
}
