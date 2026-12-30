//! Rules that belong to one game type. The preset holds public settings.
//! A type's changing state belongs here, inside the engine.

use super::GameState;
use super::influence::Influence;
use crate::win::{EndReason, GameResult, Victor};
use baylee_core::ids::{PlayerId, SeatSet};
use baylee_core::preset::{SpecialGameType, star_enemies};
mod archenemy;
mod hidden;
mod traitor;
use traitor::Deal;

/// Star needs only the original positions. Seats are never renumbered.
#[derive(Clone)]
pub(super) enum VariantState {
    Star,
    Traitor(Deal),
    Hidden(Box<hidden::Division>),
    Emperor(Influence),
    Archenemy(Box<archenemy::Table>),
}

// Diagnostics may name the game, never the contents of a secret deal.
impl std::fmt::Debug for VariantState {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Star => out.write_str("Star"),
            Self::Traitor(_) => out.write_str("Traitor"),
            Self::Hidden(_) => out.write_str("HiddenTeams"),
            Self::Emperor(range) => range.fmt(out),
            Self::Archenemy(_) => out.write_str("Archenemy"),
        }
    }
}

impl VariantState {
    pub(super) fn from_type(kind: &SpecialGameType, seed: u64, seats: u8, first: PlayerId) -> Self {
        match kind {
            SpecialGameType::Star => Self::Star,
            SpecialGameType::Traitor(settings) => {
                Self::Traitor(Deal::new(seed, seats, first, settings.truce_rounds))
            }
            SpecialGameType::HiddenTeams(settings) => {
                Self::Hidden(Box::new(hidden::Division::deal(seed, settings)))
            }
            SpecialGameType::Emperor(_) => Self::Emperor(Influence::opening(kind.limits_range())),
            SpecialGameType::Archenemy(_) => {
                Self::Archenemy(Box::new(archenemy::Table::new(first)))
            }
        }
    }

    // Keep the tag stable as variants with their own state are added.
    pub(super) fn hash_into(&self, hash: &mut crate::hasher::Hasher) {
        match self {
            Self::Star => hash.u16(1400),
            Self::Traitor(deal) => deal.hash_into(hash),
            Self::Hidden(division) => division.hash_into(hash),
            Self::Emperor(range) => range.hash_into(hash),
            Self::Archenemy(table) => table.hash_into(hash),
        }
    }

    pub(super) fn is_opponent(&self, other: PlayerId, player: PlayerId) -> bool {
        match self {
            Self::Star => star_enemies(player).contains(other),
            Self::Hidden(division) => other != player && !division.allies(other, player),
            Self::Traitor(deal) => deal.table.barons_side(player) != deal.table.barons_side(other),
            Self::Emperor(_) => player.get() / 3 != other.get() / 3,
            Self::Archenemy(table) => (player == table.boss) != (other == table.boss),
        }
    }
}

impl GameState {
    /// The variant decides its own winners after each departure event.
    #[must_use]
    pub const fn has_variant(&self) -> bool {
        self.variant.is_some()
    }

    /// Sharing a total need not imply sharing a turn.
    pub(super) fn life_partner(&self, player: PlayerId) -> Option<PlayerId> {
        match self.variant {
            None => self.other_head(player),
            Some(
                VariantState::Star
                | VariantState::Hidden(_)
                | VariantState::Emperor(_)
                | VariantState::Archenemy(_),
            ) => None,
            Some(VariantState::Traitor(ref deal)) => {
                deal.partner(player).filter(|&p| !self.has_left(p))
            }
        }
    }

    /// Called once after *all* the losses in one event have taken effect.
    /// An earlier ending, including a win replacing a draw, stands.
    pub(crate) fn after_departures(&mut self) {
        if self.game_end.is_some() {
            return;
        }
        if let Some(variant) = &mut self.variant {
            let remaining = self
                .players
                .iter()
                .filter(|p| !p.has_lost())
                .map(|p| p.id)
                .collect();
            self.game_end = match variant {
                VariantState::Star => star_result(remaining),
                VariantState::Hidden(division) => division.result(remaining),
                VariantState::Emperor(_) => Influence::result(remaining),
                VariantState::Archenemy(table) => {
                    table.departures(remaining, &mut self.turn.active)
                }
                VariantState::Traitor(deal) => {
                    let before = deal.table;
                    let result =
                        deal.result(remaining, self.players.iter().map(|p| p.id).collect());
                    if before != deal.table {
                        self.invalidate_projections();
                    }
                    result
                }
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
