//! Inventory, shop, trade and ground rewards resolve through one catalogue.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, tokens};
use baylee_world_protocol::{
    BASE_LIFE, Character, Item, MAX_BONUS, Prize, Snapshot, bonus_life, decks,
};
use bevy::prelude::*;

use super::Preview;
use crate::{
    hud::inventory::worn,
    projection::{item_name, local_offer, rarity_color, rarity_name, slot_name, words},
    shell::Canvas,
};

impl Preview {
    pub(super) fn item(self) -> Option<Item> {
        match self {
            Self::Bag(stack) => Some(stack.item),
            Self::Worn(_, item) => item,
            Self::Ground(Prize::Gear(item))
            | Self::Stock(item, _)
            | Self::Trade(item)
            | Self::Drag(item) => Some(item),
            Self::Ground(Prize::Card(_)) | Self::Card(_) => None,
        }
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn item_details(&mut self, parent: Entity, preview: Preview, view: &Snapshot) {
        let me = &view.me;
        if let Preview::Worn(slot, None) = preview {
            self.bold(parent, self.tr(slot_name(slot)), tokens::GOLD);
            self.note(parent, self.tr(Phrase::WorldEmpty), tokens::SILVER);
            if let Some((item, shop, price)) = Item::ALL
                .into_iter()
                .filter(|item| item.slot() == slot && !me.inventory.contains(item))
                .filter_map(|item| local_offer(view, item).map(|(shop, price)| (item, shop, price)))
                .min_by_key(|(item, _, price)| {
                    baylee_world_protocol::offer_price(me, *item, *price)
                })
            {
                let gold = baylee_world_protocol::offer_price(me, item, price);
                self.bold(
                    parent,
                    self.tr(item_name(item)),
                    rarity_color(item.rarity()),
                );
                self.body(
                    parent,
                    &format!(
                        "{}  ·  {gold} {}",
                        words(&shop.name, self.lang()),
                        self.tr(Phrase::EchoesGold)
                    ),
                );
            }
            return;
        }
        if let Some(item) = preview.item() {
            let row = self.row(parent, 10.);
            self.item_art(row, item, 58., true);
            let label = self.column(row, 3.);
            let tint = rarity_color(item.rarity());
            self.bold(label, self.tr(item_name(item)), tint);
            self.note(label, self.tr(rarity_name(item.rarity())), tint);
            self.rule(parent);
            if let Some(index) = item.card() {
                self.card_info(parent, u16::from(index), me, false);
            } else {
                self.body(parent, &self.gear_detail(item));
                if item.equippable() {
                    self.compare(parent, me, item);
                }
                if let Preview::Bag(stack) = preview
                    && item.stackable()
                {
                    self.note(
                        parent,
                        &format!("{} / {}", stack.count, item.stack_limit()),
                        tokens::SILVER,
                    );
                }
                self.gold_line(parent, Phrase::WorldBagSell, item.value());
            }
        }
        match preview {
            Preview::Stock(_, price) => self.gold_line(parent, Phrase::WorldBuy, price),
            Preview::Card(index) | Preview::Ground(Prize::Card(index)) => {
                self.card_info(parent, index, me, true);
                if let Preview::Card(_) = preview {
                    self.gold_line(parent, Phrase::WorldBagSell, decks::sale_price(index));
                }
            }
            Preview::Bag(stack) if stack.item.equippable() => {
                self.note(parent, self.tr(Phrase::WorldBagWear), tokens::ACCENT);
            }
            Preview::Worn(_, Some(_)) => {
                self.note(parent, self.tr(Phrase::WorldBagRemove), tokens::ACCENT);
            }
            _ => {}
        }
        if matches!(preview, Preview::Ground(_)) {
            self.note(parent, self.tr(Phrase::WorldBagPickup), tokens::ACCENT);
        }
    }

    fn card_info(&mut self, parent: Entity, index: u16, me: &Character, show_name: bool) {
        let Some(&name) = decks::CARDS.get(usize::from(index)) else {
            return;
        };
        let owned = decks::owned(me)[usize::from(index)];
        if show_name {
            let row = self.row(parent, 8.);
            self.icon(row, glyph::LIBRARY, self.kit.m.small, tokens::ACCENT);
            let title = self.column(row, 1.);
            self.bold(title, name, tokens::INK);
        }
        self.note(
            parent,
            &format!(
                "{}  ·  {} ×{owned}",
                self.tr(Phrase::WorldBagCards),
                self.tr(Phrase::WorldOwned)
            ),
            tokens::SILVER,
        );
    }

    fn gold_line(&mut self, parent: Entity, phrase: Phrase, price: u16) {
        let row = self.row(parent, 8.);
        self.icon(row, glyph::COINS, self.kit.m.small, tokens::GOLD);
        let label = format!(
            "{}  ·  {price} {}",
            self.tr(phrase),
            self.tr(Phrase::EchoesGold)
        );
        self.badge(row, &label, tokens::GOLD);
    }

    pub(in crate::hud) fn gear_detail(&self, item: Item) -> String {
        let mut lines = vec![self.tr(slot_name(item.slot())).to_owned()];
        match item.bonus() {
            0 => {}
            1 => lines.push(self.tr(Phrase::WorldBonus).into()),
            life => lines.push(Phrase::WorldGearBonus.fill(self.lang(), &[&life.to_string()])),
        }
        if item.gold_bonus() > 0 {
            lines
                .push(Phrase::WorldBagWinGold.fill(self.lang(), &[&item.gold_bonus().to_string()]));
        }
        lines.join("  ·  ")
    }

    fn compare(&mut self, parent: Entity, me: &Character, item: Item) {
        let Some(current) = worn(me, item.slot()).filter(|&equipped| equipped != item) else {
            return;
        };
        let name = format!(
            "{}  ·  {}",
            self.tr(Phrase::WorldEquipped),
            self.tr(item_name(current))
        );
        self.note(parent, &name, rarity_color(current.rarity()));
        let before = BASE_LIFE + bonus_life(me);
        let others = me
            .equipped
            .iter()
            .filter(|gear| gear.slot() != item.slot())
            .map(|gear| gear.bonus())
            .sum::<u8>();
        let after = BASE_LIFE + (others + item.bonus()).min(MAX_BONUS);
        let color = match after.cmp(&before) {
            std::cmp::Ordering::Greater => tokens::GAIN,
            std::cmp::Ordering::Less => tokens::DANGER,
            std::cmp::Ordering::Equal => tokens::SILVER,
        };
        let label = self.tr(Phrase::CreateLife);
        self.note(parent, &format!("{label}  {before} → {after}"), color);
        if current.gold_bonus() != item.gold_bonus() {
            let value = format!("{} → {}", current.gold_bonus(), item.gold_bonus());
            self.note(
                parent,
                &Phrase::WorldBagWinGold.fill(self.lang(), &[&value]),
                tokens::GOLD,
            );
        }
    }
}
