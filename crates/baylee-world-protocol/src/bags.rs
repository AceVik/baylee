//! Personal storage. Worn items occupy equipment slots, never bag slots.
//! The inventory index preserves the old receipt format until the first edit.

use crate::{Character, Item, Point, Zone};
use serde::{Deserialize, Serialize};

/// Number of sockets on the belt, filled from the right.
pub const POUCH_LIMIT: usize = 6;

/// One equipped pouch, including the one issued at creation.
pub const POUCH_SIZE: usize = 8;

/// Preserve capacity for legacy receipts that omit their slot vector.
pub const BAG_SIZE: usize = 32;

pub use crate::rpg::economy::offer_price;

/// One slot. Wearable gear always occupies a slot of its own.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stack {
    /// Catalogue entry.
    pub item: Item,
    /// At least one, up to the template's stack limit.
    pub count: u8,
}

impl Stack {
    fn single(item: Item) -> Self {
        Self { item, count: 1 }
    }
}

/// One side of a private player trade. A gift has an empty recipient side.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeSide {
    /// One loose item, if any.
    pub item: Option<Item>,
    /// Gold transferred along with the item or on its own.
    pub gold: u32,
}

impl From<Item> for TradeSide {
    fn from(item: Item) -> Self {
        Self {
            item: Some(item),
            gold: 0,
        }
    }
}

impl TradeSide {
    /// A payment without an item.
    #[must_use]
    pub const fn gold(amount: u32) -> Self {
        Self {
            item: None,
            gold: amount,
        }
    }

    /// Whether this character owes nothing.
    pub const fn is_empty(self) -> bool {
        self.item.is_none() && self.gold == 0
    }

    /// Validate from the proposer's perspective. No unsolicited requests for gifts.
    pub fn valid_offer(self, receive: Self) -> bool {
        !self.is_empty() && self.compatible(receive)
    }

    // Both participants preview the same terms with the sides reversed.
    // Show one net payment and never move the same template both ways.
    fn compatible(self, other: Self) -> bool {
        !(self.is_empty() && other.is_empty())
            && (self.gold == 0 || other.gold == 0)
            && (self.item.is_none() || self.item != other.item)
            && [self.item, other.item]
                .into_iter()
                .flatten()
                .all(|item| item.card().is_none() && item.stack_limit() > 0)
    }
}

/// A character's last recall, with both endpoints chosen by the realm.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReturnPortal {
    /// Region left by the traveller.
    pub origin: Zone,
    /// Return landing site in that region.
    pub at: Point,
    /// Gate location in town.
    pub town: Point,
}

impl Character {
    /// Materialize legacy inventories in acquisition order only when needed.
    pub fn bag_slots(&self) -> Vec<Option<Stack>> {
        if !self.bag.is_empty() {
            return self.bag.clone();
        }
        let mut slots: Vec<_> = self
            .inventory
            .iter()
            .filter(|i| !self.equipped.contains(i))
            .map(|&item| Some(Stack::single(item)))
            .collect();
        slots.resize(BAG_SIZE, None);
        slots
    }

    pub(crate) fn valid_bag(&self) -> bool {
        if self.bag.is_empty() {
            return self.inventory.iter().all(|i| i.card().is_none())
                && self
                    .inventory
                    .iter()
                    .filter(|i| !self.equipped.contains(i))
                    .count()
                    <= BAG_SIZE;
        }
        self.bag.len() <= POUCH_SIZE * POUCH_LIMIT
            && self.bag.len().is_multiple_of(POUCH_SIZE)
            && self.bag.iter().flatten().all(|s| {
                self.inventory.contains(&s.item) && (1..=s.item.stack_limit()).contains(&s.count)
            })
            && self.inventory.iter().all(|i| {
                self.equipped.contains(i) || self.bag.iter().flatten().any(|s| s.item == *i)
            })
    }

    /// Check for a loose copy, including a spare of a worn template.
    pub fn can_give(&self, item: Item) -> bool {
        self.bag_slots().iter().flatten().any(|s| s.item == item)
    }

    /// Store one copy. Fill a partial stack before occupying another slot.
    pub fn grant(&mut self, item: Item) -> bool {
        if item.stack_limit() == 0 {
            return false;
        }
        let mut bag = self.bag_slots();
        if let Some(stack) = bag
            .iter_mut()
            .flatten()
            .find(|s| s.item == item && s.count < item.stack_limit())
        {
            stack.count += 1;
        } else if let Some(slot) = bag.iter_mut().find(|s| s.is_none()) {
            *slot = Some(Stack::single(item));
        } else {
            return false;
        }
        if !self.inventory.contains(&item) {
            self.inventory.push(item);
        }
        self.bag = bag;
        true
    }

    /// Remove exactly the requested quantity from a matching source slot.
    pub fn withdraw(&mut self, slot: u8, item: Item, count: u8) -> bool {
        let mut bag = self.bag_slots();
        let Some(source) = bag.get_mut(usize::from(slot)) else {
            return false;
        };
        let Some(stack) = source else { return false };
        if stack.item != item || count == 0 || count > stack.count {
            return false;
        }
        stack.count -= count;
        if stack.count == 0 {
            *source = None;
        }
        if !self.equipped.contains(&item) && !bag.iter().flatten().any(|s| s.item == item) {
            self.inventory.retain(|i| *i != item);
        }
        self.bag = bag;
        true
    }

    /// Validate the entire move before publishing either changed slot.
    pub fn move_item(&mut self, from: u8, to: u8, count: u8, item: Item) -> bool {
        let (from, to) = (usize::from(from), usize::from(to));
        let mut bag = self.bag_slots();
        let Some(&Some(source)) = bag.get(from) else {
            return false;
        };
        if from == to
            || to >= bag.len()
            || source.item != item
            || count == 0
            || count > source.count
        {
            return false;
        }
        match bag[to] {
            Some(target) if target.item != item => {
                if count != source.count {
                    return false;
                }
                bag.swap(from, to);
            }
            target => {
                let present = target.map_or(0, |s| s.count);
                if count > item.stack_limit().saturating_sub(present) {
                    return false;
                }
                bag[to] = Some(Stack {
                    item,
                    count: present + count,
                });
                bag[from] = (count < source.count).then_some(Stack {
                    item,
                    count: source.count - count,
                });
            }
        }
        self.bag = bag;
        true
    }

    /// Put replaced equipment back in the slot just vacated by its successor.
    pub fn set_worn(&mut self, item: Item, wear: bool, destination: Option<u8>) -> bool {
        if !item.equippable() || !self.inventory.contains(&item) {
            return false;
        }
        if self.equipped.contains(&item) == wear {
            return destination.is_none();
        }
        let mut bag = self.bag_slots();
        if wear {
            let Some(source) = bag.iter_mut().find(|s| s.is_some_and(|s| s.item == item)) else {
                return false;
            };
            let old = self
                .equipped
                .iter()
                .copied()
                .find(|i| i.slot() == item.slot());
            *source = old.map(Stack::single);
            self.equipped.retain(|i| i.slot() != item.slot());
            self.equipped.push(item);
        } else {
            let slot = match destination {
                Some(index) => bag.get_mut(usize::from(index)).filter(|s| s.is_none()),
                None => bag.iter_mut().find(|s| s.is_none()),
            };
            let Some(slot) = slot else { return false };
            *slot = Some(Stack::single(item));
            self.equipped.retain(|i| *i != item);
        }
        self.bag = bag;
        true
    }

    /// Preview a trade using the same operation as the store's atomic exchange.
    pub fn barter(
        &self,
        give: impl Into<TradeSide>,
        receive: impl Into<TradeSide>,
    ) -> Option<Self> {
        let (give, receive) = (give.into(), receive.into());
        if !give.compatible(receive)
            || receive
                .item
                .is_some_and(|item| !item.stackable() && self.inventory.contains(&item))
        {
            return None;
        }
        let gold = self
            .gold
            .checked_sub(give.gold)?
            .checked_add(receive.gold)?;
        let mut next = self.clone();
        next.gold = gold;
        if let Some(item) = give.item {
            // Preserve acquisition order for a direct swap on a legacy receipt.
            if let Some(incoming) = receive.item
                && self.bag.is_empty()
                && !self.equipped.contains(&item)
                && !self.inventory.contains(&incoming)
            {
                let pos = self.inventory.iter().position(|&i| i == item)?;
                next.inventory[pos] = incoming;
                return Some(next);
            }
            let slot = self
                .bag_slots()
                .iter()
                .position(|s| s.is_some_and(|s| s.item == item))?;
            if !next.withdraw(u8::try_from(slot).ok()?, item, 1) {
                return None;
            }
        }
        if let Some(item) = receive.item
            && !next.grant(item)
        {
            return None;
        }
        Some(next)
    }
}
