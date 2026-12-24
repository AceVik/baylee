//! The table's side of the search memory (`baylee_client_core::searched`):
//! what this seat found in its own library is counted once the game has taken
//! the answer, and listed first the next time the same card searches.

use crate::Duel;
use crate::settings::store;
use baylee_client_core::searched::{self, Memory, Often};
use baylee_core::ids::{CardIndex, ObjectId};
use baylee_engine::choice::PlayerAction;
use bevy::prelude::*;

/// The document this device keeps beside its settings. It is never sent.
const FILE: &str = "searched-cards.json";

/// A find on its way to the game.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Waiting {
    by: CardIndex,
    found: Vec<(ObjectId, CardIndex)>,
}

/// What this table knows of the searches of its deck.
#[derive(Default)]
pub struct Searches {
    /// The key of the account's deck this seat plays
    /// ([`searched::key`]). `None` where the client cannot tell which deck it
    /// is: then nothing is counted and nothing shown.
    pub deck: Option<String>,
    /// This device's memory, once it is read.
    memory: Option<Memory>,
    /// Counted when the game goes on, dropped when it refuses.
    waiting: Option<Waiting>,
    /// The memory changed since it was written.
    unsaved: bool,
}

impl Searches {
    /// The searches of the deck `key` names, with a memory that was read.
    #[must_use]
    pub fn of(key: String, memory: Memory) -> Self {
        Self {
            deck: Some(key),
            memory: Some(memory),
            ..Self::default()
        }
    }

    /// The table lets go of its question. What is remembered stays.
    pub(crate) fn let_go(&mut self) {
        self.waiting = None;
    }

    /// The game refused the answer: nothing was found.
    pub fn refused(&mut self) {
        self.waiting = None;
    }

    /// What `by` found for this deck, the most often first.
    #[must_use]
    pub fn often(&self, by: CardIndex) -> Vec<Often> {
        self.deck
            .as_deref()
            .zip(self.memory.as_ref())
            .map_or_else(Vec::new, |(deck, memory)| memory.often(deck, by))
    }

    /// The cards that searched for this deck, the latest first.
    #[must_use]
    pub fn searchers(&self) -> Vec<CardIndex> {
        self.deck
            .as_deref()
            .zip(self.memory.as_ref())
            .map_or_else(Vec::new, |(deck, memory)| memory.searchers(deck))
    }

    fn change(&mut self, edit: impl FnOnce(&mut Memory, &str) -> bool) -> bool {
        let Some((deck, memory)) = self.deck.as_deref().zip(self.memory.as_mut()) else {
            return false;
        };
        let changed = edit(memory, deck);
        self.unsaved |= changed;
        changed
    }
}

impl Duel {
    /// The card whose search of this seat's library stands now.
    #[must_use]
    pub fn searching(&self) -> Option<CardIndex> {
        let asked = self.interaction.as_ref().filter(|i| i.is_mine())?;
        searched::searcher(self.view.as_ref()?, asked.pending())
    }

    /// Notes what the player's answer finds. Called where every answer
    /// leaves, before the draft is let go.
    pub(crate) fn note_search(&mut self, action: &PlayerAction) {
        let PlayerAction::ChooseObjects { objects } = action else {
            return;
        };
        self.searches.waiting = self.searching().zip(self.view.as_ref()).map(|(by, view)| {
            let found = searched::found(view, objects);
            Waiting { by, found }
        });
    }

    /// Counts the find once the cards have left the library this seat was
    /// looking through: the game has taken the answer. A view that comes in
    /// before still shows them there.
    pub(crate) fn settle_search(&mut self) {
        let Some(view) = self.view.as_ref() else {
            return;
        };
        let taken = self.searches.waiting.take_if(|waiting| {
            !waiting
                .found
                .iter()
                .any(|(id, _)| view.looking_at.iter().any(|card| card.id == *id))
        });
        if let Some(Waiting { by, found }) = taken {
            let cards: Vec<CardIndex> = found.into_iter().map(|(_, card)| card).collect();
            self.searches.change(|memory, deck| {
                memory.count(deck, by, &cards);
                !cards.is_empty()
            });
        }
    }

    /// Names the cards the sheet lists first in the search that stands now.
    pub(crate) fn list_the_often(&mut self) {
        let offered = self
            .searching()
            .zip(self.view.as_ref())
            .zip(self.interaction.as_ref())
            .map_or_else(Vec::new, |((by, view), asked)| {
                searched::offered(view, asked, &self.searches.often(by))
            });
        self.browser.remember(offered);
    }

    /// Forgets what `by` found for this deck.
    pub fn forget_searches_of(&mut self, by: CardIndex) {
        if self.searches.change(|memory, deck| memory.forget(deck, by)) {
            self.list_the_often();
        }
    }

    /// Forgets every search of this deck.
    pub fn forget_searches(&mut self) {
        if self.searches.change(Memory::forget_deck) {
            self.list_the_often();
        }
    }
}

/// What a card is called: the player's own text of it where it has arrived.
#[must_use]
pub fn name(card: CardIndex, texts: Option<&crate::cardtext::CardTexts>) -> Option<String> {
    texts
        .and_then(|texts| texts.face(card, 0))
        .map(|face| face.name)
        .or_else(|| Some(baylee_cards::by_index(card)?.faces.first()?.name.to_owned()))
}

/// Reads the memory once the deck is known, and writes it when it changed. A
/// file that is none of ours is put aside, and the memory begins anew.
pub fn keep_searches(mut duel: ResMut<Duel>) {
    if duel.searches.deck.is_some() && duel.searches.memory.is_none() {
        let memory = store::read_named(FILE).map_or_else(Memory::default, |text| {
            Memory::read(&text).unwrap_or_else(|| {
                store::set_aside(FILE);
                Memory::default()
            })
        });
        duel.searches.memory = Some(memory);
        duel.list_the_often();
    }
    if duel.searches.unsaved {
        duel.searches.unsaved = false;
        if let Some(memory) = duel.searches.memory.as_ref() {
            store::write_named(FILE, &memory.text());
        }
    }
}
