//! A merchant opens two facing inventories. The NPC's own authored offers
//! are the only buy controls. The player's side never sells on a single click.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    Role,
    controls::{self, Disabled, Live, Weight},
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{
    Character, Command as Intent, Npc, Offer, Snapshot, decks,
    rpg::economy::{card_sale_price, item_sale_price},
};
use bevy::prelude::*;

use super::{
    details::Preview,
    sale::{Goods, Sale},
};
use crate::{
    input::{Action, button, choice},
    projection::{item_name, rarity_color},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(in crate::hud) fn merchant(&mut self, view: &Snapshot, speaker: &Npc) -> Entity {
        let (stock, bags) = self.two_panes(&view.me, Some(speaker));
        let speech = self.node(
            stock,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: self.kit.m.px(7.),
                ..default()
            },
        );
        self.section(
            stock,
            self.tr(Phrase::WorldStock),
            &speaker.offers.len().to_string(),
        );
        let columns = if self.size.x < self.kit.m.scaled(1050.) {
            1
        } else {
            2
        };
        let mut row = self.row(stock, 8.);
        for (index, offer) in (0u8..).zip(&speaker.offers) {
            if index != 0 && index.is_multiple_of(columns) {
                row = self.row(stock, 8.);
            }
            self.shop_tile(row, speaker.id, index, offer, &view.me);
        }
        self.bags(bags, &view.me, Some(speaker.id));
        self.rule(bags);
        if let Some(
            sale @ Sale {
                goods: Goods::Stack { .. },
                ..
            },
        ) = self.selection.sale
        {
            self.confirm_sale(bags, sale, &view.me);
        } else {
            self.note(bags, self.tr(Phrase::WorldBagSellHint), tokens::SILVER);
        }
        self.card_sales(bags, &view.me, speaker.id);
        speech
    }

    fn shop_tile(&mut self, row: Entity, npc: u16, index: u8, offer: &Offer, me: &Character) {
        let m = self.kit.m;
        let item = offer.item;
        let owned = if let Some(key) = item.card() {
            !decks::can_grant(me, u16::from(key))
        } else {
            !item.stackable() && me.inventory.contains(&item)
        };
        let asking = baylee_world_protocol::offer_price(me, item, offer.price);
        let poor = me.gold < u32::from(asking);
        let full = item.card().is_none()
            && !me.bag_slots().iter().any(|slot| {
                slot.is_none_or(|stack| stack.item == item && stack.count < item.stack_limit())
            });
        let tint = rarity_color(item.rarity());
        let tile = self.node(
            row,
            Node {
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                flex_grow: 1.,
                align_self: AlignSelf::Stretch,
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(6.)),
                column_gap: m.px(8.),
                padding: UiRect::all(m.px(8.)),
                ..default()
            },
        );
        self.cmd.entity(tile).insert((
            Pickable::default(),
            Role::Tile,
            Preview::Stock(item, asking),
            BackgroundColor(tint.with_alpha(0.052)),
            BorderColor::all(tint.with_alpha(0.37)),
        ));
        self.item_art(tile, item, 56., true);
        let label = self.column(tile, 2.);
        self.bold(label, self.tr(item_name(item)), tint);
        let cost = self.row(label, 6.);
        self.icon(cost, glyph::COINS, m.small, tokens::GOLD);
        let price = format!("{} {}", asking, self.tr(Phrase::EchoesGold));
        self.badge(cost, &price, tokens::GOLD);
        if owned {
            self.note(label, self.tr(Phrase::WorldOwned), tokens::GAIN);
        } else {
            let buy = Intent::Buy { npc, item };
            self.cmd
                .entity(tile)
                .insert(choice("offers", index, false, Action::Send(buy)));
            if poor || full {
                self.cmd.entity(tile).insert(Disabled);
                let reason = if poor {
                    Phrase::WorldInsufficient
                } else {
                    Phrase::WorldBagFull
                };
                self.note(label, self.tr(reason), tokens::DANGER);
            } else {
                self.note(label, self.tr(Phrase::WorldBuy), tokens::INK);
            }
        }
    }

    fn confirm_sale(&mut self, parent: Entity, sale: Sale, me: &Character) {
        let (label, total) = match sale.goods {
            Goods::Stack { stack, count, .. } => (
                self.tr(item_name(stack.item)),
                u32::from(item_sale_price(me, stack.item)) * u32::from(count),
            ),
            Goods::Card(index) => (
                decks::CARDS[usize::from(index)],
                u32::from(card_sale_price(me, index)),
            ),
        };
        let row = self.row(parent, 8.);
        let name = self.column(row, 0.);
        self.bold(name, label, tokens::INK);
        if let Goods::Stack { slot, stack, count } = sale.goods
            && stack.count > 1
        {
            let quantity = |count| {
                Action::Sale(Sale {
                    goods: Goods::Stack { slot, stack, count },
                    ..sale
                })
            };
            self.compact(
                row,
                glyph::MINUS,
                "",
                button("sell-less", quantity(count.saturating_sub(1).max(1))),
            );
            self.badge(row, &format!("{count} / {}", stack.count), tokens::INK);
            self.compact(
                row,
                glyph::PLUS,
                "",
                button("sell-more", quantity((count + 1).min(stack.count))),
            );
            self.compact(
                row,
                glyph::LIBRARY,
                self.tr(Phrase::BrowseAll),
                button("sell-all", quantity(stack.count)),
            );
        }
        let price = format!(
            "{}  ·  {total} {}",
            self.tr(Phrase::WorldBagSell),
            self.tr(Phrase::EchoesGold)
        );
        let control = controls::button_compact_squared(
            self.cmd,
            self.kit,
            Some(glyph::COINS),
            &price,
            Weight::Primary,
            Live::Yes,
            button("sell", Action::Send(sale.request())),
        );
        self.cmd.entity(row).add_child(control);
    }

    fn card_sales(&mut self, parent: Entity, me: &Character, npc: u16) {
        self.section(parent, self.tr(Phrase::WorldBagCards), "");
        let mut any = false;
        for (index, &label) in (0u16..).zip(&decks::CARDS) {
            let available = decks::sellable(me, index);
            if available == 0 {
                continue;
            }
            any = true;
            let row = self.row(parent, 8.);
            self.icon(row, glyph::LIBRARY, self.kit.m.text, tokens::ACCENT);
            let name = self.column(row, 0.);
            self.bold(name, label, tokens::INK);
            self.badge(row, &format!("×{available}"), tokens::SILVER);
            let sale = Sale {
                npc,
                goods: Goods::Card(index),
            };
            let selected = self.selection.sale == Some(sale);
            let price = format!(
                "{} {}",
                card_sale_price(me, index),
                self.tr(Phrase::EchoesGold)
            );
            let select = choice(
                "sell-card",
                u8::try_from(index).expect("Adventure catalogue index"),
                selected,
                Action::Sale(sale),
            );
            self.compact(
                row,
                if selected { glyph::CHECK } else { glyph::TAG },
                &price,
                select,
            );
            self.cmd
                .entity(row)
                .insert((Pickable::default(), Preview::Card(index)));
            // A long collection can scroll the bag out of view. Confirm
            // right below this row without replacing its selection target.
            if selected {
                self.confirm_sale(parent, sale, me);
            }
        }
        if !any {
            self.note(parent, self.tr(Phrase::WorldBagNoCards), tokens::MUTED);
        }
    }
}
