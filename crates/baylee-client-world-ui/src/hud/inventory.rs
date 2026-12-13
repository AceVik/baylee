//! Both rows read the realm's confirmed character. An equipped piece
//! still belongs to the pack, with its one action switched to unequip.

use baylee_client_core::Phrase;
use baylee_client_kit::{Role, fonts::tf, glyph, px_fixed, tokens};
use baylee_world_protocol::{Command as Intent, Item, Snapshot};
use bevy::prelude::*;

use crate::{
    input::{Action, choice},
    projection::{SLOTS, ancestry, item_name, local_offer, slot_name, words},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn inventory(&mut self, view: &Snapshot) {
        let body = self.detail(glyph::SHIELD, self.tr(Phrase::WorldCharacter));
        self.character(body, view);
        self.loadout(body, view);
        self.section(
            body,
            self.tr(Phrase::WorldEquipment),
            &format!("{} / {}", view.me.equipped.len(), SLOTS.len()),
        );
        let gear = self.row(body, 8.);
        self.section(
            body,
            self.tr(Phrase::WorldBag),
            &format!("{} / {}", view.me.inventory.len(), SLOTS.len()),
        );
        let pack = self.row(body, 8.);
        for (index, item) in (0u8..).zip(SLOTS) {
            let equipped = view.me.equipped.contains(&item);
            self.slot(gear, item, equipped);
            self.possession(pack, view, item, index, equipped);
        }
    }

    fn character(&mut self, parent: Entity, view: &Snapshot) {
        let me = &view.me;
        let row = self.row(parent, 12.);
        self.portrait(row, me.appearance.people, 78.);
        let identity = self.column(row, 2.);
        self.title(identity, self.player_name(view));
        self.note(
            identity,
            self.tr(ancestry(me.appearance.people)),
            tokens::GOLD,
        );
        let record = self.row(identity, 6.);
        self.icon(record, glyph::TROPHY, self.kit.m.small, tokens::GOLD);
        let wins = format!("{}  {}", self.tr(Phrase::EchoesVictories), me.victories);
        self.badge(record, &wins, tokens::INK);
        self.icon(record, glyph::LOG, self.kit.m.small, tokens::GOLD);
        let quests = format!(
            "{}  {}",
            self.tr(Phrase::WorldCompletedQuests),
            me.completed.len()
        );
        let count = self.column(record, 0.);
        self.note(count, &quests, tokens::INK);
    }

    fn slot(&mut self, parent: Entity, item: Item, equipped: bool) {
        let tile = self.cell(parent, FlexDirection::Row, equipped);
        if equipped {
            self.item_art(tile, item, 44., true);
        } else {
            self.empty_slot(tile, item, 44.);
        }
        let desc = self.column(tile, 0.);
        self.note(desc, self.tr(slot_name(item)), tokens::INK);
        let (status, ink) = if equipped {
            (Phrase::WorldEquipped, tokens::GAIN)
        } else {
            (Phrase::WorldEmpty, tokens::MUTED)
        };
        self.note(desc, self.tr(status), ink);
    }

    fn possession(
        &mut self,
        parent: Entity,
        view: &Snapshot,
        item: Item,
        index: u8,
        equipped: bool,
    ) {
        let owned = view.me.inventory.contains(&item);
        let tile = self.cell(parent, FlexDirection::Column, equipped);
        let size = if self.size.y < self.kit.m.scaled(800.) {
            66.
        } else {
            96.
        };
        self.item_art(tile, item, size, owned);
        self.pack_label(tile, self.tr(item_name(item)), tokens::INK);
        let bonus = if owned { tokens::GAIN } else { tokens::MUTED };
        self.pack_label(tile, self.tr(Phrase::WorldBonus), bonus);
        if !owned {
            if let Some((merchant, price)) = local_offer(view, item) {
                self.pack_label(tile, words(&merchant.name, self.lang()), tokens::INK);
                let price = format!("{price} {}", self.tr(Phrase::EchoesGold));
                self.pack_label(tile, &price, tokens::GOLD);
            } else {
                self.pack_label(tile, self.tr(Phrase::WorldEmpty), tokens::MUTED);
            }
            return;
        }
        let (label, icon) = if equipped {
            (Phrase::WorldUnequip, glyph::MINUS)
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

    // Let each line use the whole inner width of its cell. Centred labels
    // with an intrinsic width could collapse to zero under the artwork.
    fn pack_label(&mut self, tile: Entity, text: &str, ink: Color) {
        self.cmd.spawn((
            Text::new(text),
            tf(self.kit.fonts, self.kit.m.small),
            TextColor(ink),
            TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
            Node {
                align_self: AlignSelf::Stretch,
                flex_shrink: 0.,
                min_width: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(tile),
        ));
    }

    fn cell(&mut self, parent: Entity, direction: FlexDirection, equipped: bool) -> Entity {
        let m = self.kit.m;
        let tile = self.node(
            parent,
            Node {
                flex_basis: px_fixed(0.),
                min_width: px_fixed(0.),
                flex_grow: 1.,
                flex_direction: direction,
                align_self: AlignSelf::Stretch,
                align_items: AlignItems::Center,
                padding: UiRect::all(m.px(7.)),
                column_gap: m.px(8.),
                row_gap: m.px(4.),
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
