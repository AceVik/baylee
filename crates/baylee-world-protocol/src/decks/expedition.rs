//! Adventure Commander. A count vector always includes exactly one leader.
//! The first keys retain the existing Adventure collection and market indices.
//! Each later block is a personal, non-tradable campaign unlock.

mod pool;
#[cfg(test)]
mod tests;

use crate::{
    Character, Item,
    rpg::{MAX_LEVEL, Talent},
};
use serde::{Deserialize, Serialize};

const LEGACY: usize = super::CARDS.len();
const BLOCK: usize = 60;
const COMMANDERS: [u8; 3] = [8, 21, 28];
const BASICS: [u8; 3] = [0, 13, 24];
const COLORLESS: usize = 23;

/// Persistent order, shared with the deck editor and frozen table lists.
pub const CARDS: [&str; 215] = {
    let mut list = [""; LEGACY + pool::NAMES.len()];
    let mut i = 0;
    while i < list.len() {
        list[i] = if i < LEGACY {
            super::CARDS[i]
        } else {
            pool::NAMES[i - LEGACY]
        };
        i += 1;
    }
    list
};

/// One copy count per catalogue key, including the commander.
pub type Counts = [u8; CARDS.len()];

/// Supported total deck sizes, in progression order.
pub const SIZES: [u8; 4] = [40, 60, 80, 100];
const LEVELS: [u8; SIZES.len()] = [1, 10, 25, 40];
const UNLOCKS: [usize; SIZES.len()] = [24, 36, 48, 60];

/// Adventure-only exclusion. Heroic Intervention remains in the collection.
pub const BANNED: [u8; 1] = [10];
/// Always singleton, even with Echo or an enchanted ring.
/// Questing Beast, Swords to Plowshares and Counterspell.
pub const RESTRICTED: [u8; 3] = [7, 18, 30];

/// The immutable commander key for a slot.
pub fn commander(slot: u8) -> Option<u8> {
    COMMANDERS.get(usize::from(slot)).copied()
}

/// The sole basic land within this leader's color identity.
pub fn basic(slot: u8) -> Option<u8> {
    BASICS.get(usize::from(slot)).copied()
}

/// Whether the card belongs to this mono-color slot or is colorless.
pub fn in_identity(slot: u8, index: usize) -> bool {
    let slot = usize::from(slot);
    if slot >= COMMANDERS.len() || index >= CARDS.len() {
        return false;
    }
    if index >= LEGACY {
        return (index - LEGACY) / BLOCK == slot;
    }
    index == COLORLESS
        || match slot {
            0 => index <= 12,
            1 => (13..=22).contains(&index),
            _ => index >= 24,
        }
}

/// First level at which a hero may select this size.
pub fn min_level(size: u8) -> Option<u8> {
    SIZES.iter().position(|&n| n == size).map(|i| LEVELS[i])
}

/// Highest unlocked size. Smaller decks remain available.
pub fn max_size(level: u8) -> u8 {
    LEVELS
        .iter()
        .rposition(|&first| level >= first)
        .map_or(0, |i| SIZES[i])
}

fn total(counts: &[u8]) -> Option<u8> {
    counts
        .iter()
        .try_fold(0_u8, |n, &amount| n.checked_add(amount))
}

/// Supported count-vector total, without claiming the contents are legal.
pub fn size(counts: &[u8]) -> Option<u8> {
    if counts.len() != CARDS.len() {
        return None;
    }
    let total = total(counts)?;
    SIZES.contains(&total).then_some(total)
}

/// Per-hero copy permissions frozen by the realm at encounter admission.
/// Each extra nonbasic copy, including a third, spends one shared point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Permit {
    /// Hero level at admission.
    pub level: u8,
    /// Total duplicate budget at this level.
    pub extras: u8,
    /// Whether both points may be spent on one card in an 80+ list.
    pub triples: bool,
}

impl Permit {
    fn new(level: u8, echo: bool, ring: bool) -> Self {
        let extras = if level >= LEVELS[1] {
            u8::from(echo) + u8::from(ring)
        } else {
            0
        };
        Self {
            level,
            extras,
            triples: level >= LEVELS[2] && extras == 2,
        }
    }

    /// Active copy budget. A ring in a bag confers no benefit.
    pub fn for_hero(c: &Character) -> Self {
        let echo = c.rpg.talents.rank(Talent::Echo) > 0;
        let ring = c
            .equipped
            .iter()
            .any(|item| matches!(item, Item::SunSeal | Item::Eclipse));
        Self::new(c.level(), echo, ring)
    }

    /// Storage only. A hero may keep a plan after unequipping a ring, but
    /// must pass the active check again to launch the deck.
    pub fn strongest(level: u8) -> Self {
        Self::new(level, true, true)
    }

    /// Reject impossible combinations even on the private relay.
    pub fn valid(self) -> bool {
        (1..=MAX_LEVEL).contains(&self.level)
            && self.extras <= Self::strongest(self.level).extras
            && self.triples == (self.level >= LEVELS[2] && self.extras == 2)
    }

    /// Effective duplicate points for a particular main list.
    pub fn budget(self, size: u8) -> u8 {
        if self.valid() && size >= SIZES[1] && min_level(size).is_some_and(|l| l <= self.level) {
            self.extras
        } else {
            0
        }
    }
}

/// Nonbasic duplicate points consumed, also for incomplete editor lists.
pub fn used(counts: &[u8], slot: u8) -> u8 {
    let Some(land) = basic(slot) else {
        return u8::MAX;
    };
    counts
        .iter()
        .enumerate()
        .filter(|&(i, _)| i != usize::from(land))
        .fold(0_u8, |sum, (_, &n)| sum.saturating_add(n.saturating_sub(1)))
}

fn collection(stock: super::Counts, unlocked: usize) -> Counts {
    std::array::from_fn(|i| {
        if i < LEGACY {
            stock[i]
        } else {
            u8::from((i - LEGACY) % BLOCK < unlocked)
        }
    })
}

/// Shared collection across all three slots. New campaign cards unlock once
/// each, regardless of permission to double other cards.
pub fn owned(c: &Character) -> Counts {
    let level = c.level();
    let unlocked = LEVELS
        .iter()
        .rposition(|&first| level >= first)
        .map_or(0, |i| UNLOCKS[i]);
    collection(super::owned(c), unlocked)
}

fn limits(slot: u8, size: u8, permit: Permit, stock: super::Counts) -> Option<Counts> {
    let leader = commander(slot)?;
    let land = basic(slot)?;
    let step = SIZES.iter().position(|&n| n == size)?;
    if !permit.valid() || LEVELS[step] > permit.level {
        return None;
    }
    let available = permit.budget(size);
    let extra_limit = if permit.triples && size >= SIZES[2] {
        2
    } else {
        1
    };
    let mut limits = collection(stock, UNLOCKS[step]);
    for (i, n) in limits.iter_mut().enumerate() {
        let key = i as u8;
        *n = if !in_identity(slot, i) || BANNED.contains(&key) {
            0
        } else if key == land {
            size - 1
        } else if key == leader || RESTRICTED.contains(&key) {
            (*n).min(1)
        } else {
            (*n).min(1 + available.min(extra_limit))
        };
    }
    Some(limits)
}

/// Per-card editor ceilings. The duplicate budget still applies to the sum.
pub fn playable(c: &Character, slot: u8, size: u8) -> Counts {
    if !super::valid_extras(&c.cards) {
        return [0; CARDS.len()];
    }
    limits(slot, size, Permit::for_hero(c), super::owned(c)).unwrap_or([0; CARDS.len()])
}

/// Validate a complete list including commander, identity, unlocks, actual
/// inventory, the Adventure ban list and the shared copy budget.
pub fn valid(
    counts: &[u8],
    slot: u8,
    permit: Permit,
    earned: bool,
    victories: u32,
    cards: &[u8],
) -> bool {
    let (Some(size), Some(leader)) = (size(counts), commander(slot)) else {
        return false;
    };
    if counts[usize::from(leader)] != 1
        || !super::valid_extras(cards)
        || used(counts, slot) > permit.budget(size)
    {
        return false;
    }
    limits(slot, size, permit, super::pool(earned, victories, cards))
        .is_some_and(|maxima| counts.iter().zip(maxima).all(|(&n, limit)| n <= limit))
}

// Each 40-card starter uses the legal original cards for its color, plus
// a curated mix of creatures, interaction and support from its first block.
// The remaining unlocked cards are available for the player's own edits.
const FOUNDATION: [&[usize]; 3] = [
    &[0, 5, 6, 7, 8, 9, 11, 12, 14, 15, 20, 21, 23],
    &[0, 1, 2, 3, 4, 7, 8, 9, 13, 14, 16, 17, 20, 22],
    &[0, 2, 3, 4, 5, 6, 8, 9, 10, 14, 16, 18, 21, 23],
];

fn fill_basics(list: &mut Counts, land: usize, size: u8) -> Option<()> {
    let remaining = size.checked_sub(total(list)?)?;
    list[land] += remaining;
    Some(())
}

/// A reward-independent singleton list, shared by players and house seats.
/// Each expansion adds the new twelve spells and eight basic lands.
pub fn starter(slot: u8, size: u8) -> Option<Counts> {
    let land = usize::from(basic(slot)?);
    let step = SIZES.iter().position(|&n| n == size)?;
    let mut list = [0; CARDS.len()];
    for (i, n) in list[..LEGACY].iter_mut().enumerate() {
        if in_identity(slot, i) && !BANNED.contains(&(i as u8)) {
            *n = 1;
        }
    }
    let offset = LEGACY + usize::from(slot) * BLOCK;
    for &pick in FOUNDATION[usize::from(slot)] {
        list[offset + pick] = 1;
    }
    list[offset + UNLOCKS[0]..offset + UNLOCKS[step]].fill(1);
    fill_basics(&mut list, land, size)?;
    Some(list)
}

/// Enlarge a saved Expedition list without replacing any chosen card.
/// Growth takes only the newly unlocked part of the template and fills
/// remaining seats with basics. A rejected request leaves the list alone.
pub fn expand(c: &Character, slot: u8, size: u8) -> Option<Counts> {
    let mut list: Counts = c.decks.get(usize::from(slot))?.as_slice().try_into().ok()?;
    let previous = self::size(&list)?;
    let permit = Permit::for_hero(c);
    let legal = |counts: &Counts| valid(counts, slot, permit, c.earned, c.victories, &c.cards);
    if size <= previous || size > max_size(permit.level) || !legal(&list) {
        return None;
    }
    let stock = starter(slot, size)?;
    let previous_stock = starter(slot, previous)?;
    let land = usize::from(basic(slot)?);
    for (i, count) in list.iter_mut().enumerate() {
        if i != land && *count == 0 && stock[i] > previous_stock[i] {
            *count = stock[i];
        }
    }
    fill_basics(&mut list, land, size)?;
    legal(&list).then_some(list)
}
