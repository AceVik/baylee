//! Trading a card no game takes for one it does.
//!
//! A deck may hold a card this build cannot play, and the player who wants to
//! play tonight needs another in its place. The sheet over the builder opens
//! on one such card, offers the cards that stand closest to it, and trades
//! every copy of it, main deck, sideboard and command zone, in one edit.
//!
//! Closest is read off what is printed: the type, the cost, the colours and
//! the English words of the rules text, whose rarer words weigh more. The
//! missing card has no abilities here to compare, so nothing is claimed about
//! its rules. An offer says why it is one.

use super::advisor::Goal;
use super::{DeckBuilder, Entry, PoolCard, Zone};
use crate::cardsearch::SearchBox;
use crate::i18n::Phrase;
use baylee_core::deckrow::PrintChoice;
use baylee_core::ids::CardIndex;
use std::collections::{HashMap, HashSet};

/// The most cards offered at once: what a player reads through, not a pool.
pub const OFFERED: usize = 48;

/// Of how many cards the rules text is compared, those with the closest frame.
/// A colour has thousands, and the sheet opens at a press.
const READ: usize = 1500;

/// From this likeness of the words on, the words are a reason of their own.
const ALIKE: f32 = 0.23;

/// Why a card is offered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    /// It does the same kind of thing.
    Role(Goal),
    /// Its rules text has the same rare words.
    Words,
    /// It is the same kind of card and costs the same.
    Frame,
    /// It costs the same.
    Cost,
    /// It is the same kind of card.
    Kind,
}

impl Reason {
    /// What the offer says under its picture.
    #[must_use]
    pub const fn phrase(self) -> Phrase {
        match self {
            Self::Role(goal) => goal.label(),
            Self::Words => Phrase::ReplaceWhyWords,
            Self::Frame => Phrase::ReplaceWhyFrame,
            Self::Cost => Phrase::ReplaceWhyCost,
            Self::Kind => Phrase::ReplaceWhyKind,
        }
    }
}

/// One card to take instead.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Offered {
    /// Its slot in the pool.
    pub slot: usize,
    /// Why it is offered, the best reason first. Empty for a card the player
    /// searched for that the deck's format or colours do not take.
    pub why: Vec<Reason>,
}

/// The open replacement.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Replacing {
    /// The card to be replaced.
    slot: usize,
    pub(super) search: SearchBox,
    offers: Vec<Offered>,
    /// Counts up with every new list, for a screen that keeps what it drew.
    revision: u64,
}

impl Replacing {
    /// The card to be replaced, by its slot.
    #[must_use]
    pub const fn slot(&self) -> usize {
        self.slot
    }

    /// The cards to take instead, the closest first.
    #[must_use]
    pub fn offers(&self) -> &[Offered] {
        &self.offers
    }

    /// Changes with the list.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether the list is what was typed rather than what was proposed.
    #[must_use]
    pub fn searching(&self) -> bool {
        !self.search.field.text().trim().is_empty()
    }
}

/// What a card's printed words come to, for comparing two cards.
struct Words {
    /// Words and pairs of words, each once.
    terms: Vec<u64>,
    roles: Vec<Goal>,
}

impl Words {
    fn of(text: &str, name: &str) -> Self {
        let plain = text.to_lowercase().replace(&name.to_lowercase(), "~");
        let mut terms = Vec::new();
        let mut aside = false;
        let mut last = 0;
        for word in plain.split_inclusive(|c: char| !c.is_alphanumeric()) {
            // A reminder in brackets explains a keyword; the keyword counts.
            aside |= word.starts_with('(');
            let bare = word.trim_matches(|c: char| !c.is_alphanumeric());
            if !aside && !bare.is_empty() {
                let term = hash(0, bare);
                terms.push(term);
                terms.push(hash(last, bare));
                last = term;
            }
            aside &= !word.ends_with(')');
            aside |= word.ends_with('(');
        }
        terms.sort_unstable();
        terms.dedup();
        Self {
            terms,
            roles: roles(&plain),
        }
    }

    fn of_card(card: &PoolCard) -> Self {
        Self::of(
            &baylee_cards::oracle::words(CardIndex::new(card.index)),
            &card.english_name,
        )
    }
}

/// FNV-1a over a word, started from the word before it for a pair.
fn hash(seed: u64, word: &str) -> u64 {
    word.bytes()
        .fold(seed ^ 0xcbf2_9ce4_8422_2325, |sum, byte| {
            (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// What a card is for, by the words every such card is printed with.
fn roles(text: &str) -> Vec<Goal> {
    let any = |signs: &[&str]| signs.iter().any(|sign| text.contains(sign));
    let mut roles = Vec::new();
    if any(&[
        "destroy target",
        "destroy all",
        "exile target",
        "exile all",
        "counter target",
        "damage to any target",
        "damage to target",
        "damage to each creature",
        "gets -",
        "get -",
    ]) {
        roles.push(Goal::Answers);
    }
    if any(&[
        "draw a card",
        "draw two",
        "draw three",
        "draw x",
        "cards, then discard",
    ]) {
        roles.push(Goal::Draw);
    }
    if any(&["add {", "add one mana", "add two mana", "add x mana"])
        || (text.contains("search your library") && text.contains("land"))
    {
        roles.push(Goal::Ramp);
    }
    roles
}

/// The card types that say what a card is played as, the telling one first.
const KINDS: [&str; 7] = [
    "Creature",
    "Planeswalker",
    "Instant",
    "Sorcery",
    "Enchantment",
    "Artifact",
    "Battle",
];

/// How close two cards' types are, out of 30.
fn kinds_alike(one: &PoolCard, other: &PoolCard) -> f32 {
    let lead = |card: &PoolCard| KINDS.iter().position(|kind| card.is(kind));
    match (lead(one), lead(other)) {
        (Some(a), Some(b)) if a == b => 30.0,
        // An instant answers as a sorcery does, a little better.
        (Some(2 | 3), Some(2 | 3)) => 20.0,
        (None, None) => 30.0,
        _ => 0.0,
    }
}

fn cost_alike(one: &PoolCard, other: &PoolCard) -> f32 {
    match one.cmc.abs_diff(other.cmc) {
        0 => 20.0,
        1 => 12.0,
        2 => 4.0,
        more => -5.0 * more.min(8) as f32,
    }
}

/// The subtypes on a card's type line, in whatever language it is in: both
/// cards' lines are in the same one.
fn subtypes(card: &PoolCard) -> HashSet<&str> {
    card.type_line
        .split_once('\u{2014}')
        .or_else(|| card.type_line.split_once(" - "))
        .map_or_default(|(_, after)| after.split_whitespace().collect())
}

/// How close a card comes by what is on its frame, which is cheap to say.
fn frame_alike(old: &PoolCard, kin: &HashSet<&str>, card: &PoolCard) -> f32 {
    let mut score = kinds_alike(old, card) + cost_alike(old, card);
    if card.colors == old.colors {
        score += 8.0;
    }
    score += 4.0 * subtypes(card).intersection(kin).take(3).count() as f32;
    if old.stats.is_some() && old.stats == card.stats {
        score += 5.0;
    }
    score
}

/// How close each of `close` comes to `old`, with the reasons worth a word. A
/// word weighs by how few of them carry it.
fn likeness(old: &PoolCard, pool: &[PoolCard], close: &[(usize, Words)]) -> Vec<(f32, Offered)> {
    let mine = Words::of_card(old);
    let mut seen: HashMap<u64, u32> = HashMap::new();
    for (_, words) in close {
        for term in &words.terms {
            *seen.entry(*term).or_default() += 1;
        }
    }
    let all = close.len() as f32;
    let weigh = |term: &u64| (1.0 + all / seen.get(term).map_or(1.0, |n| *n as f32)).ln();
    let whole = |words: &Words| words.terms.iter().map(weigh).sum::<f32>();
    let weight = whole(&mine);
    let kin = subtypes(old);
    close
        .iter()
        .map(|(at, words)| {
            let card = &pool[*at];
            let shared: f32 = words
                .terms
                .iter()
                .filter(|term| mine.terms.binary_search(term).is_ok())
                .map(weigh)
                .sum();
            let scale = (weight * whole(words)).sqrt();
            let words_alike = if scale > 0.0 { shared / scale } else { 0.0 };
            let role = words
                .roles
                .iter()
                .copied()
                .find(|role| mine.roles.contains(role));
            let kind = kinds_alike(old, card);
            let mut score = frame_alike(old, &kin, card) + 45.0 * words_alike;
            if role.is_some() {
                score += 16.0;
            }
            let mut why: Vec<Reason> = role.map(Reason::Role).into_iter().collect();
            if words_alike >= ALIKE {
                why.push(Reason::Words);
            }
            let costs = !old.is("Land") && card.cmc == old.cmc;
            match (kind >= 30.0, costs) {
                (true, true) => why.push(Reason::Frame),
                (true, false) => why.push(Reason::Kind),
                (false, true) => why.push(Reason::Cost),
                (false, false) => {}
            }
            (score, Offered { slot: *at, why })
        })
        .collect()
}

impl DeckBuilder {
    /// The open replacement.
    #[must_use]
    pub const fn replacing(&self) -> Option<&Replacing> {
        self.replacing.as_ref()
    }

    /// Opens the replacement on a card of the deck. Does nothing for a card
    /// the deck does not hold, and in a deck built from a closed set of
    /// cards, which has nowhere to take another from.
    pub fn replace_open(&mut self, slot: usize) -> bool {
        if self.limited().is_some() || self.copies_everywhere(slot) == 0 {
            return false;
        }
        self.replacing = Some(Replacing {
            slot,
            revision: self.replacing.as_ref().map_or(0, |r| r.revision + 1),
            ..Replacing::default()
        });
        self.find_replacements();
        true
    }

    /// Puts the replacement away.
    pub fn replace_close(&mut self) {
        self.replacing = None;
    }

    /// Copies of a card in the main deck and the sideboard together.
    #[must_use]
    pub fn copies_everywhere(&self, slot: usize) -> u32 {
        self.main
            .iter()
            .chain(&self.side)
            .filter(|entry| entry.slot == slot)
            .map(|entry| u32::from(entry.count))
            .sum()
    }

    /// Trades every copy of the card being replaced for `new`, in one edit,
    /// and goes on to the next card no game takes, if the deck holds one.
    /// Answers how many copies were traded; `None` changed nothing.
    pub fn replace_with(&mut self, new: usize) -> Option<u32> {
        let old = self.replacing.as_ref()?.slot;
        if !self.takes_instead(old, new) {
            return None;
        }
        let copies = self.copies_everywhere(old);
        for zone in [Zone::Main, Zone::Side] {
            let rows = match zone {
                Zone::Main => &mut self.main,
                Zone::Side => &mut self.side,
            };
            let moved: u16 = rows
                .iter()
                .filter(|entry| entry.slot == old)
                .fold(0, |sum, entry| sum.saturating_add(entry.count));
            if moved == 0 {
                continue;
            }
            rows.retain(|entry| entry.slot != old);
            match rows
                .iter_mut()
                .find(|entry| entry.slot == new && entry.print == PrintChoice::default())
            {
                Some(row) => row.count = row.count.saturating_add(moved),
                None => rows.push(Entry {
                    slot: new,
                    count: moved,
                    print: PrintChoice::default(),
                    note: None,
                }),
            }
            self.sort_zone(zone);
        }
        let leads = self.pool[new].commander;
        if let Some(at) = self.commanders.iter().position(|slot| *slot == old) {
            if leads {
                self.commanders[at] = new;
            } else {
                self.commanders.remove(at);
            }
        }
        self.last_added.retain(|slot| *slot != old && *slot != new);
        self.last_added.insert(0, new);
        self.touch();
        self.refilter();
        match self.waiting_slots().first() {
            Some(&next) => {
                self.replace_open(next);
            }
            None => self.replace_close(),
        }
        Some(copies)
    }

    /// Whether `new` can stand where every copy of `old` stands now.
    #[must_use]
    pub fn takes_instead(&self, old: usize, new: usize) -> bool {
        let Some(card) = self.card(new) else {
            return false;
        };
        let copies = self.copies_everywhere(old) + self.copies_everywhere(new);
        old != new && card.plays() && self.within_copy_limit(new, copies as usize)
    }

    /// Makes the list again: what was typed, or the closest cards.
    pub(super) fn find_replacements(&mut self) {
        let Some(slot) = self.replacing.as_ref().map(|open| open.slot) else {
            return;
        };
        let Some(old) = self.card(slot) else {
            self.replacing = None;
            return;
        };
        let searching = self.replacing.as_ref().is_some_and(Replacing::searching);
        let query = self
            .replacing
            .as_ref()
            .map_or_default(|open| open.search.parsed());
        let leads = self.is_commander(slot);
        let colours = self.colours_without(slot);
        let land = old.is("Land");
        // First what the deck's format and colours take, which is cheap to
        // say, then the words of what is left.
        let kin = subtypes(old);
        let mut close: Vec<(f32, usize)> = Vec::new();
        let mut others: Vec<usize> = Vec::new();
        for (at, card) in self.pool.iter().enumerate() {
            if !self.takes_instead(slot, at)
                || (searching
                    && !crate::cardsearch::pool_card_matches(&query, card, self.surface()))
            {
                continue;
            }
            let in_colours = if leads {
                card.commander && colours.chars().all(|c| card.identity.contains(c))
            } else {
                card.identity.chars().all(|c| colours.contains(c))
            };
            let fits = in_colours && card.is("Land") == land && self.may_replace(at);
            if fits {
                close.push((frame_alike(old, &kin, card), at));
            } else if searching {
                others.push(at);
            }
        }
        if close.len() > READ {
            close.select_nth_unstable_by(READ, |(a, one), (b, other)| {
                b.total_cmp(a).then(one.cmp(other))
            });
            close.truncate(READ);
        }
        let close: Vec<(usize, Words)> = close
            .into_iter()
            .map(|(_, at)| (at, Words::of_card(&self.pool[at])))
            .collect();
        let mut ranked = likeness(old, &self.pool, &close);
        ranked.sort_by(|(a, one), (b, other)| {
            b.total_cmp(a)
                .then_with(|| self.keys[one.slot].cmp(&self.keys[other.slot]))
                .then_with(|| one.slot.cmp(&other.slot))
        });
        let offers: Vec<Offered> = ranked
            .into_iter()
            .map(|(_, offer)| offer)
            .chain(others.into_iter().map(|slot| Offered {
                slot,
                why: Vec::new(),
            }))
            .take(OFFERED)
            .collect();
        if let Some(open) = self.replacing.as_mut() {
            open.offers = offers;
            open.revision += 1;
        }
    }

    /// The colours the deck is played in: its commanders', or for a deck
    /// without any, its cards'. Of a deck whose commander is being replaced,
    /// what the rest of it asks of the next one.
    fn colours_without(&self, slot: usize) -> String {
        let leads = self.is_commander(slot);
        let mut out = String::new();
        let mut take = |slot: usize| {
            for letter in self.card(slot).map_or("", |card| &card.identity).chars() {
                if !out.contains(letter) {
                    out.push(letter);
                }
            }
        };
        if !leads && !self.commanders().is_empty() {
            self.commanders().iter().copied().for_each(&mut take);
        } else {
            self.entries(Zone::Main)
                .iter()
                .map(|entry| entry.slot)
                .filter(|held| !leads || *held != slot)
                .for_each(&mut take);
        }
        out
    }
}

#[cfg(test)]
mod tests;
