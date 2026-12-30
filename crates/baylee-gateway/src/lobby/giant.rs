//! Team deck checks. A waiting room's report is informational; a start holds
//! the decks themselves up to the same rules (`routes/room_list.rs`).
//!
//! A chair may play any of twelve decks and so may its partner, and a listing
//! asks all of their pairs. So what is against a deck alone is worked out once
//! ([`Alone`]), and a pair costs one walk along two short lists ([`Unified`]).

use super::warnings::Review;
use super::{LobbyGame, LobbySeat};
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{Problem, two_headed_giant};
use baylee_core::ids::CardIndex;
use baylee_core::types::SupertypeSet;
use std::cmp::Ordering;

/// The cards of a deck its partner's may not have too, in order: every one
/// but a basic land, as [`two_headed_giant`] compares two decks.
#[derive(Clone, Debug)]
pub(crate) struct Unified(Vec<CardIndex>);

impl Unified {
    pub(crate) fn of(deck: &LoadedDeck) -> Self {
        let mut cards: Vec<_> = deck.main.iter().map(|copy| copy.index).collect();
        cards.sort_unstable();
        cards.dedup();
        cards.retain(|&card| {
            baylee_cards::by_index(card)
                .is_some_and(|def| !def.faces[0].supertypes.contains(SupertypeSet::BASIC))
        });
        Self(cards)
    }

    /// Whether the two have a card only one of a team may bring.
    pub(crate) fn overlaps(&self, mate: &Self) -> bool {
        let (mut ours, mut theirs) = (&self.0[..], &mate.0[..]);
        while let ([one, more @ ..], [other, rest @ ..]) = (ours, theirs) {
            match one.cmp(other) {
                Ordering::Equal => return true,
                Ordering::Less => ours = more,
                Ordering::Greater => theirs = rest,
            }
        }
        false
    }
}

/// What the team's rules have against a deck before its partner is asked, for
/// one format and starting life.
#[derive(Clone, Debug)]
pub(super) struct Alone {
    format: String,
    sixty: bool,
    problems: Vec<Problem>,
}

impl Alone {
    pub(super) fn of(deck: &LoadedDeck, format: &str, sixty: bool) -> Self {
        Self {
            format: format.to_owned(),
            sixty,
            problems: two_headed_giant(deck, None, format, sixty),
        }
    }

    pub(super) fn is_for(&self, format: &str, sixty: bool) -> bool {
        self.format == format && self.sixty == sixty
    }
}

impl LobbyGame {
    pub(crate) fn giant_partner(&self, at: usize) -> Option<usize> {
        let seat = self.seats.get(at)?;
        let team = seat.team?;
        self.seats.iter().position(|other| {
            other.seat != at
                && other.team == Some(team)
                && (self.setup.format.is_host()
                    || self.rules.formats.len() == 1
                    || other.deck_format() == seat.deck_format())
        })
    }

    /// What the team's rules say of the chair at `at` with this deck in it:
    /// one of its own, or one of the set it draws from.
    pub(super) fn team_problems(&self, at: usize, review: &Review, format: &str) -> Vec<Problem> {
        if !self.setup.two_headed_giant {
            return Vec::new();
        }
        let sixty = self.setup.starting_life == 60;
        let mut problems = match review.alone(format, sixty) {
            Some(alone) => alone.problems.clone(),
            None => Alone::of(review.loaded(), format, sixty).problems,
        };
        // Two Commander decks may be alike. Never compare another player's
        // unclaimed rematch deck or probe their deck by moving an unready
        // chair between teams.
        let overlaps = !self.setup.modes.same_deck
            && !sixty
            && self
                .giant_partner(at)
                .map(|i| &self.seats[i])
                .filter(|partner| self.seat_ready(&self.seats[at]) && self.seat_ready(partner))
                .into_iter()
                .flat_map(LobbySeat::reviewed)
                .any(|(_, mate)| review.unified().overlaps(mate.unified()));
        if overlaps {
            problems.push(Problem::TeamOverlap);
        }
        problems
    }
}

#[cfg(test)]
mod tests;
