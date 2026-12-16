//! A sale always binds the displayed price and quantity to one merchant
//! and one exact stack (or card). An intervening server update can cancel it.
use crate::input::Panel;
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Character, Command as Intent, Item, Snapshot, Stack, decks};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Goods {
    Stack { slot: u8, stack: Stack, count: u8 },
    Card(u16),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Sale {
    pub(crate) npc: u16,
    pub(super) goods: Goods,
}

impl Sale {
    pub(super) fn request(self) -> Intent {
        let npc = self.npc;
        match self.goods {
            Goods::Stack { slot, stack, count } => Intent::Sell {
                npc,
                slot,
                count,
                item: stack.item,
            },
            Goods::Card(index) => Intent::SellCard { npc, index },
        }
    }

    fn valid(self, me: &Character) -> bool {
        match self.goods {
            Goods::Stack { slot, stack, count } => {
                count > 0
                    && count <= stack.count
                    && me.bag_slots().get(usize::from(slot)) == Some(&Some(stack))
            }
            Goods::Card(index) => decks::can_sell(me, index),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) struct Selection {
    pub(crate) sale: Option<Sale>,
    pub(crate) barter: crate::hud::trade::OfferDraft,
    pub(crate) consumable: Option<(u8, Item)>,
}

impl Selection {
    pub(crate) fn sync(&mut self, view: &Snapshot, panel: Panel, dialogue: Option<u16>) {
        self.sale = self.sale.filter(|sale| {
            dialogue == Some(sale.npc) && super::shopping(view, dialogue) && sale.valid(&view.me)
        });
        if !matches!(panel, Panel::Barter(_)) {
            self.barter = crate::hud::trade::OfferDraft::default();
        }
        self.consumable = self.consumable.filter(|&(slot, item)| {
            panel == Panel::Inventory && has_consumable(&view.me, slot, item)
        });
    }

    pub(crate) fn confirms(self, client: &WorldClient, intent: &Intent) -> bool {
        self.sale.is_some_and(|sale| {
            Some(sale.npc) == client.dialogue
                && &sale.request() == intent
                && client
                    .view
                    .as_deref()
                    .is_some_and(|view| sale.valid(&view.me))
        })
    }
}

pub(crate) fn has_consumable(me: &Character, slot: u8, item: Item) -> bool {
    item.healing().is_some()
        && me
            .bag_slots()
            .get(usize::from(slot))
            .is_some_and(|stack| stack.is_some_and(|stack| stack.item == item))
}
