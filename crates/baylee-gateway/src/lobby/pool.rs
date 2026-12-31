//! Several decks for one chair (`docs/protocol/chairs.md` §"Several decks
//! for an AI's chair"): the host names a set, and the start draws one of
//! it.
//!
//! While the room waits, a chair with a set has no deck, and
//! [`LobbySeat::deck_name`] is the set's names; whoever reads the table then
//! learns the set and nothing more, because there is nothing more to learn.
//! The draw is made by `try_start` and written with the change to
//! `Playing` ([`LobbyGame::deal`]); the set stays beside it for the rematch,
//! which draws again.

use super::rules::Terms;
use super::warnings::Review;
use super::{LobbyGame, LobbySeat, SeatKind};
use crate::store::Deck;
use baylee_cards::decks::LoadedDeck;
use baylee_cards::formats::{FREEFORM, PoolFacts};
use baylee_protocol::decksets;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::sync::Arc;

/// The most deck text the chairs of one room may hold together, in bytes.
/// They are kept in memory while the room stands and in its row while the
/// game runs. A Commander deck with a printing on every row is about 10 KB.
pub(crate) const MAX_ROOM_TEXT: usize = 2 * 1024 * 1024;

/// One deck of a set, as the chair and the kept row of its game share it. It
/// is replaced and never changed, so its digest is made once: a running
/// game's row is asked every few seconds whether it is still what was written
/// (`keep/mod.rs`), and a set may be a megabyte of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SetDeck {
    deck: Arc<Deck>,
    digest: u64,
}

impl SetDeck {
    /// A digest of everything the deck says.
    pub(crate) const fn digest(&self) -> u64 {
        self.digest
    }
}

impl From<Deck> for SetDeck {
    fn from(deck: Deck) -> Self {
        let text = serde_json::to_string(&deck).unwrap_or_default();
        Self {
            digest: crate::keep::digest(&text),
            deck: Arc::new(deck),
        }
    }
}

impl std::ops::Deref for SetDeck {
    type Target = Deck;

    fn deref(&self) -> &Deck {
        &self.deck
    }
}

impl Serialize for SetDeck {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        self.deck.serialize(to)
    }
}

impl<'de> Deserialize<'de> for SetDeck {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        Deck::deserialize(from).map(Self::from)
    }
}

/// One deck of a chair's set.
#[derive(Clone, Debug)]
pub(crate) struct Pooled {
    /// The deck, as it is read when the host names it.
    pub(crate) deck: SetDeck,
    /// Ephemeral check of this deck, as [`LobbySeat::review`] is of a single one.
    pub(super) review: Option<Box<Review>>,
}

impl Pooled {
    /// The deck beside its cards. Whoever gives a chair decks reads them
    /// before it takes the lobby's lock, so that nothing does under it.
    pub(crate) fn read(deck: Deck, cards: LoadedDeck) -> Self {
        Self {
            deck: deck.into(),
            review: Some(Review::of(Arc::new(cards))),
        }
    }

    /// Works out what a table with these terms has against the deck, before
    /// it is given to a chair there ([`super::warnings::Ahead`]).
    pub(crate) fn judge(&self, terms: &Terms, facts: Option<&Arc<PoolFacts>>) {
        if let Some(review) = &self.review {
            review.judge(terms, &self.deck.format, facts);
        }
    }

    /// The deck's cards, where they were read.
    pub(crate) fn loaded(&self) -> Option<&Arc<LoadedDeck>> {
        self.review.as_deref().map(Review::loaded)
    }
}

impl From<Deck> for Pooled {
    fn from(deck: Deck) -> Self {
        SetDeck::from(deck).into()
    }
}

impl From<SetDeck> for Pooled {
    fn from(deck: SetDeck) -> Self {
        Self { deck, review: None }
    }
}

/// Which deck each chair with a set was dealt, by deck id. Kept as ids: a
/// host who changes the set while a start is being prepared changes what the
/// draw finds, never which deck an index means.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Draw(Vec<Option<String>>);

impl LobbySeat {
    /// Whether the chair has something to play: a deck, or a set to draw
    /// one from.
    #[must_use]
    pub(crate) const fn assigned(&self) -> bool {
        self.deck.is_some() || !self.pool.is_empty()
    }

    /// The format of the chair's deck. A set has the one all its decks
    /// share, else `freeform`, also once one of it is drawn: the listing
    /// tells the set.
    pub(crate) fn deck_format(&self) -> Option<&str> {
        let one = self.deck.iter().filter(|_| self.pool.is_empty());
        let mut formats = one
            .chain(self.pool.iter().map(|one| &*one.deck))
            .map(|deck| deck.format.as_str());
        let first = formats.next()?;
        Some(if formats.all(|format| format == first) {
            first
        } else {
            FREEFORM
        })
    }

    /// The chair plays exactly this deck.
    pub(crate) fn give_deck(&mut self, name: String, deck: Deck) {
        self.pool = Vec::new();
        self.deck_name = name;
        self.deck = Some(deck);
        self.review = None;
        self.off_list = false;
    }

    /// The chair plays one of these decks, drawn at the start; one is that
    /// deck, none is back to what the chair plays by itself.
    pub(crate) fn give_set<D: Into<Pooled>>(&mut self, mut decks: Vec<D>) {
        self.pool = Vec::new();
        self.deck = None;
        self.review = None;
        self.off_list = false;
        match decks.len() {
            0 if self.kind == SeatKind::Ai => "Victory".clone_into(&mut self.deck_name),
            0 => self.deck_name.clear(),
            1 => {
                let Pooled { deck, review } = decks.remove(0).into();
                self.give_deck(deck.name.clone(), Deck::clone(&deck));
                self.review = review;
            }
            _ => {
                self.pool = decks.into_iter().map(Into::into).collect();
                self.name_the_set();
            }
        }
    }

    /// Writes the set's names as the chair's deck name.
    pub(crate) fn name_the_set(&mut self) {
        if !self.pool.is_empty() {
            self.deck_name = decksets::line(self.pool.iter().map(|one| one.deck.name.as_str()));
        }
    }

    /// Takes a set away and leaves a single deck alone: a set is a host's
    /// for an AI, and never a person's.
    pub(crate) fn drop_set(&mut self) {
        if !self.pool.is_empty() {
            self.pool = Vec::new();
            self.deck_name.clear();
        }
    }

    /// A mirror or a set can outlive the account that supplied it. Keep
    /// the cards for the rematch as a private room copy. Clearing just
    /// the owner would advertise the old deck id as a shared deck.
    pub(super) fn forget_deck_owner(&mut self, account: &str) -> bool {
        let detach = |deck: &mut Deck| {
            deck.account_id.clear();
            deck.id = crate::auth::new_id();
            crate::routes::SUBMITTED.clone_into(&mut deck.kind);
            deck.offered = false;
            deck.description = None;
            deck.origin = None;
            deck.sleeve = None;
            deck.playmat = None;
        };
        let mut changed = false;
        for one in &mut self.pool {
            if one.deck.account_id == account {
                let mut copy = Deck::clone(&one.deck);
                detach(&mut copy);
                if self.deck.as_ref().is_some_and(|d| d.id == one.deck.id) {
                    self.deck = Some(copy.clone());
                }
                one.deck = copy.into();
                changed = true;
            }
        }
        for deck in self.deck.iter_mut().chain(self.brought.as_deref_mut()) {
            if deck.account_id == account {
                detach(deck);
                changed = true;
            }
        }
        changed
    }

    /// Empties the chair and leaves the host's set on it, waiting for the
    /// next AI it seats there.
    pub(crate) fn vacate_beside_the_set(&mut self) {
        let set = std::mem::take(&mut self.pool);
        self.vacate();
        self.pool = set;
        self.name_the_set();
    }

    /// The bytes all decks the chair holds come to as text: what it plays,
    /// its set, and what its bridge brought.
    pub(crate) fn deck_text(&self) -> usize {
        let set = self.pool.iter().map(|one| &*one.deck);
        self.deck
            .iter()
            .chain(set)
            .chain(self.brought.as_deref())
            .map(text_of)
            .sum()
    }
}

/// The bytes one deck's text comes to.
pub(crate) fn text_of(deck: &Deck) -> usize {
    deck.cards
        .iter()
        .chain(&deck.sideboard)
        .chain(&deck.commanders)
        .chain(&deck.description)
        .chain([&deck.name, &deck.format])
        .map(String::len)
        .sum()
}

impl LobbyGame {
    /// Draws one deck for every chair with a set. `pick` answers an even
    /// index below the number it is given (`auth::even_index`); the game's
    /// own seed is never asked, so a record's seed says nothing about it.
    pub(crate) fn draw_decks(&self, mut pick: impl FnMut(usize) -> usize) -> Draw {
        Draw(
            self.seats
                .iter()
                .map(|seat| {
                    let set = seat.pool.len();
                    (set > 0 && !self.setup.modes.same_deck)
                        .then(|| seat.pool.get(pick(set)))
                        .flatten()
                        .map(|one| one.deck.id.clone())
                })
                .collect(),
        )
    }

    /// Writes the draw into the chairs. Only with the change to `Playing`,
    /// under one hold of the lobby.
    pub(crate) fn deal(&mut self, draw: &Draw) {
        for (seat, dealt) in self.seats.iter_mut().zip(&draw.0) {
            if seat.pool.is_empty() {
                continue;
            }
            seat.deck = seat
                .pool
                .iter()
                .find(|one| Some(&one.deck.id) == dealt.as_ref())
                .map(|one| Deck::clone(&one.deck));
        }
    }

    /// Takes the draw back: the chairs have their sets again and no deck.
    pub(crate) fn undeal(&mut self) {
        for seat in &mut self.seats {
            if !seat.pool.is_empty() {
                seat.deck = None;
            }
        }
    }

    /// Reads the table as the draw makes it and leaves it as it was.
    pub(crate) fn dealt<T>(&mut self, draw: &Draw, read: impl FnOnce(&Self) -> T) -> T {
        self.deal(draw);
        let answer = read(self);
        self.undeal();
        answer
    }

    /// Every chair's decks as `known` has them now, each kept as it was
    /// where the store no longer does, and where it grew beyond what a room
    /// may hold ([`MAX_ROOM_TEXT`]). A deck lent for one table has no row and
    /// stays what it was.
    pub(crate) fn refresh_decks(&mut self, known: &std::collections::HashMap<String, Pooled>) {
        let mut held: usize = self.seats.iter().map(LobbySeat::deck_text).sum();
        let mut now = |deck: &Deck| {
            let now = known
                .get(&deck.id)
                .filter(|_| deck.kind != crate::routes::SUBMITTED)?;
            let (was, is) = (text_of(deck), text_of(&now.deck));
            let then = held - was + is;
            if is > was && then > MAX_ROOM_TEXT {
                return None;
            }
            held = then;
            Some(now.clone())
        };
        for seat in &mut self.seats {
            if let Some(Pooled { deck, review }) = seat.deck.as_ref().and_then(&mut now) {
                seat.deck_name.clone_from(&deck.name);
                seat.deck = Some(Deck::clone(&deck));
                seat.review = review;
            }
            for one in &mut seat.pool {
                if let Some(now) = now(&one.deck) {
                    *one = now;
                }
            }
            seat.name_the_set();
        }
    }
}

#[cfg(test)]
mod tests;
