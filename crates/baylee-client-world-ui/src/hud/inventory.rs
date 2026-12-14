//! Compare and change the realm's confirmed loadout. The five worn slots
//! and seven collectible items are distinct: a swap leaves both in the bag.
mod portrait;
#[cfg(test)]
mod tests;

use baylee_client_core::Phrase;
use baylee_client_kit::{
    Role,
    fonts::{tf, tf_bold},
    glyph, px_fixed, tokens,
};
use baylee_world_protocol::{
    BASE_LIFE, Character, Command as Intent, Item, Slot, Snapshot, bonus_life,
};
use bevy::prelude::*;

use crate::{
    input::{Action, button, choice},
    projection::{SLOTS, ancestry, item_name, local_offer, slot_name, words},
    shell::Canvas,
};

fn worn(me: &Character, slot: Slot) -> Option<Item> {
    me.equipped.iter().copied().find(|gear| gear.slot() == slot)
}

impl Canvas<'_, '_, '_> {
    pub(super) fn inventory(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        let pane = self.glass(
            self.root,
            Node {
                width: m.px(1208.),
                max_width: Val::Percent(96.),
                max_height: Val::Percent(95.),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px_fixed(m.pad)),
                row_gap: m.px(8.),
                ..default()
            },
        );
        self.engrave(pane);
        self.inventory_header(pane, &view.me);
        self.rule(pane);
        let body = self.scroller(pane);
        let panes = self.node(
            body,
            Node {
                flex_shrink: 0.,
                column_gap: m.px(20.),
                ..default()
            },
        );
        let character = self.node(
            panes,
            Node {
                width: Val::Percent(36.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                row_gap: m.px(10.),
                ..default()
            },
        );
        self.section(
            character,
            self.tr(Phrase::WorldEquipment),
            &format!("{} / {}", view.me.equipped.len(), SLOTS.len()),
        );
        self.paper_doll(character, &view.me);
        self.rule(character);
        self.loadout(character, view);
        self.record(character, &view.me);
        let bag = self.column(panes, 10.);
        self.section(
            bag,
            self.tr(Phrase::WorldBag),
            &format!("{} / {}", view.me.inventory.len(), Item::ALL.len()),
        );
        // Keep both alternatives for a shared slot together. On a narrow
        // window or a large text step, give the labels more room per item.
        let columns = if self.size.x < m.scaled(1050.) { 2 } else { 4 };
        let mut row = self.row(bag, 8.);
        for (index, item) in (0u8..).zip(Item::ALL) {
            if (index + 1).is_multiple_of(columns) {
                row = self.row(bag, 8.);
            }
            self.possession(row, view, item, index);
        }
    }

    fn inventory_header(&mut self, pane: Entity, me: &Character) {
        let row = self.row(pane, 12.);
        let m = self.kit.m;
        self.icon(row, glyph::SHIELD, m.h1, tokens::GOLD);
        self.title(row, self.tr(Phrase::WorldCharacter));
        let identity = self.column(row, 0.);
        self.bold(identity, &me.name, tokens::INK);
        self.note(
            identity,
            self.tr(ancestry(me.appearance.people)),
            tokens::GOLD,
        );
        self.icon(row, glyph::COINS, m.text, tokens::GOLD);
        let purse = format!("{} {}", me.gold, self.tr(Phrase::EchoesGold));
        self.badge(row, &purse, tokens::GOLD);
        self.compact(
            row,
            glyph::CLOSE,
            self.tr(Phrase::ShellClose),
            button("close", Action::Close),
        );
    }

    fn record(&mut self, parent: Entity, me: &Character) {
        let row = self.row(parent, 6.);
        self.icon(row, glyph::TROPHY, self.kit.m.small, tokens::GOLD);
        let wins = format!("{}  {}", self.tr(Phrase::EchoesVictories), me.victories);
        self.badge(row, &wins, tokens::INK);
        self.spacer(row);
        self.icon(row, glyph::LOG, self.kit.m.small, tokens::GOLD);
        let quests = format!(
            "{}  {}",
            self.tr(Phrase::WorldCompletedQuests),
            me.completed.len()
        );
        self.badge(row, &quests, tokens::INK);
    }

    fn bonus_label(&self, item: Item) -> String {
        match item.bonus() {
            1 => self.tr(Phrase::WorldBonus).into(),
            life => Phrase::WorldGearBonus.fill(self.lang(), &[&life.to_string()]),
        }
    }

    pub(super) fn gear_detail(&self, item: Item) -> String {
        format!(
            "{}  ·  {}",
            self.tr(slot_name(item.slot())),
            self.bonus_label(item)
        )
    }

    pub(super) fn comparison(&self, me: &Character, item: Item) -> Option<(String, Color)> {
        let current = worn(me, item.slot()).filter(|&gear| gear != item)?;
        let before = BASE_LIFE + bonus_life(me);
        let after = before - current.bonus() + item.bonus();
        let ink = match after.cmp(&before) {
            std::cmp::Ordering::Greater => tokens::GAIN,
            std::cmp::Ordering::Less => tokens::DANGER,
            std::cmp::Ordering::Equal => tokens::SILVER,
        };
        let label = self.tr(Phrase::CreateLife);
        Some((format!("{label}  {before} → {after}"), ink))
    }

    fn possession(&mut self, parent: Entity, view: &Snapshot, item: Item, index: u8) {
        let owned = view.me.inventory.contains(&item);
        let equipped = view.me.equipped.contains(&item);
        let tile = self.cell(parent, equipped);
        let size = if self.size.y < self.kit.m.scaled(800.) {
            78.
        } else {
            108.
        };
        self.item_art(tile, item, size, owned);
        let ink = if equipped { tokens::GOLD } else { tokens::INK };
        self.centered(tile, self.tr(item_name(item)), ink, true);
        self.centered(tile, self.tr(slot_name(item.slot())), tokens::SILVER, false);
        let bonus = if owned { tokens::GAIN } else { tokens::MUTED };
        self.centered(tile, &self.bonus_label(item), bonus, false);
        let comparison = self.comparison(&view.me, item);
        if let Some((line, ink)) = &comparison {
            self.centered(tile, line, *ink, false);
        }
        self.spacer(tile);
        if !owned {
            if let Some((merchant, price)) = local_offer(view, item) {
                self.centered(tile, words(&merchant.name, self.lang()), tokens::INK, false);
                let price = format!("{price} {}", self.tr(Phrase::EchoesGold));
                self.centered(tile, &price, tokens::GOLD, false);
            } else {
                self.icon(tile, glyph::MEDAL, self.kit.m.small, tokens::BRONZE);
                self.centered(tile, self.tr(Phrase::WorldGearLoot), tokens::BRONZE, false);
            }
            return;
        }
        let (label, icon) = if equipped {
            (Phrase::WorldUnequip, glyph::MINUS)
        } else if comparison.is_some() {
            (Phrase::WorldSwitchGear, glyph::REFRESH)
        } else {
            (Phrase::WorldEquip, glyph::PLUS)
        };
        let intent = Intent::Equip {
            item,
            equipped: !equipped,
        };
        self.compact(
            tile,
            icon,
            self.tr(label),
            choice("equipment", index, false, Action::Send(intent)),
        );
    }

    // Centred labels with an intrinsic width can collapse to zero under
    // the artwork. Use the whole inner width of each tile.
    fn centered(&mut self, parent: Entity, text: &str, ink: Color, prominent: bool) {
        let font = if prominent {
            let m = self.kit.m;
            tf_bold(self.kit.fonts, f32::midpoint(m.text, m.small))
        } else {
            tf(self.kit.fonts, self.kit.m.small)
        };
        self.cmd.spawn((
            Text::new(text),
            font,
            TextColor(ink),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
            Node {
                align_self: AlignSelf::Stretch,
                flex_shrink: 0.,
                min_width: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ));
    }

    fn cell(&mut self, parent: Entity, equipped: bool) -> Entity {
        let m = self.kit.m;
        let tile = self.node(
            parent,
            Node {
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                flex_grow: 1.,
                flex_direction: FlexDirection::Column,
                align_self: AlignSelf::Stretch,
                align_items: AlignItems::Center,
                padding: UiRect::axes(m.px(6.), m.px(8.)),
                row_gap: m.px(3.),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(5.)),
                ..default()
            },
        );
        let (base, edge) = if equipped {
            (Color::srgb(0.14, 0.11, 0.09), tokens::GOLD.with_alpha(0.75))
        } else {
            (Color::srgba(0.018, 0.026, 0.04, 0.72), tokens::BORDER)
        };
        self.cmd
            .entity(tile)
            .insert((Role::Tile, BackgroundColor(base), BorderColor::all(edge)));
        tile
    }
}
