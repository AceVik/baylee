//! Inventory and merchants use the same bag slots, prices, hover details
//! and realm-confirmed loadout. Only the sale selection is a local draft.
mod bags;
pub(super) mod details;
mod gestures;
mod merchant;
mod portrait;
mod sale;
#[cfg(test)]
mod tests;

use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_world_protocol::{Character, Item, Npc, Slot, Snapshot};
use bevy::{
    prelude::*,
    ui::{ColorStop, LinearGradient},
};

pub(crate) use details::Preview;
pub(crate) use gestures::{BagGesture, BagPlugin};
pub(crate) use sale::{Sale, Selection, has_consumable};

use crate::{
    input::{Action, button},
    projection::{SLOTS, ancestry, npc, words},
    shell::Canvas,
};

pub(crate) fn shopping(view: &Snapshot, dialogue: Option<u16>) -> bool {
    dialogue
        .and_then(|id| npc(view, id))
        .is_some_and(|speaker| !speaker.offers.is_empty())
}

fn worn(me: &Character, slot: Slot) -> Option<Item> {
    me.equipped.iter().copied().find(|gear| gear.slot() == slot)
}

/// Low-contrast glass behind an item outline. Keep the brightest color on
/// the socket and the actionable text.
pub(super) fn item_panel(tint: Color) -> (BackgroundGradient, BorderColor) {
    (
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::percent(tint.with_alpha(0.13), 0.),
            ColorStop::percent(tokens::OPAQUE.with_alpha(0.58), 52.),
            ColorStop::percent(tokens::OPAQUE.with_alpha(0.90), 100.),
        ])),
        BorderColor {
            top: tint.with_alpha(0.44),
            right: tint.with_alpha(0.18),
            bottom: tint.with_alpha(0.18),
            left: tint.with_alpha(0.48),
        },
    )
}

impl Canvas<'_, '_, '_> {
    pub(super) fn inventory(&mut self, view: &Snapshot) {
        let (character, bag) = self.two_panes(&view.me, None);
        self.section(
            character,
            self.tr(Phrase::WorldEquipment),
            &format!("{} / {}", view.me.equipped.len(), SLOTS.len()),
        );
        self.paper_doll(character, &view.me);
        self.rule(character);
        self.loadout(character, view);
        self.record(character, &view.me);
        self.bags(bag, &view.me, None);
        self.rule(bag);
        self.note(bag, self.tr(Phrase::WorldBagHelp), tokens::INK);
        self.note(bag, self.tr(Phrase::WorldBagSplit), tokens::SILVER);
    }

    /// Keep close, purse and merchant identity fixed while long quest
    /// conversations or an unusually large shop scroll under the header.
    fn two_panes(&mut self, me: &Character, merchant: Option<&Npc>) -> (Entity, Entity) {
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
        self.inventory_header(pane, me, merchant);
        self.rule(pane);
        let body = self.scroller(pane);
        let panes = self.node(
            body,
            Node {
                flex_shrink: 0.,
                align_items: AlignItems::FlexStart,
                column_gap: m.px(20.),
                ..default()
            },
        );
        let left = self.node(
            panes,
            Node {
                width: Val::Percent(if merchant.is_some() { 50. } else { 39. }),
                min_width: px_fixed(0.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                row_gap: m.px(8.),
                ..default()
            },
        );
        (left, self.column(panes, 10.))
    }

    fn inventory_header(&mut self, pane: Entity, me: &Character, merchant: Option<&Npc>) {
        let row = self.row(pane, 12.);
        let m = self.kit.m;
        if let Some(seller) = merchant {
            self.icon(row, glyph::COINS, m.h1, tokens::GOLD);
            self.title(row, words(&seller.name, self.lang()));
            self.spacer(row);
        } else {
            self.icon(row, glyph::SHIELD, m.h1, tokens::GOLD);
            self.title(row, self.tr(Phrase::WorldCharacter));
            let identity = self.column(row, 0.);
            self.bold(identity, &me.name, tokens::INK);
            self.note(
                identity,
                self.tr(ancestry(me.appearance.people)),
                tokens::GOLD,
            );
            self.inventory_portals(row);
        }
        let balance = self.node(
            row,
            Node {
                align_items: AlignItems::Center,
                column_gap: m.px(7.),
                padding: UiRect::axes(m.px(10.), m.px(5.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(5.)),
                flex_shrink: 0.,
                ..default()
            },
        );
        self.cmd.entity(balance).insert(item_panel(tokens::GOLD));
        self.icon(balance, glyph::COINS, m.text, tokens::GOLD);
        let purse = format!("{} {}", me.gold, self.tr(Phrase::EchoesGold));
        self.badge(balance, &purse, tokens::GOLD);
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
}
