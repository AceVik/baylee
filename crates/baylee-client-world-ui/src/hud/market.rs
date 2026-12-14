//! A fixed-price town market. The screen only drafts commands. Inventory,
//! proceeds and availability always come from a fresh realm projection.
mod sheet;
#[cfg(test)]
mod tests;

use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{
    Character, Command, Item, Listing, MARKET_MAX_PRICE, MARKET_OWN_LIMIT, MarketCommand,
    MarketView, Prize, Zone, decks,
};

const PAGE_SIZE: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Tab {
    #[default]
    Browse,
    Sell,
    Mine,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Entry {
    Offer(Listing),
    Bag(u8, Item),
    Card(u16),
}

impl Entry {
    fn prize(self) -> Prize {
        match self {
            Self::Offer(offer) => offer.prize,
            Self::Bag(_, item) => Prize::Gear(item),
            Self::Card(index) => Prize::Card(index),
        }
    }

    fn tab(self) -> Tab {
        match self {
            Self::Offer(offer) if offer.mine => Tab::Mine,
            Self::Offer(_) => Tab::Browse,
            Self::Bag(..) | Self::Card(_) => Tab::Sell,
        }
    }

    fn price(self) -> u16 {
        match self {
            Self::Offer(offer) => offer.price,
            Self::Bag(_, item) => item.value().max(1),
            Self::Card(index) => decks::sale_price(index).max(1),
        }
    }
}

fn own(market: &MarketView) -> usize {
    market.listings.iter().filter(|row| row.mine).count()
}

fn entries(me: &Character, market: &MarketView, tab: Tab) -> Vec<Entry> {
    if tab != Tab::Sell {
        return market
            .listings
            .iter()
            .copied()
            .map(Entry::Offer)
            .filter(|entry| entry.tab() == tab)
            .collect();
    }
    let bag = (0u8..).zip(me.bag_slots()).filter_map(|(slot, stack)| {
        stack
            .filter(|s| s.item.card().is_none())
            .map(|s| Entry::Bag(slot, s.item))
    });
    let spare = (0u16..)
        .zip(&me.cards)
        .filter(|(index, _)| decks::can_sell(me, *index))
        .map(|(index, _)| Entry::Card(index));
    bag.chain(spare).collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Order {
    entry: Entry,
    price: u16,
}

impl Order {
    fn room(self, me: &Character) -> bool {
        let Entry::Offer(row) = self.entry else {
            return true;
        };
        match row.prize {
            Prize::Gear(item) => me
                .bag_slots()
                .iter()
                .any(|slot| slot.is_none_or(|s| s.item == item && s.count < item.stack_limit())),
            Prize::Card(index) => decks::can_grant(me, index),
        }
    }

    /// Recheck both the selected row and the price bound to the confirmation.
    fn command(self, me: &Character, market: &MarketView) -> Option<MarketCommand> {
        let price = self.price;
        if !(1..=MARKET_MAX_PRICE).contains(&price)
            || !self.room(me)
            || (self.entry.tab() == Tab::Sell && own(market) >= MARKET_OWN_LIMIT)
            || !entries(me, market, self.entry.tab()).contains(&self.entry)
        {
            return None;
        }
        Some(match self.entry {
            Entry::Offer(row) if row.price != price => return None,
            Entry::Offer(row) if row.mine => MarketCommand::Cancel(row.id),
            Entry::Offer(row) if me.gold >= u32::from(price) => MarketCommand::Buy(row.id),
            Entry::Offer(_) => return None,
            Entry::Bag(slot, item) => MarketCommand::ListGear { slot, item, price },
            Entry::Card(index) => MarketCommand::ListCard { index, price },
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum MarketAction {
    Refresh,
    Tab(Tab),
    Page(u8),
    Pick(Entry),
    Adjust(i16),
    Back,
    Confirm(Order),
    Collect,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct MarketDraft {
    tab: Tab,
    page: u8,
    order: Option<Order>,
}

impl MarketDraft {
    pub(crate) fn open(&mut self, client: &mut WorldClient) {
        *self = Self::default();
        self.apply(client, MarketAction::Refresh);
    }

    pub(crate) fn apply(&mut self, client: &mut WorldClient, action: MarketAction) {
        let Some(view) = client.view.as_deref().filter(|v| v.me.zone == Zone::Town) else {
            return;
        };
        let command = match action {
            // Navigation is local even while a browse or sale is in flight.
            MarketAction::Tab(tab) => {
                *self = Self {
                    tab,
                    ..Self::default()
                };
                return;
            }
            MarketAction::Refresh => MarketCommand::Browse,
            _ => {
                let Some(market) = &client.market else { return };
                let Some(command) = self.choose(&view.me, market, action) else {
                    return;
                };
                command
            }
        };
        self.order = None;
        self.page = 0;
        if matches!(
            command,
            MarketCommand::ListGear { .. } | MarketCommand::ListCard { .. }
        ) {
            self.tab = Tab::Mine;
        }
        // Consume this view before queuing the command. Neither a double
        // click nor a stale confirmation can spend or list a second copy.
        client.market = None;
        client.revision = client.revision.wrapping_add(1);
        client.send(Command::Market(command));
    }

    fn choose(
        &mut self,
        me: &Character,
        market: &MarketView,
        action: MarketAction,
    ) -> Option<MarketCommand> {
        match action {
            MarketAction::Back => self.order = None,
            MarketAction::Page(page) if self.order.is_none() => self.page = page,
            MarketAction::Pick(entry) if entry.tab() == self.tab && self.order.is_none() => {
                if entries(me, market, self.tab).contains(&entry) {
                    self.order = Some(Order {
                        entry,
                        price: entry.price(),
                    });
                }
            }
            MarketAction::Adjust(delta) if self.tab == Tab::Sell => {
                let order = self.order.as_mut()?;
                order.price = order
                    .price
                    .saturating_add_signed(delta)
                    .clamp(1, MARKET_MAX_PRICE);
            }
            MarketAction::Confirm(order) if self.order == Some(order) => {
                return order.command(me, market);
            }
            MarketAction::Collect if market.proceeds > 0 && self.order.is_none() => {
                return Some(MarketCommand::Collect);
            }
            _ => {}
        }
        None
    }
}
