//! Which cards a player finds when they search their own library, by the deck
//! they play and the card that searches, so that the next search with it can
//! list them first (owner, 23.12.2026).
//!
//! The memory is this device's alone: it stands in a file of its own and not
//! with the preferences, which travel with the account. It names neither an
//! account nor a deck, only an opaque key for the pair, and it holds no time
//! of day: "last" is a count of searches. It is bounded ([`MAX_LISTS`],
//! [`MAX_FOUND`]), and a file that cannot be read is no memory rather than a
//! fault.
//!
//! What is shown is read off the question: only cards the engine offers now
//! ([`offered`]), so a remembered card says nothing about a library that no
//! longer holds it, and nothing about the order of one that does.

use crate::interaction::Interaction;
use baylee_core::ids::{CardIndex, ObjectId};
use baylee_engine::choice::{ChoicePrompt, Pending};
use baylee_view::{PlayerView, PublicObject, StackItem};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// How many searching cards are remembered, over all decks. The one that has
/// gone longest without a find is given up first.
pub const MAX_LISTS: usize = 256;

/// How many cards are remembered for one searching card. The one found least,
/// and of those longest ago, is given up first.
pub const MAX_FOUND: usize = 24;

/// The longest key worth keeping: a digest in hex.
const MAX_KEY: usize = 64;

/// The longest file worth reading: a full memory is a third of it.
const MAX_TEXT: usize = 512 * 1024;

/// The form of the file. Another one is no memory of ours.
const VERSION: u8 = 1;

/// The one opaque key of an account's deck. The account is in it for the
/// decks that carry the same id for everybody on this device (the offline
/// shelf's built-in ones); a deck an account saved has an id of its own.
#[must_use]
pub fn key(account: &str, deck: &str) -> String {
    use std::fmt::Write as _;
    let mut hash = Sha256::new();
    hash.update(b"baylee searched library\0");
    hash.update(account.as_bytes());
    hash.update([0]);
    hash.update(deck.as_bytes());
    hash.finalize()[..16]
        .iter()
        .fold(String::with_capacity(32), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

/// A card found before, and how often.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Often {
    /// The card found.
    pub card: CardIndex,
    /// How many times.
    pub times: u16,
}

/// One card found, as it is written: the card, how often, and the search it
/// was found in last.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct Find(u32, u16, u64);

/// What one card found for one deck.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
struct List {
    /// The account and the deck, as one opaque key.
    k: String,
    /// The card that searches.
    c: u32,
    /// What it found.
    f: Vec<Find>,
}

impl List {
    fn last(&self) -> u64 {
        self.f.iter().map(|find| find.2).max().unwrap_or(0)
    }
}

/// Every find this device remembers.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Memory {
    v: u8,
    /// Searches counted so far.
    n: u64,
    l: Vec<List>,
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            v: VERSION,
            n: 0,
            l: Vec::new(),
        }
    }
}

impl Memory {
    /// Reads the device's file. `None` where it is not one: the caller puts
    /// it aside and begins anew.
    #[must_use]
    pub fn read(text: &str) -> Option<Self> {
        if text.len() > MAX_TEXT {
            return None;
        }
        let mut memory: Self = serde_json::from_str(text).ok()?;
        if memory.v != VERSION {
            return None;
        }
        memory
            .l
            .retain(|list| !list.f.is_empty() && list.k.len() <= MAX_KEY);
        for list in &mut memory.l {
            list.f.truncate(MAX_FOUND);
        }
        memory.l.truncate(MAX_LISTS);
        memory.n = memory.l.iter().map(List::last).fold(memory.n, u64::max);
        Some(memory)
    }

    /// The file.
    #[must_use]
    pub fn text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    fn list(&self, key: &str, by: CardIndex) -> Option<&List> {
        self.l
            .iter()
            .find(|list| list.c == by.get() && list.k == key)
    }

    /// Counts one search: each card of it once for every copy found.
    pub fn count(&mut self, key: &str, by: CardIndex, found: &[CardIndex]) {
        if found.is_empty() || key.is_empty() || key.len() > MAX_KEY {
            return;
        }
        self.n = self.n.saturating_add(1);
        let now = self.n;
        let at = self
            .l
            .iter()
            .position(|list| list.c == by.get() && list.k == key)
            .unwrap_or_else(|| {
                if self.l.len() >= MAX_LISTS
                    && let Some(oldest) = (0..self.l.len()).min_by_key(|at| self.l[*at].last())
                {
                    self.l.swap_remove(oldest);
                }
                self.l.push(List {
                    k: key.to_owned(),
                    c: by.get(),
                    f: Vec::new(),
                });
                self.l.len() - 1
            });
        let finds = &mut self.l[at].f;
        for card in found {
            if let Some(find) = finds.iter_mut().find(|find| find.0 == card.get()) {
                find.1 = find.1.saturating_add(1);
                find.2 = now;
                continue;
            }
            if finds.len() >= MAX_FOUND
                && let Some(least) = (0..finds.len()).min_by_key(|at| (finds[*at].1, finds[*at].2))
            {
                finds.swap_remove(least);
            }
            finds.push(Find(card.get(), 1, now));
        }
    }

    /// What `by` found for this deck: the most often first, then the latest.
    #[must_use]
    pub fn often(&self, key: &str, by: CardIndex) -> Vec<Often> {
        let mut finds = self
            .list(key, by)
            .map_or_else(Vec::new, |list| list.f.clone());
        finds.sort_by_key(|find| (std::cmp::Reverse((find.1, find.2)), find.0));
        finds
            .into_iter()
            .map(|find| Often {
                card: CardIndex::new(find.0),
                times: find.1,
            })
            .collect()
    }

    /// The cards that searched for this deck, the latest first.
    #[must_use]
    pub fn searchers(&self, key: &str) -> Vec<CardIndex> {
        let mut lists: Vec<&List> = self.l.iter().filter(|list| list.k == key).collect();
        lists.sort_by_key(|list| (std::cmp::Reverse(list.last()), list.c));
        lists
            .into_iter()
            .map(|list| CardIndex::new(list.c))
            .collect()
    }

    /// Forgets what this card found for this deck. Answers whether anything
    /// went.
    pub fn forget(&mut self, key: &str, by: CardIndex) -> bool {
        let before = self.l.len();
        self.l.retain(|list| list.c != by.get() || list.k != key);
        self.l.len() < before
    }

    /// Forgets every search of this deck.
    pub fn forget_deck(&mut self, key: &str) -> bool {
        let before = self.l.len();
        self.l.retain(|list| list.k != key);
        self.l.len() < before
    }
}

/// The card whose search of this seat's own library `pending` is, as the seat
/// sees it. `None` for every other question, for a library that is not this
/// seat's, and where the view does not say which card searches.
///
/// The question itself does not name the card. The stack does: a spell and an
/// ability stay on it while they resolve (CR 608.2n), and nothing resolves
/// but the topmost (CR 608.1). An ability's row carries the card its words are
/// on, so a fetch land is named after it was sacrificed.
#[must_use]
pub fn searcher(view: &PlayerView, pending: &Pending) -> Option<CardIndex> {
    let Pending::ChooseCards {
        player,
        options,
        prompt:
            ChoicePrompt::SearchLibrary
            | ChoicePrompt::SearchLibraryTappedAndHand
            | ChoicePrompt::SearchLibraryOrGraveyard,
        ..
    } = pending
    else {
        return None;
    };
    let own_library = view
        .looking_at
        .iter()
        .filter(|card| options.contains(&card.id))
        .all(|card| card.owner == view.seat)
        && options.iter().any(|id| looked_at(view, *id).is_some());
    if *player != view.seat || !own_library {
        return None;
    }
    let top = view.stack.last()?;
    match top.stack_item.as_ref()? {
        StackItem::Spell => Some(top.card?.index),
        StackItem::Ability { token: Some(_), .. } => None,
        StackItem::Ability { rules, ability, .. } => rules
            .map(|printed| printed.card)
            .or_else(|| ability.map(|ability| ability.card)),
    }
}

fn looked_at(view: &PlayerView, id: ObjectId) -> Option<&PublicObject> {
    view.looking_at.iter().find(|card| card.id == id)
}

/// The cards of `picked` that come out of the library being searched.
#[must_use]
pub fn found(view: &PlayerView, picked: &[ObjectId]) -> Vec<(ObjectId, CardIndex)> {
    picked
        .iter()
        .filter_map(|id| Some((*id, looked_at(view, *id)?.card?.index)))
        .collect()
}

/// The remembered cards the engine offers in this search now, each once, in
/// the memory's order. One card of several copies stands for all of them: the
/// others stay where they are in the list.
#[must_use]
pub fn offered(
    view: &PlayerView,
    interaction: &Interaction,
    often: &[Often],
) -> Vec<(ObjectId, u16)> {
    let offers = interaction.selectable();
    often
        .iter()
        .filter_map(|known| {
            view.looking_at
                .iter()
                .find(|card| {
                    card.card.is_some_and(|card| card.index == known.card)
                        && offers.contains(&card.id)
                })
                .map(|card| (card.id, known.times))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECK: &str = "one";
    const OTHER: &str = "two";
    const FETCH: CardIndex = CardIndex::new(7);
    const TUTOR: CardIndex = CardIndex::new(8);

    fn cards(of: &[u32]) -> Vec<CardIndex> {
        of.iter().copied().map(CardIndex::new).collect()
    }

    fn said(memory: &Memory, key: &str, by: CardIndex) -> Vec<(u32, u16)> {
        memory
            .often(key, by)
            .into_iter()
            .map(|often| (often.card.get(), often.times))
            .collect()
    }

    /// The most often first, then the latest; every card and every deck its
    /// own list, and each copy of a double find counts.
    #[test]
    fn finds_are_counted_for_the_card_and_the_deck() {
        let mut memory = Memory::default();
        memory.count(DECK, FETCH, &cards(&[1]));
        memory.count(DECK, FETCH, &cards(&[2]));
        assert_eq!(said(&memory, DECK, FETCH), [(2, 1), (1, 1)]);
        memory.count(DECK, FETCH, &cards(&[1, 3, 3]));
        assert_eq!(said(&memory, DECK, FETCH), [(1, 2), (3, 2), (2, 1)]);
        memory.count(DECK, FETCH, &[]);
        assert!(said(&memory, DECK, TUTOR).is_empty());
        assert!(said(&memory, OTHER, FETCH).is_empty());
        memory.count(DECK, TUTOR, &cards(&[9]));
        memory.count(OTHER, FETCH, &cards(&[4]));
        assert_eq!(memory.searchers(DECK), [TUTOR, FETCH]);
        assert_eq!(Memory::read(&memory.text()), Some(memory.clone()));

        assert!(memory.forget(DECK, FETCH) && !memory.forget(DECK, FETCH));
        assert_eq!(memory.searchers(DECK), [TUTOR]);
        assert!(memory.forget_deck(DECK) && !memory.forget_deck(DECK));
        assert_eq!(said(&memory, OTHER, FETCH), [(4, 1)], "another deck stays");
    }

    /// The oldest list and the rarest card make room.
    #[test]
    fn the_memory_is_bounded() {
        let mut memory = Memory::default();
        memory.count(DECK, FETCH, &cards(&[1, 1]));
        for card in 2..=u32::try_from(MAX_FOUND).unwrap() + 1 {
            memory.count(DECK, FETCH, &cards(&[card]));
        }
        let kept = said(&memory, DECK, FETCH);
        assert_eq!((kept.len(), kept[0]), (MAX_FOUND, (1, 2)));
        assert!(!kept.contains(&(2, 1)), "found once, and longest ago");

        for card in 0..u32::try_from(MAX_LISTS).unwrap() {
            memory.count(OTHER, CardIndex::new(card), &cards(&[1]));
        }
        assert_eq!(memory.searchers(OTHER).len(), MAX_LISTS);
        assert!(said(&memory, DECK, FETCH).is_empty());
        assert!(memory.text().len() < MAX_TEXT / 3);
        memory.count(&"k".repeat(MAX_KEY + 1), FETCH, &cards(&[1]));
        assert_eq!(memory.l.len(), MAX_LISTS, "no such key is ours");
    }

    /// A file that is not one is no memory, and one that says too much is cut.
    #[test]
    fn a_broken_file_is_no_memory() {
        for broken in ["", "{", "[]", "{\"v\":2,\"n\":0,\"l\":[]}", "{\"v\":1}"] {
            assert_eq!(Memory::read(broken), None, "{broken}");
        }
        assert_eq!(Memory::read(&" ".repeat(MAX_TEXT + 1)), None);
        let long = format!(
            "{{\"v\":1,\"n\":1,\"l\":[{{\"k\":\"one\",\"c\":7,\"f\":[{}]}},\
             {{\"k\":\"one\",\"c\":8,\"f\":[]}}]}}",
            (0..99)
                .map(|card| format!("[{card},1,{card}]"))
                .collect::<Vec<_>>()
                .join(",")
        );
        let mut memory = Memory::read(&long).expect("the form is ours");
        assert_eq!(memory.often(DECK, FETCH).len(), MAX_FOUND);
        assert_eq!(memory.searchers(DECK), [FETCH]);
        // Its clock goes on from the latest find, not from what it claims.
        memory.count(DECK, FETCH, &cards(&[500]));
        assert_eq!(memory.often(DECK, FETCH)[0].card, CardIndex::new(500));
    }
}
