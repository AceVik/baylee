//! A fixed-price market. The buyer identifies one immutable listing. Neither
//! clients nor other sellers receive an account name or a seller identity.
use crate::{Item, Prize, decks};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use uuid::Uuid;

/// Most recent listings visible in town.
pub const MARKET_LIMIT: usize = 100;
/// A character's own listings remain accessible outside the recent window.
pub const MARKET_OWN_LIMIT: usize = 5;
/// Upper bound for one item or card in gold.
pub const MARKET_MAX_PRICE: u16 = 9999;

/// Commands issued for the authenticated character.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum MarketCommand {
    /// Ask for current listings and the character's balance.
    Browse,
    /// Offer exactly one unit from this bag slot.
    ListGear {
        /// Zero-based bag position.
        slot: u8,
        /// Expected contents, guarding against an outdated preview.
        item: Item,
        /// Total price in gold.
        price: u16,
    },
    /// Offer one transferable card from the collection.
    ListCard {
        /// Persistent Adventure catalogue index.
        index: u16,
        /// Total price in gold.
        price: u16,
    },
    /// Buy the exact immutable offer.
    Buy(Uuid),
    /// Reclaim an unsold item or card.
    Cancel(Uuid),
    /// Transfer the available balance to the character.
    Collect,
}

/// One indivisible offer. The listing ID is never reused.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    /// `UUIDv7` of the listing.
    pub id: Uuid,
    /// One item or one catalogue card.
    pub prize: Prize,
    /// Exact price to pay in gold.
    pub price: u16,
    /// Whether this character can withdraw the listing.
    pub mine: bool,
}

/// Private snapshot for the requesting character.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarketView {
    /// Recent offers plus this character's older offers.
    pub listings: Vec<Listing>,
    /// Gold earned but not yet collected.
    pub proceeds: u32,
}

impl MarketView {
    /// Enforce rendering budgets and reject ambiguous or invalid references.
    #[must_use]
    pub fn valid(&self) -> bool {
        if self.listings.len() > MARKET_LIMIT + MARKET_OWN_LIMIT {
            return false;
        }
        let own = self.listings.iter().filter(|row| row.mine).count();
        let mut ids = BTreeSet::new();
        own <= MARKET_OWN_LIMIT
            && self.listings.len() - own <= MARKET_LIMIT
            && self.listings.iter().all(|row| {
                row.id.get_version_num() == 7
                    && row.id.get_variant() == uuid::Variant::RFC4122
                    && ids.insert(row.id)
                    && (1..=MARKET_MAX_PRICE).contains(&row.price)
                    && match row.prize {
                        Prize::Gear(item) => item.card().is_none(),
                        Prize::Card(index) => usize::from(index) < decks::CARDS.len(),
                    }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(mine: bool) -> Listing {
        Listing {
            id: Uuid::now_v7(),
            prize: Prize::Gear(Item::Band),
            price: 1,
            mine,
        }
    }

    #[test]
    fn bounded_public_and_private_listings_can_coexist() {
        let mut view = MarketView::default();
        view.listings
            .extend((0..MARKET_LIMIT).map(|_| listing(false)));
        view.listings
            .extend((0..MARKET_OWN_LIMIT).map(|_| listing(true)));
        assert!(view.valid());
        view.listings[0].mine = true;
        assert!(!view.valid());
        view.listings[0].mine = false;
        view.listings[MARKET_LIMIT].mine = false;
        assert!(!view.valid());
    }

    #[test]
    fn rejects_invalid_and_ambiguous_offers() {
        let row = listing(false);
        let check = |listings| {
            MarketView {
                listings,
                proceeds: 0,
            }
            .valid()
        };
        assert!(!check(vec![row, row]));
        assert!(!check(vec![Listing {
            id: Uuid::nil(),
            ..row
        }]));
        assert!(!check(vec![Listing { price: 0, ..row }]));
        assert!(!check(vec![Listing {
            price: MARKET_MAX_PRICE + 1,
            ..row
        }]));
        assert!(!check(vec![Listing {
            prize: Prize::Card(u16::MAX),
            ..row
        }]));
        assert!(check(vec![Listing {
            prize: Prize::Card(0),
            price: MARKET_MAX_PRICE,
            ..row
        }]));
    }
}
