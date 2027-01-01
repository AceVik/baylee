//! A visit owns its undo stack. Neither the save queue nor the pool,
//! the deck id, the caret or the active query belong to an edit.
use super::{DeckBuilder, Entry};
use crate::deckbuilder::{Held, legality::ChosenList};

#[derive(Clone, Debug, PartialEq, Eq)]
struct Composition {
    main: Vec<Entry>,
    side: Vec<Entry>,
    commanders: Vec<usize>,
    format: String,
    list: Option<ChosenList>,
    missing: Vec<String>,
    pending: Vec<Held>,
    pending_commander: Vec<String>,
    stale: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Snapshot {
    cards: Composition,
    name: String,
    recent: Vec<usize>,
}

impl Snapshot {
    fn same_cards(&self, deck: &DeckBuilder) -> bool {
        self.cards.main == deck.main
            && self.cards.side == deck.side
            && self.cards.commanders == deck.commanders
            && self.cards.format == deck.format
            && self.cards.list == deck.list
            && self.cards.missing == deck.missing
            && self.cards.pending == deck.pending
            && self.cards.pending_commander == deck.pending_commander
            && self.cards.stale == deck.stale_commander
    }

    fn read(deck: &DeckBuilder) -> Self {
        Self {
            cards: Composition {
                main: deck.main.clone(),
                side: deck.side.clone(),
                commanders: deck.commanders.clone(),
                format: deck.format.clone(),
                list: deck.list.clone(),
                missing: deck.missing.clone(),
                pending: deck.pending.clone(),
                pending_commander: deck.pending_commander.clone(),
                stale: deck.stale_commander.clone(),
            },
            name: deck.name().to_owned(),
            recent: deck.last_added.clone(),
        }
    }

    fn apply(&self, deck: &mut DeckBuilder) {
        deck.main.clone_from(&self.cards.main);
        deck.side.clone_from(&self.cards.side);
        deck.commanders.clone_from(&self.cards.commanders);
        deck.format.clone_from(&self.cards.format);
        deck.list.clone_from(&self.cards.list);
        deck.missing.clone_from(&self.cards.missing);
        deck.pending.clone_from(&self.cards.pending);
        deck.pending_commander
            .clone_from(&self.cards.pending_commander);
        deck.stale_commander.clone_from(&self.cards.stale);
        deck.last_added.clone_from(&self.recent);
        deck.name = crate::textbuf::TextBuffer::new(&self.name);
        deck.touch();
    }
}

/// Up to 64 edits on either side of the cursor in one visit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    versions: std::collections::VecDeque<Snapshot>,
    at: usize,
    visit: u64,
    loaded: bool,
    typing: bool,
}

impl History {
    /// Record one completed interaction. A move, a batch or a picker change
    /// can make several writes. The player undoes them together.
    pub fn observe(&mut self, deck: &DeckBuilder) {
        if self.visit != deck.visit() || self.loaded != deck.loaded() {
            *self = Self {
                visit: deck.visit(),
                loaded: deck.loaded(),
                ..Self::default()
            };
        }
        if let Some(current) = self.versions.get(self.at) {
            let same = current.same_cards(deck);
            if same && current.name == deck.name() {
                self.typing &= deck.naming;
                return;
            }
            let coalesce = same && self.typing && deck.naming;
            self.versions.truncate(self.at + usize::from(!coalesce));
        }
        self.typing = deck.naming;
        self.versions.push_back(Snapshot::read(deck));
        if self.versions.len() > 65 {
            self.versions.pop_front();
        }
        self.at = self.versions.len() - 1;
    }

    fn target(&self, redo: bool) -> Option<usize> {
        if redo {
            (self.at + 1 < self.versions.len()).then_some(self.at + 1)
        } else {
            self.at.checked_sub(1)
        }
    }

    /// The affected card and count, or the changed name or format, for a hint.
    #[must_use]
    pub fn hint(&self, deck: &DeckBuilder, redo: bool) -> Option<String> {
        let target = &self.versions[self.target(redo)?];
        let current = &self.versions[self.at];
        if target.name != current.name {
            return Some(target.name.clone());
        }
        for (from, to) in [
            (&current.cards.main, &target.cards.main),
            (&current.cards.side, &target.cards.side),
        ] {
            let common = from.iter().zip(to).take_while(|(a, b)| a == b).count();
            if let Some(row) = if to.len() > from.len() {
                to.get(common)
            } else {
                from.get(common)
            } {
                let count = |entries: &[Entry]| {
                    entries
                        .iter()
                        .find(|r| r.slot == row.slot && r.print == row.print)
                        .map_or(0, |r| r.count)
                };
                let name = &deck.card(row.slot)?.name;
                return Some(format!("{name}  {} → {}", count(from), count(to)));
            }
        }
        if let Some(slot) = target
            .cards
            .commanders
            .first()
            .or(current.cards.commanders.first())
        {
            return Some(deck.card(*slot)?.name.clone());
        }
        Some(target.cards.format.clone())
    }

    /// Apply the previous or next edit, marking it for ordinary autosave.
    pub fn step(&mut self, deck: &mut DeckBuilder, redo: bool) -> bool {
        self.observe(deck);
        let Some(next) = self.target(redo) else {
            return false;
        };
        self.at = next;
        self.versions[next].apply(deck);
        self.typing = false;
        true
    }
}
