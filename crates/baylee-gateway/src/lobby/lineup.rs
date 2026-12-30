//! What a start reads of a table's decks.
//!
//! Eight chairs may hold twelve decks each, and everything a start asks of
//! them (that they read, that no card is blocked here, that they keep to the
//! table's list) would be asked with every other room of the gateway waiting
//! for the lobby's lock. So the start takes a [`Lineup`] under the lock,
//! which copies no card, checks it outside, and asks under the lock again
//! whether the table is still the one it checked.

use super::rules::Terms;
use super::{LobbyGame, LobbySeat, SeatKind};
use crate::store::Deck;
use crate::{ErrorBody, Json, StatusCode};
use baylee_cards::decks::LoadedDeck;
use std::sync::Arc;

/// Every deck the chairs of a table may play, whatever will be drawn.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Lineup {
    chairs: Vec<Chair>,
    /// What the table holds them to.
    terms: Terms,
}

/// One chair of a [`Lineup`].
#[derive(Clone, Debug, PartialEq)]
struct Chair {
    decks: Vec<Taken>,
    /// The format each was given by its player.
    formats: Vec<String>,
    /// Whether somebody chose them; else the house plays its own deck.
    chosen: bool,
    /// Its partner at a Two-Headed Giant table.
    partner: Option<usize>,
}

/// One deck of a chair.
#[derive(Clone, Debug)]
enum Taken {
    /// Read since it was chosen.
    Read(Arc<LoadedDeck>),
    /// Not read yet: every deck of a table the lobby does not list (its decks
    /// are never warned of), and one that does not read.
    Row(Box<Deck>),
    /// The house's own.
    House,
}

/// The same deck: a choice makes a new one of it, also of the same cards.
impl PartialEq for Taken {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Read(one), Self::Read(other)) => Arc::ptr_eq(one, other),
            (Self::Row(one), Self::Row(other)) => one == other,
            (Self::House, Self::House) => true,
            _ => false,
        }
    }
}

/// The decks of a [`Lineup`], read, by chair.
pub(crate) type Decks = Vec<Vec<Arc<LoadedDeck>>>;

impl Lineup {
    /// The decks at `game` now. Parses none and copies none that was read.
    pub(crate) fn of(game: &LobbyGame) -> Self {
        let terms = game.terms();
        let chairs = game.seats.iter().enumerate().map(|(at, seat)| {
            let seat = game.shared_seat().unwrap_or(seat);
            Chair {
                decks: seat.taken(),
                formats: seat.formats(),
                chosen: seat.assigned(),
                partner: (terms.giant && !game.setup.modes.same_deck)
                    .then(|| game.giant_partner(at))
                    .flatten(),
            }
        });
        Self {
            chairs: chairs.collect(),
            terms,
        }
    }

    /// Whether the table at `game` is still this one.
    pub(crate) fn stands(&self, game: &LobbyGame) -> bool {
        *self == Self::of(game)
    }

    /// Whether somebody chose what the chair at `at` plays: a list is not
    /// asked about the house's own deck.
    pub(crate) fn chosen(&self, at: usize) -> bool {
        self.chairs.get(at).is_some_and(|chair| chair.chosen)
    }

    /// The partner of the chair at `at` in a Two-Headed Giant team.
    pub(crate) fn partner(&self, at: usize) -> Option<usize> {
        self.chairs.get(at)?.partner
    }

    /// What the table holds its decks to.
    pub(crate) const fn terms(&self) -> &Terms {
        &self.terms
    }

    /// The format the chair at `at` says its deck number `deck` is for.
    pub(crate) fn declared(&self, at: usize, deck: usize) -> &str {
        let chair = self.chairs.get(at);
        chair
            .and_then(|chair| chair.formats.get(deck))
            .map_or("commander", String::as_str)
    }

    /// Every deck read, those that were not yet included. One that does not
    /// read refuses the start.
    pub(crate) fn read(&self) -> Result<Decks, (StatusCode, Json<ErrorBody>)> {
        let chairs = self.chairs.iter().map(|chair| {
            let decks = chair.decks.iter().map(|deck| match deck {
                Taken::Read(deck) => Ok(Arc::clone(deck)),
                Taken::Row(deck) => crate::routes::loaded_deck(deck).map(Arc::new),
                Taken::House => crate::routes::house_deck().map(Arc::new),
            });
            decks.collect::<Result<Vec<_>, _>>()
        });
        chairs.collect()
    }
}

impl LobbyGame {
    /// Follow the host across chair changes. A successor has to choose anew.
    pub(crate) fn shared_seat(&self) -> Option<&LobbySeat> {
        let host = self.host.as_ref().filter(|_| self.setup.modes.same_deck)?;
        self.seats.iter().find(|seat| {
            seat.account_id.as_ref() == Some(host) && seat.deck.is_some() && seat.pool.is_empty()
        })
    }

    pub(crate) fn shared_list(&self) -> Option<baylee_core::deckrow::SharedDeck> {
        let deck = self.shared_seat()?.deck.as_ref()?;
        Some(baylee_core::deckrow::SharedDeck::from_rows(
            &deck.cards,
            &deck.sideboard,
            &deck.commanders,
        ))
    }

    pub(crate) fn reset_shared_ready(&mut self) {
        for seat in &mut self.seats {
            seat.said_ready = false;
            if let Some(delegate) = &mut seat.delegate {
                delegate.ready = false;
            }
        }
    }

    /// Takes back the ready of the chairs at `chairs`.
    pub(crate) fn unready(&mut self, chairs: &[usize]) {
        for &at in chairs {
            if let Some(seat) = self.seats.get_mut(at) {
                seat.said_ready = false;
            }
        }
    }
}

impl LobbySeat {
    /// The formats of [`Self::taken`], in its order. The house's own deck has
    /// no row to say one.
    fn formats(&self) -> Vec<String> {
        let one = self.deck.iter().filter(|_| self.pool.is_empty());
        let set = self.pool.iter().map(|one| &*one.deck);
        one.chain(set).map(|deck| deck.format.clone()).collect()
    }

    /// Every deck the chair may play as things stand, as [`Lineup`] has it.
    fn taken(&self) -> Vec<Taken> {
        let taken = |deck: &Deck, read: Option<&Arc<LoadedDeck>>| {
            read.map_or_else(
                || Taken::Row(Box::new(deck.clone())),
                |read| Taken::Read(Arc::clone(read)),
            )
        };
        if !self.pool.is_empty() {
            let set = self.pool.iter();
            return set.map(|one| taken(&one.deck, one.loaded())).collect();
        }
        let read = self.review.as_ref().map(|review| review.loaded());
        match (&self.deck, read) {
            (Some(deck), read) => vec![taken(deck, read)],
            (None, Some(read)) => vec![Taken::Read(Arc::clone(read))],
            (None, None) if self.kind == SeatKind::Ai => vec![Taken::House],
            (None, None) => Vec::new(),
        }
    }

    /// The deck the chair plays as things stand: what its check read, or read
    /// now where nothing has. The house's where it has none.
    pub(crate) fn played(&self) -> Result<Arc<LoadedDeck>, (StatusCode, Json<ErrorBody>)> {
        let read = match &self.deck {
            Some(deck) if !self.pool.is_empty() => self
                .pool
                .iter()
                .find(|one| one.deck.id == deck.id)
                .and_then(super::pool::Pooled::loaded),
            _ => self.review.as_ref().map(|review| review.loaded()),
        };
        match (read, &self.deck) {
            (Some(read), _) => Ok(Arc::clone(read)),
            (None, Some(deck)) => crate::routes::loaded_deck(deck).map(Arc::new),
            // Only an AI's chair the host left alone: a person's without a
            // deck is not ready, and nothing starts.
            (None, None) => crate::routes::house_deck().map(Arc::new),
        }
    }
}

#[cfg(test)]
mod tests;
