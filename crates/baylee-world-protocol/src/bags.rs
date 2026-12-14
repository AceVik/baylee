//! Personal storage. Worn items occupy equipment slots, never bag slots.
//! The inventory index preserves the old receipt format until the first edit.

use crate::{Character, Item, Point, Zone};
use serde::{Deserialize, Serialize};

/// Four rows of eight slots shared by all kinds of cargo.
pub const BAG_SIZE: usize = 32;

/// Keep custom merchant packs and reputation discounts from generating
/// gold by immediately reselling a purchase to any other vendor.
pub fn offer_price(hero: &Character, item: Item, base: u16) -> u16 {
    let resale = item.card().map_or_else(
        || item.value(),
        |key| crate::decks::sale_price(u16::from(key)),
    );
    crate::trader_price(hero, base).max(resale)
}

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
        self.bag.len() == BAG_SIZE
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
    pub fn barter(&self, give: Item, receive: Item) -> Option<Self> {
        if give == receive
            || receive.card().is_some()
            || (!receive.stackable() && self.inventory.contains(&receive))
        {
            return None;
        }
        let mut next = self.clone();
        if self.bag.is_empty() && !self.equipped.contains(&give) {
            let pos = self.inventory.iter().position(|&i| i == give)?;
            if !self.inventory.contains(&receive) {
                next.inventory[pos] = receive;
                return Some(next);
            }
        }
        let slot = self
            .bag_slots()
            .iter()
            .position(|s| s.is_some_and(|s| s.item == give))?;
        (next.withdraw(u8::try_from(slot).ok()?, give, 1) && next.grant(receive)).then_some(next)
    }
}
