//! Hero-owned learning and per-deck encounter loadouts. The client sends
//! one intent. The realm checks it against the current level and starter
//! and validates any selected cards against the saved lists before commit.

mod catalogue;
mod effects;
mod runes;
mod storage;
#[cfg(test)]
mod tests;

use super::MAX_LEVEL;
use crate::decks::expedition as ex;
use crate::{Character, Opening, People, decks};
pub use catalogue::{Talent, Tree};
pub use effects::TalentEffects;
pub use runes::Rune;
use serde::{Deserialize, Serialize};

/// Characters start with their own tradition and may adopt another at this level.
pub const TRADITION_LEVEL: u8 = 15;

/// Masteries are shared by all three decks.
pub const MASTERY_LIMIT: u8 = 2;

/// Number of distinct runes that may be active on one deck.
pub const fn rune_capacity(level: u8) -> u8 {
    match level {
        0..=7 => 0,
        8..=19 => 1,
        20..=34 => 2,
        _ => 3,
    }
}

/// One point for each level gained after creation.
pub fn talent_budget(level: u8) -> u8 {
    level.min(MAX_LEVEL).saturating_sub(1)
}

/// Each deck independently has this much space for opening effects.
pub const fn focus_capacity(level: u8) -> u8 {
    match level {
        0..=4 => 0,
        5..=9 => 1,
        10..=19 => 2,
        20..=29 => 3,
        30..=39 => 4,
        40..=49 => 5,
        _ => 6,
    }
}

/// Intent only. Ranks, costs, level and the current deck are server-owned.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum TalentEdit {
    /// Learn the next rank of a node.
    Learn(Talent),
    /// Equip an opening effect or remove it from this deck.
    Toggle(Talent),
    /// Adopt exactly one unlocked tradition.
    Tradition(People),
    /// Refund learned ranks and clear all three loadouts.
    Reset,
    /// Equip a guaranteed card, addressed by the Adventure catalogue index.
    Signature(u8),
    /// Equip a starting permanent, addressed by the Adventure catalogue index.
    Permanent(u8),
    /// Set or clear one unlocked socket in the selected deck.
    Socket(Tree, Option<Rune>),
    /// Return one point without resetting any other node or loadout.
    Refund(Talent),
}

// Previous saves required the last six rank bytes and all bits above the
// opening flags to be zero. Their exact encoding remains valid (see storage).
const SLOTS: usize = 32;
const RUNE_SHIFT: u32 = 14;

/// Hero progress. Selection and rank buffers are fixed size on every wire.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Talents {
    ranks: [u8; SLOTS],
    decks: [Loadout; decks::STARTERS.len()],
    tradition: Option<People>,
}

/// A selected card is its own activation flag and can never disagree with a
/// separate bit. `equipped` stores non-card opening effects and six runes.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Loadout {
    equipped: u32,
    signature: Option<u8>,
    permanent: Option<u8>,
}

impl Loadout {
    fn contains(self, node: Talent) -> bool {
        match node {
            Talent::Signature => self.signature.is_some(),
            Talent::Bond => self.permanent.is_some(),
            _ => self.equipped & node.bit() != 0,
        }
    }

    fn toggle(&mut self, node: Talent) {
        match node {
            Talent::Signature => self.signature = None,
            Talent::Bond => self.permanent = None,
            _ => self.equipped ^= node.bit(),
        }
    }

    fn selected(self) -> Option<u8> {
        self.signature.or(self.permanent)
    }
}

impl Talents {
    /// Points spent by the entire hero.
    pub fn spent(&self) -> u8 {
        Talent::ALL
            .into_iter()
            .map(|node| self.rank(node))
            .fold(0, u8::saturating_add)
    }

    /// Masteries already learned across all schools.
    pub fn mastery_count(&self) -> u8 {
        Tree::ALL
            .into_iter()
            .map(|tree| self.rank(tree.mastery()))
            .fold(0, u8::saturating_add)
    }

    /// The rune in this school's socket for one deck.
    pub fn rune(&self, tree: Tree, starter: u8) -> Option<Rune> {
        self.decks.get(usize::from(starter))?.rune(tree)
    }

    /// Number of occupied sockets for this deck.
    pub fn rune_count(&self, starter: u8) -> u8 {
        Tree::ALL
            .into_iter()
            .map(|tree| u8::from(self.rune(tree, starter).is_some()))
            .sum()
    }

    /// The selected tradition or the hero's own when no other one is active.
    pub fn tradition(&self, people: People) -> People {
        self.tradition.unwrap_or(people)
    }

    /// A socket is active only while this deck has a rune in it.
    pub fn active(&self, node: Talent, starter: u8) -> bool {
        let Some(deck) = self.decks.get(usize::from(starter)) else {
            return false;
        };
        self.rank(node) != 0
            && if node.is_socket() {
                deck.rune(node.tree()).is_some()
            } else {
                node.focus_cost() == 0 || deck.contains(node)
            }
    }

    fn focus_at(&self, node: Talent, rank: u8) -> u8 {
        let base = node.focus_cost().saturating_mul(rank);
        if base > 1
            && Tree::ALL.into_iter().any(|tree| {
                let mastery = tree.mastery();
                mastery.discounts() == Some(node) && self.rank(mastery) != 0
            })
        {
            base - 1
        } else {
            base
        }
    }

    /// Focus cost of the learned rank, or the first rank for a preview.
    pub fn cost(&self, node: Talent) -> u8 {
        self.focus_at(node, self.rank(node).max(1))
    }

    /// Total focus for the next rank, including a learned mastery discount.
    pub fn next_cost(&self, node: Talent) -> u8 {
        self.focus_at(node, self.rank(node).saturating_add(1).min(node.max_rank()))
    }

    /// Earliest level for the next rank, assuming an otherwise empty deck.
    /// An upgrade also has to fit all slots currently using the ability.
    pub fn next_level(&self, node: Talent) -> u8 {
        let cost = self.next_cost(node);
        (node.level()..=MAX_LEVEL)
            .find(|&level| cost <= focus_capacity(level))
            .unwrap_or(MAX_LEVEL)
    }

    /// Total focus spent by one loadout.
    pub fn focused(&self, starter: u8) -> u8 {
        let Some(&deck) = self.decks.get(usize::from(starter)) else {
            return 0;
        };
        Talent::ALL[..RUNE_SHIFT as usize]
            .iter()
            .copied()
            .filter(|&node| deck.contains(node))
            .map(|node| self.cost(node))
            .fold(0, u8::saturating_add)
    }

    /// Resolve a checked loadout when freezing a new encounter.
    pub fn opening(&self, starter: u8) -> Opening {
        let Some(&deck) = self.decks.get(usize::from(starter)) else {
            return Opening::default();
        };
        Opening {
            extra_card: deck.contains(Talent::ExpandedMind),
            extra_hand: deck.contains(Talent::Preparation),
            free_mulligan: deck.contains(Talent::SecondChance),
            scry: if deck.contains(Talent::Foresight) {
                self.rank(Talent::Foresight)
            } else {
                0
            },
            companion: deck.contains(Talent::Companion),
            treasure: deck.contains(Talent::Treasure),
            food: deck.contains(Talent::Provisions),
            signature: deck.signature,
            permanent: deck.permanent,
        }
    }

    /// Check all ranks, including inactive nodes, and every loadout. Card
    /// membership in the saved lists is checked by [`Self::valid_decks`].
    pub fn valid(&self, level: u8, people: People) -> bool {
        let capacity = focus_capacity(level);
        if !(1..=MAX_LEVEL).contains(&level)
            || !People::PLAYABLE.contains(&people)
            || self.mastery_count() > MASTERY_LIMIT
            || self.tradition.is_some_and(|choice| {
                level < TRADITION_LEVEL || choice == people || !People::PLAYABLE.contains(&choice)
            })
        {
            return false;
        }
        let mut remaining = talent_budget(level);
        let mut equippable = 0;
        for node in Talent::ALL {
            let rank = self.rank(node);
            if rank == 0 {
                continue;
            }
            if rank > node.max_rank()
                || rank > remaining
                || node.level() > level
                || self.cost(node) > capacity
                || node
                    .prerequisite()
                    .is_some_and(|parent| self.rank(parent) == 0)
                || node
                    .second_parent()
                    .is_some_and(|parent| self.rank(parent) == 0)
            {
                return false;
            }
            remaining -= rank;
            if node.focus_cost() != 0 && !matches!(node, Talent::Signature | Talent::Bond) {
                equippable |= node.bit();
            }
        }
        self.decks.iter().enumerate().all(|(slot, deck)| {
            deck.opening_bits() & !equippable == 0
                && deck.valid_runes(self, level)
                && (deck.signature.is_none() || self.rank(Talent::Signature) > 0)
                && (deck.permanent.is_none() || self.rank(Talent::Bond) > 0)
                && self.focused(slot as u8) <= capacity
                && self.opening(slot as u8).valid()
        })
    }

    /// Apply a single change atomically, including cross-slot checks when
    /// increasing the rank of an equipped talent. A card edit still requires
    /// [`Self::valid_decks`] against the server's own copy of this character.
    pub fn edit(&mut self, edit: TalentEdit, level: u8, people: People, starter: u8) -> bool {
        let mut next = *self;
        let Some(deck) = next.decks.get_mut(usize::from(starter)) else {
            return false;
        };
        match edit {
            TalentEdit::Learn(node) if self.rank(node) < node.max_rank() => {
                next.set_rank(node, self.rank(node) + 1);
            }
            TalentEdit::Refund(node) if self.rank(node) > 0 => {
                next.set_rank(node, self.rank(node) - 1);
            }
            TalentEdit::Toggle(node) if node.focus_cost() != 0 => deck.toggle(node),
            TalentEdit::Learn(_) | TalentEdit::Refund(_) | TalentEdit::Toggle(_) => return false,
            TalentEdit::Socket(tree, rune) => deck.set_rune(tree, rune),
            TalentEdit::Tradition(origin) => next.tradition = (origin != people).then_some(origin),
            TalentEdit::Reset => {
                next = Self {
                    tradition: self.tradition,
                    ..Self::default()
                };
            }
            TalentEdit::Signature(card) => deck.signature = Some(card),
            TalentEdit::Permanent(card) => deck.permanent = Some(card),
        }
        if next == *self || !next.valid(level, people) {
            return false;
        }
        *self = next;
        true
    }

    /// Whether this slot contains a copy in the library. Expedition count
    /// vectors include the commander, which starts in a separate zone.
    /// The opening itself checks the allowlist for the chosen effect.
    pub fn can_select_card(hero: &Character, starter: u8, card: u8) -> bool {
        let Some(counts) = hero.decks.get(usize::from(starter)) else {
            return false;
        };
        let present = |counts: &[u8]| counts.get(usize::from(card)).is_some_and(|&n| n != 0);
        if counts.is_empty() {
            // Only legacy decks use an empty vector for the stock list.
            decks::starter(starter, hero.earned).is_some_and(|stock| present(&stock))
        } else if counts.len() == ex::CARDS.len() {
            ex::commander(starter).is_some_and(|leader| leader != card) && present(counts)
        } else {
            counts.len() == decks::CARDS.len() && present(counts)
        }
    }

    /// A selected card has to be in this particular main deck. Merely
    /// owning a copy in the shared collection is insufficient.
    pub fn valid_decks(&self, hero: &Character) -> bool {
        self.decks.iter().enumerate().all(|(slot, &deck)| {
            deck.selected()
                .is_none_or(|card| Self::can_select_card(hero, slot as u8, card))
        })
    }

    /// After replacing a deck, unequip only the option whose card left.
    /// A later edit cannot silently put the selection back.
    pub fn prune_decks(&mut self, hero: &Character) {
        for (slot, deck) in self.decks.iter_mut().enumerate() {
            if deck
                .selected()
                .is_some_and(|card| !Self::can_select_card(hero, slot as u8, card))
            {
                deck.signature = None;
                deck.permanent = None;
            }
        }
    }
}
