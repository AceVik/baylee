//! Inventory, shop, trade and ground rewards resolve through one catalogue.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_world_protocol::{
    Character, Item, Prize, Snapshot, decks,
    rpg::{
        Attribute,
        economy::{card_sale_price, item_sale_price},
    },
};
use bevy::prelude::*;

use super::Preview;
use crate::{
    hud::inventory::{item_panel, worn},
    projection::{item_name, local_offer, rarity_color, rarity_name, slot_name, words},
    rpg::{attribute_name, life_tenths},
    shell::Canvas,
};

impl Preview {
    pub(super) fn item(self) -> Option<Item> {
        match self {
            Self::Bag { stack, .. } => Some(stack.item),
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
            let m = self.kit.m;
            let tint = rarity_color(item.rarity());
            let header = self.node(
                parent,
                Node {
                    align_items: AlignItems::Center,
                    padding: UiRect::all(m.px(6.)),
                    column_gap: m.px(9.),
                    border: UiRect::all(px_fixed(1.)),
                    border_radius: BorderRadius::all(m.px(6.)),
                    ..default()
                },
            );
            self.cmd.entity(header).insert(item_panel(tint));
            self.item_art(header, item, 55., true);
            let label = self.column(header, 3.);
            self.bold(label, self.tr(item_name(item)), tint);
            self.note(label, self.tr(rarity_name(item.rarity())), tint);
            if let Some(index) = item.card() {
                self.card_info(parent, u16::from(index), me, false);
            } else {
                self.body(parent, &self.gear_detail(item));
                if matches!(item, Item::SunSeal | Item::Eclipse) && decks::is_expedition(me) {
                    self.note(parent, self.tr(Phrase::ExpeditionEchoHelp), tokens::GOLD);
                }
                if item.equippable() {
                    self.compare(parent, me, item);
                }
                if let Preview::Bag { stack, .. } = preview
                    && item.stackable()
                {
                    self.note(
                        parent,
                        &format!("{} / {}", stack.count, item.stack_limit()),
                        tokens::SILVER,
                    );
                }
                self.gold_line(parent, Phrase::WorldBagSell, item_sale_price(me, item));
            }
        }
        match preview {
            Preview::Stock(_, price) => self.gold_line(parent, Phrase::WorldBuy, price),
            Preview::Card(index) | Preview::Ground(Prize::Card(index)) => {
                self.card_info(parent, index, me, true);
                if let Preview::Card(_) = preview {
                    self.gold_line(parent, Phrase::WorldBagSell, card_sale_price(me, index));
                }
            }
            Preview::Bag { stack, .. } if stack.item.equippable() => {
                self.note(parent, self.tr(Phrase::WorldBagWear), tokens::ACCENT);
            }
            Preview::Bag {
                stack,
                selling: false,
            } if stack.item.healing().is_some() => {
                let hint = if me.current_life() < me.max_life() {
                    Phrase::WorldBagUseSupplyHint
                } else {
                    Phrase::WorldBagLifeFull
                };
                self.note(parent, self.tr(hint), tokens::ACCENT);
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
        if let Some(healing) = item.healing() {
            return Phrase::WorldBagSupplyHealing.fill(self.lang(), &[&healing.to_string()]);
        }
        let mut lines = vec![self.tr(slot_name(item.slot())).to_owned()];
        let life = item.bonus();
        if life > 0 {
            lines.push(format!("{} +{life}", self.tr(Phrase::GrowthMaximum)));
        }
        if let Some((attribute, bonus)) = item.attribute_bonus() {
            lines.push(format!("{} +{bonus}", self.tr(attribute_name(attribute))));
        }
        let heal = item.heal_bonus_percent();
        if heal > 0 {
            lines.push(format!("{} +{heal} %", self.tr(Phrase::GrowthExcess)));
        }
        let cap = item.heal_bonus_cap();
        if cap > 1 {
            lines.push(format!("{} {cap}", self.tr(Phrase::WorldRpgHealingCap)));
        }
        if item.gold_bonus() > 0 {
            lines
                .push(Phrase::WorldBagWinGold.fill(self.lang(), &[&item.gold_bonus().to_string()]));
        }
        lines.join("  ·  ")
    }

    fn compare(&mut self, parent: Entity, me: &Character, item: Item) {
        let current = worn(me, item.slot());
        if current == Some(item) {
            return;
        }
        if let Some(current) = current {
            let name = format!(
                "{}  ·  {}",
                self.tr(Phrase::WorldEquipped),
                self.tr(item_name(current))
            );
            self.note(parent, &name, rarity_color(current.rarity()));
        }
        let mut next = me.clone();
        next.equipped.retain(|gear| gear.slot() != item.slot());
        next.equipped.push(item);
        next.set_life(me.current_life(), me.rpg.recovery);

        if current.map_or(0, Item::bonus) != item.bonus() || me.max_life() != next.max_life() {
            let current = next.current_life().to_string();
            let max = next.max_life().to_string();
            let label = Phrase::WorldRpgGearLifePreview.fill(self.lang(), &[&current, &max]);
            self.note(parent, &label, tokens::INK);
        }
        for ((attribute, before), after) in Attribute::ALL
            .into_iter()
            .zip(me.attributes())
            .zip(next.attributes())
        {
            self.compare_number(parent, attribute_name(attribute), before, after);
        }
        let before = me.regen_tenths();
        let after = next.regen_tenths();
        if before != after {
            self.note(
                parent,
                &format!(
                    "{}  {} → {}",
                    self.tr(Phrase::GrowthRecovery),
                    life_tenths(self.lang(), before),
                    life_tenths(self.lang(), after)
                ),
                comparison_ink(before, after),
            );
        }
        self.compare_number(
            parent,
            Phrase::WorldRpgHealingCap,
            me.heal_bonus_cap(),
            next.heal_bonus_cap(),
        );
        let before = me.effects().heal_percent;
        let after = next.effects().heal_percent;
        if before != after {
            self.note(
                parent,
                &format!(
                    "{}  +{before} % → +{after} %",
                    self.tr(Phrase::GrowthExcess)
                ),
                comparison_ink(before, after),
            );
        }
        let before = current.map_or(0, Item::gold_bonus);
        let after = item.gold_bonus();
        if before != after {
            let value = format!("{before} → {after}");
            self.note(
                parent,
                &Phrase::WorldBagWinGold.fill(self.lang(), &[&value]),
                comparison_ink(before, after),
            );
        }
    }

    fn compare_number(&mut self, parent: Entity, name: Phrase, before: u8, after: u8) {
        if before != after {
            let label = self.tr(name);
            self.note(
                parent,
                &format!("{label}  {before} → {after}"),
                comparison_ink(before, after),
            );
        }
    }
}

fn comparison_ink<T: Ord>(before: T, after: T) -> Color {
    match after.cmp(&before) {
        std::cmp::Ordering::Greater => tokens::GAIN,
        std::cmp::Ordering::Less => tokens::DANGER,
        std::cmp::Ordering::Equal => tokens::SILVER,
    }
}
