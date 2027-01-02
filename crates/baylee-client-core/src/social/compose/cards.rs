//! Name ranking is specific to chat. Field tests are the builder's, including
//! the rule that a set and rarity must refer to the same printing.
use super::{Body, BodyPrint, CardIndex, Composer, Kind, RefPrint, SuggestItem};
use crate::bugreport::refs::PlayerRef;
use crate::{
    PoolCard,
    bugreport::refs::CardRef,
    cardquery::{self, Key, PoolFacts, Query, Surface, Term, Value},
    cardsearch,
    prose::sort_key,
};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub(super) struct Edition {
    set: String,
    print: RefPrint,
}

fn printing(card: &CardRef) -> Option<BodyPrint> {
    card.print
        .as_ref()
        .map(|p| BodyPrint {
            scryfall_id: p.scryfall_id.clone(),
            lang: p.lang.clone(),
        })
        .filter(BodyPrint::valid)
}

impl Composer {
    /// Reopen on a complete bracketed link, preserving its original range.
    pub fn exchange(&mut self, byte: usize) -> bool {
        let text = self.text();
        let Some(span) = crate::bugreport::refs::parse(text, &self.candidates, &self.picked)
            .into_iter()
            .find(|s| {
                s.at.contains(&byte) && matches!(s.target, crate::bugreport::refs::Target::Card(_))
            })
        else {
            return false;
        };
        self.dismiss();
        self.buffer.place(span.at.end, Some(span.at.start));
        self.browse(Kind::Card, Vec::new());
        true
    }

    /// A snapshot leaves unrelated draft text alone. Remove an inline trigger
    /// only after the send action has a valid target.
    pub fn picture(&mut self, row: usize) -> Option<Body> {
        let s = self.suggest.as_ref()?;
        let SuggestItem::Card(i) = s.items.get(row)? else {
            return None;
        };
        let card = self.candidates.cards.get(*i)?;
        let index = card.card.get();
        let attachment = crate::social::Attachment::Card {
            card: index,
            print: printing(card),
        };
        if !attachment.valid() {
            return None;
        }
        let body = Body {
            text: format!("[{}]", card.name),
            attachment: Some(attachment),
            ..Body::default()
        };
        if s.inline {
            self.buffer.place(s.at.end, Some(s.at.start));
            self.buffer.replace_selection("");
        }
        self.nearby.remember(index);
        self.dismiss();
        Some(body)
    }

    /// The newest set, or the chosen printing after cycling.
    pub fn edition(&self, slot: usize) -> Option<(&str, usize)> {
        let card = self.candidates.cards.get(slot)?;
        let prints = self.editions.get(&card.card.get())?;
        Some((prints.first().map_or("", |p| p.set.as_str()), prints.len()))
    }

    /// Catalogue answers belong to a registry id. A delayed answer cannot
    /// change the selection, the draft or another card's printing.
    pub fn editions(&mut self, id: u32, rows: &[crate::deckbuilder::Printing]) {
        let Some(slot) = self.catalog.slots.get(&id) else {
            return;
        };
        let Some(card) = self.pool_card(*slot) else {
            return;
        };
        let mut rows: Vec<_> = rows
            .iter()
            .filter(|p| {
                (p.oracle_id.is_empty()
                    || card.oracle_id.is_empty()
                    || p.oracle_id == card.oracle_id)
                    && baylee_protocol::social::valid_uuid(&p.scryfall_id)
                    && (2..=4).contains(&p.lang.len())
                    && p.lang.bytes().all(|b| b.is_ascii_lowercase())
                    && p.set.len() <= 10
                    && p.set.bytes().all(|b| b.is_ascii_alphanumeric())
            })
            .collect();
        rows.sort_by_key(|p| std::cmp::Reverse(&p.released_at));
        let prints = rows
            .into_iter()
            .map(|p| Edition {
                set: p.set.to_ascii_uppercase(),
                print: RefPrint {
                    scryfall_id: p.scryfall_id.clone(),
                    lang: p.lang.clone(),
                    finish: "normal".to_owned(),
                },
            })
            .collect();
        self.editions.insert(id, prints);
    }

    /// Move to the next printing, wrapping at the oldest.
    pub fn cycle_print(&mut self, slot: usize) {
        let Some(card) = self.candidates.cards.get_mut(slot) else {
            return;
        };
        let Some(prints) = self
            .editions
            .get_mut(&card.card.get())
            .filter(|p| !p.is_empty())
        else {
            return;
        };
        if card.print.as_ref() == Some(&prints[0].print) {
            prints.rotate_left(1);
        }
        card.print = Some(prints[0].print.clone());
    }

    pub(crate) fn set_players(&mut self, players: Vec<PlayerRef>) {
        self.candidates.players = players;
        if self
            .suggest
            .as_ref()
            .is_some_and(|s| s.kind == Kind::Player)
        {
            self.refresh();
        }
    }

    pub(crate) fn set_cards(&mut self, cards: Vec<CardRef>) {
        self.catalog = Arc::new(Catalog::new(&cards, Vec::new(), None));
        self.candidates.cards = cards;
        self.refresh();
    }

    /// Keep a searchable copy of the builder pool independent of its open list.
    pub fn set_pool(&mut self, rows: Vec<PoolCard>, facts: Option<Arc<PoolFacts>>) {
        self.editions.clear();
        let cards: Vec<_> = rows
            .iter()
            .map(|r| CardRef {
                name: r.name.clone(),
                english: r.english_name.clone(),
                card: CardIndex::new(r.index),
                face: 0,
                art: None,
                print: (!r.scryfall_id.is_empty()).then(|| RefPrint {
                    scryfall_id: r.scryfall_id.clone(),
                    lang: "en".to_owned(),
                    finish: "normal".to_owned(),
                }),
                object: None,
                zone: None,
                owner: None,
                kind: Some(r.type_line.clone()),
            })
            .collect();
        self.catalog = Arc::new(Catalog::new(&cards, rows, facts));
        self.candidates.cards = cards;
        self.refresh();
    }

    /// The matching pool record, if the registry supplied one.
    pub fn pool_card(&self, slot: usize) -> Option<&PoolCard> {
        self.catalog.card(slot)
    }

    /// Starting row and size of each empty-query strip.
    pub fn nearby_counts(&self) -> [usize; 3] {
        self.nearby.groups().map(|g| {
            g.iter()
                .filter(|id| self.catalog.slots.contains_key(id))
                .take(RECENT)
                .count()
        })
    }

    /// Suggestions before the player enters a query.
    pub const fn nearby(&self) -> &Nearby {
        &self.nearby
    }

    /// Only changes to the visible table and the player's own lists affect ranking.
    pub fn set_nearby(&mut self, nearby: Nearby) {
        if nearby != self.nearby {
            self.nearby = nearby;
            if self.suggest.as_ref().is_some_and(|s| s.kind == Kind::Card) {
                self.refresh();
            }
        }
    }
}

/// Recent links stay on this device.
pub const RECENT: usize = 24;
const RESULTS: usize = 64;

/// The optional sources for a card before the first letter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Nearby {
    /// Face-up references the player's own view offers.
    pub table: Vec<u32>,
    /// Cards this player linked here, newest first.
    pub recent: Vec<u32>,
    /// The last list the player used.
    pub deck: Vec<u32>,
}

impl Nearby {
    /// Move the linked card to the front, without duplicates.
    pub fn remember(&mut self, id: u32) {
        self.recent.retain(|i| *i != id);
        self.recent.insert(0, id);
        self.recent.truncate(RECENT);
    }

    /// The three rows, in reading order.
    pub fn groups(&self) -> [&[u32]; 3] {
        [&self.table, &self.recent, &self.deck]
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Catalog {
    rows: Vec<PoolCard>,
    facts: Option<Arc<PoolFacts>>,
    names: Vec<Name>,
    slots: std::collections::BTreeMap<u32, usize>,
    shortest: Vec<usize>,
}

#[derive(Clone, Debug)]
struct Name {
    folded: String,
    letters: u64,
    lengths: u128,
    slot: usize,
}

fn length_bit(text: &str) -> u128 {
    1 << text.chars().count().min(127)
}

fn fold(text: &str) -> String {
    let mut lower = sort_key(text);
    lower.retain(|ch| {
        !matches!(
            ch,
            '\'' | '’' | '‘' | 'ʼ' | '-' | '‐' | '‑' | '\u{300}'..='\u{36f}'
        )
    });
    lower
}

// Every missing distinct byte costs at least one edit for ASCII. Unicode
// takes the scalar path without this shortcut.
fn letters(text: &str) -> u64 {
    text.bytes().fold(0, |mask, b| mask | (1 << (b % 64)))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Rank {
    Exact,
    Start,
    Word,
    Part,
    Near,
}

struct Needle {
    words: Vec<String>,
    joined: String,
    edits: u32,
    letters: u64,
    lengths: u128,
}

impl Needle {
    fn new(words: Vec<String>) -> Self {
        let joined = words.join(" ");
        let edits = match joined.chars().count() {
            0..=3 => 0,
            4..=7 => 1,
            _ => 2,
        };
        let length = length_bit(&joined);
        let lengths = match edits {
            0 => 0,
            1 => length | (length << 1) | (length >> 1),
            _ => length | (length << 1) | (length >> 1) | (length << 2) | (length >> 2),
        };
        Self {
            letters: words.iter().fold(0, |mask, w| mask | letters(w)),
            words,
            joined,
            edits,
            lengths,
        }
    }

    fn rank(&self, name: &Name) -> Option<Rank> {
        let text = name.folded.as_str();
        if self.joined.is_empty() || text == self.joined {
            return Some(Rank::Exact);
        }
        if text.starts_with(&self.joined) {
            return Some(Rank::Start);
        }
        let missing = (self.letters & !name.letters).count_ones();
        if missing == 0 {
            let mut word = true;
            let mut found = true;
            for part in &self.words {
                let mut hits = text.match_indices(part);
                let Some((at, _)) = hits.next() else {
                    found = false;
                    break;
                };
                let boundary = |at| {
                    at == 0
                        || text[..at]
                            .chars()
                            .next_back()
                            .is_some_and(|c| !c.is_alphanumeric())
                };
                word &= boundary(at) || hits.any(|(i, _)| boundary(i));
            }
            if found {
                return Some(if word { Rank::Word } else { Rank::Part });
            }
        }
        if self.lengths & name.lengths == 0 || self.joined.is_ascii() && missing > self.edits {
            return None;
        }
        if close(text, &self.joined, self.edits)
            || text
                .split_whitespace()
                .any(|part| close(part, &self.joined, self.edits))
        {
            return Some(Rank::Near);
        }
        None
    }
}

// Bounded Levenshtein distance. Recurse only at a mismatch, at most twice.
// Counting letters rather than bytes keeps a single non-Latin typo one edit.
fn close(mut a: &str, mut b: &str, edits: u32) -> bool {
    if edits == 0 {
        return a == b;
    }
    if a.is_ascii()
        && b.is_ascii()
        && a.len().abs_diff(b.len()) > usize::try_from(edits).unwrap_or_default()
    {
        return false;
    }
    loop {
        let (Some(x), Some(y)) = (a.chars().next(), b.chars().next()) else {
            return a.chars().chain(b.chars()).take(3).count()
                <= usize::try_from(edits).unwrap_or_default();
        };
        let left = &a[x.len_utf8()..];
        let right = &b[y.len_utf8()..];
        if x != y {
            return close(left, right, edits - 1)
                || close(left, b, edits - 1)
                || close(a, right, edits - 1);
        }
        a = left;
        b = right;
    }
}

fn split(query: Query, words: &mut Vec<String>) -> Query {
    match query {
        Query::Term(Term {
            key: Key::Loose,
            value: Value::Word(word),
            ..
        }) => {
            words.extend(word.split_whitespace().map(fold).filter(|s| !s.is_empty()));
            Query::Anything
        }
        Query::All(terms) => cardquery::all_of(
            terms
                .into_iter()
                .map(|t| split(t, words))
                .filter(|q| !q.is_anything())
                .collect(),
        ),
        other => other,
    }
}

impl Catalog {
    pub(super) fn new(
        cards: &[CardRef],
        rows: Vec<PoolCard>,
        facts: Option<Arc<PoolFacts>>,
    ) -> Self {
        let mut names = Vec::with_capacity(cards.len());
        let mut lengths = vec![usize::MAX; cards.len()];
        let mut slots = std::collections::BTreeMap::new();
        for (i, c) in cards.iter().enumerate() {
            slots.entry(c.card.get()).or_insert(i);
            let start = names.len();
            let extra = rows.get(i).into_iter().flat_map(|r| &r.alt_names);
            for name in [&c.name, &c.english].into_iter().chain(extra) {
                if name.is_empty() {
                    continue;
                }
                let folded = fold(name);
                lengths[i] = lengths[i].min(folded.len());
                if names[start..].iter().any(|n: &Name| n.folded == folded) {
                    continue;
                }
                names.push(Name {
                    letters: letters(&folded),
                    lengths: folded
                        .split_whitespace()
                        .fold(length_bit(&folded), |lens, w| lens | length_bit(w)),
                    folded,
                    slot: i,
                });
            }
        }
        let mut shortest: Vec<_> = (0..cards.len()).collect();
        shortest.sort_unstable_by_key(|i| (lengths[*i], *i));
        Self {
            rows,
            facts,
            names,
            slots,
            shortest,
        }
    }

    pub(super) fn card(&self, slot: usize) -> Option<&PoolCard> {
        self.rows.get(slot)
    }

    pub(super) fn find(&self, text: &str, near: &Nearby) -> Vec<usize> {
        if text.trim().is_empty() {
            let mut slots = Vec::new();
            for group in near.groups() {
                slots.extend(
                    group
                        .iter()
                        .filter_map(|id| self.slots.get(id).copied())
                        .take(RECENT),
                );
            }
            return slots;
        }
        let mut words = Vec::new();
        let filter = split(cardquery::parse(text), &mut words);
        let needle = Needle::new(words);
        let surface = Surface::POOL.with_pool_facts(self.facts.as_deref());
        let mut preferred = vec![3_u8; self.slots.len().max(self.rows.len())];
        for (level, group) in [0_u8, 1, 2].into_iter().zip(near.groups()) {
            for id in group {
                if let Some(v) = self.slots.get(id).and_then(|i| preferred.get_mut(*i)) {
                    *v = (*v).min(level);
                }
            }
        }
        // Of two cards that fit the words as well, the one that plays is first.
        let waits = |slot: usize| self.rows.get(slot).is_some_and(|r| !r.plays());
        let mut best: Vec<(Rank, bool, u8, usize, usize)> = Vec::new();
        // With only library fields all names have the same rank. Walk the
        // preordered bands and stop at the result limit. Evaluate each card
        // once even when the catalogue has several spellings for it.
        if needle.words.is_empty() {
            return [false, true]
                .into_iter()
                .flat_map(|late| (0_u8..=3).map(move |level| (late, level)))
                .flat_map(|(late, level)| {
                    self.shortest.iter().copied().filter({
                        let priorities = &preferred;
                        move |slot| {
                            priorities.get(*slot).copied().unwrap_or(3) == level
                                && waits(*slot) == late
                        }
                    })
                })
                .filter(|slot| {
                    filter.is_anything()
                        || self
                            .rows
                            .get(*slot)
                            .is_some_and(|r| cardsearch::pool_card_matches(&filter, r, surface))
                })
                .take(RESULTS)
                .collect();
        }
        for name in &self.names {
            let Some(rank) = needle.rank(name) else {
                continue;
            };
            let slot = name.slot;
            if !filter.is_anything()
                && !self
                    .rows
                    .get(slot)
                    .is_some_and(|r| cardsearch::pool_card_matches(&filter, r, surface))
            {
                continue;
            }
            let key = (
                rank,
                waits(slot),
                preferred.get(slot).copied().unwrap_or(3),
                name.folded.len(),
                slot,
            );
            if let Some(previous) = best.last_mut().filter(|k| k.4 == slot) {
                *previous = (*previous).min(key);
            } else {
                best.push(key);
            }
        }
        if best.len() > RESULTS {
            best.select_nth_unstable(RESULTS);
            best.truncate(RESULTS);
        }
        best.sort_unstable();
        best.into_iter().map(|r| r.4).collect()
    }
}
