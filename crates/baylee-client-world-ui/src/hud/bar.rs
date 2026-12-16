//! A single baseline for the field controls. Every slot follows the same
//! scale so the six bag sockets cannot migrate off the edge of the window.
mod progress;
use bevy::picking::hover::PickingInteraction;

use crate::{
    input::{Action, PORTAL_SHORTCUT, Panel, button, choice},
    projection::item_name,
    shell::Canvas,
};
use baylee_client_core::Phrase;
use baylee_client_kit::{controls, feel::Feel, glyph, px_fixed, tokens};
use baylee_world_protocol::{Command as Intent, POUCH_LIMIT, POUCH_SIZE, Snapshot, Zone};
use bevy::prelude::*;

impl Canvas<'_, '_, '_> {
    pub(super) fn action_bar(&mut self, view: &Snapshot) {
        let m = self.kit.m;
        // Six controls on the left, nine in the middle and six bags.
        let side = m.scaled(56.).min(self.size.x / 32.);
        // Let content, including the real gold balance, size the strip.
        // Fixed seams avoid pushing the groups apart on a wide viewport.
        let frame = self.node(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                bottom: px_fixed(0.),
                padding: UiRect::axes(px_fixed(side * 0.60), m.px(9.)),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(7.),
                ..default()
            },
        );
        self.cmd
            .entity(frame)
            .insert((Pickable::default(), Name::new("Adventure · action bar")));
        let trim = self.node(
            frame,
            Node {
                position_type: PositionType::Absolute,
                top: px_fixed(0.),
                left: px_fixed(0.),
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        );
        self.cmd.entity(trim).insert(crate::AdventureFrame);
        let extent = side * 3.15;
        for right in [false, true] {
            let at = px_fixed(side * 0.42 - extent);
            let wing = self.node(
                frame,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px_fixed(0.),
                    left: if right { Val::Auto } else { at },
                    right: if right { at } else { Val::Auto },
                    width: px_fixed(extent),
                    height: Val::Percent(94.),
                    ..default()
                },
            );
            self.cmd.entity(wing).insert(ImageNode {
                flip_x: right,
                ..ImageNode::new(self.art.wing.clone())
            });
        }
        self.progress(frame, view);
        let row = self.node(
            frame,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px_fixed(side * 0.28),
                ..default()
            },
        );
        let left = self.row(row, 5.);
        self.quick_decks(&view.me, left, side);
        self.supplies(left, view, side);
        let menu = self.row(row, 5.);
        self.navigation(menu, side);
        self.pouches(row, view, side);
    }

    pub(super) fn socket(&mut self, parent: Entity, side: f32, selected: bool) -> Entity {
        let fill = if selected {
            Color::srgba(0.37, 0.19, 0.06, 0.88)
        } else {
            Color::srgba(0.018, 0.046, 0.078, 0.52)
        };
        let edge = if selected {
            tokens::GOLD
        } else {
            Color::srgba(0.64, 0.57, 0.43, 0.68)
        };
        let socket = self.node(
            parent,
            Node {
                width: px_fixed(side),
                height: px_fixed(side),
                flex_shrink: 0.,
                border: UiRect::all(px_fixed(if selected { 2. } else { 1. })),
                border_radius: BorderRadius::all(px_fixed(side * 0.36)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.cmd.entity(socket).insert((
            Pickable::default(),
            PickingInteraction::default(),
            BackgroundColor(fill),
            BorderColor {
                top: edge,
                left: edge.with_alpha(0.48),
                right: edge.with_alpha(0.48),
                bottom: edge.with_alpha(0.32),
            },
            Feel::rising_to(fill, Color::srgb(0.24, 0.22, 0.18)),
        ));
        socket
    }

    // Each tile has a two-pixel inset to keep neighbouring art out of the
    // bilinear filter. All sixteen faces share one GPU image.
    pub(super) fn painting(&mut self, socket: Entity, index: u8, lit: bool) {
        let tile = 1254. / 4.;
        let x = f32::from(index % 4) * tile;
        let y = f32::from(index / 4) * tile;
        let art = self.node(
            socket,
            Node {
                width: Val::Percent(88.),
                height: Val::Percent(88.),
                border_radius: BorderRadius::all(Val::Percent(32.)),
                ..default()
            },
        );
        self.cmd.entity(art).insert(ImageNode {
            rect: Some(Rect::new(x + 2., y + 2., x + tile - 2., y + tile - 2.)),
            color: if lit {
                Color::WHITE
            } else {
                Color::srgb(0.61, 0.61, 0.64)
            },
            ..ImageNode::new(self.art.actions.clone())
        });
    }

    pub(super) fn slot_hint(&mut self, face: Entity, hint: &str) {
        self.cmd.entity(face).insert((
            AccessibleLabel::new(hint.to_owned()),
            controls::FocusTooltip,
        ));
        controls::attach_tooltip(self.cmd, face, self.kit, hint);
    }

    fn navigation(&mut self, row: Entity, side: f32) {
        let music = if self.music {
            Phrase::MusicPlaying
        } else {
            Phrase::MusicSilent
        };
        for (tile, (stop, label, action)) in (6u8..).zip([
            (
                "hero-sheet",
                Phrase::WorldCharacter,
                Action::Open(Panel::Inventory),
            ),
            (
                "growth",
                Phrase::GrowthTitle,
                Action::Open(Panel::Growth(default())),
            ),
            ("journal", Phrase::WorldQuest, Action::Open(Panel::Journal)),
            ("party", Phrase::WorldParty, Action::Open(Panel::Party)),
            ("guild", Phrase::GuildTitle, Action::Open(Panel::Guild)),
            ("friends", Phrase::ActFriends, Action::Open(Panel::Friends)),
            ("market", Phrase::WorldMarket, Action::Open(Panel::Market)),
            ("music", music, Action::Music),
            (
                "menu",
                Phrase::WorldMenu,
                Action::Menu(crate::menu::Page::Home),
            ),
        ]) {
            let face = self.socket(row, side, false);
            self.painting(face, tile, action != Action::Music || self.music);
            let name = self.tr(label);
            let hint = match action {
                Action::Open(panel) => format!("{name} · {}", panel.shortcut()),
                Action::Menu(_) => format!("{name} · Esc"),
                _ => name.to_owned(),
            };
            self.cmd.entity(face).insert(button(stop, action));
            self.slot_hint(face, &hint);
        }
    }

    fn supplies(&mut self, row: Entity, view: &Snapshot, side: f32) {
        let me = &view.me;
        let portal = self.socket(row, side, false);
        let active = me.zone != Zone::Town || me.portal.is_some();
        let title = if me.zone == Zone::Town && active {
            Phrase::WorldReturnPortal
        } else {
            Phrase::WorldTownPortal
        };
        self.painting(portal, 4, active);
        if active {
            self.cmd
                .entity(portal)
                .insert(button("town-portal", Action::Portal));
        }
        self.slot_hint(portal, &format!("{} · {PORTAL_SHORTCUT}", self.tr(title)));
        let heal = self.socket(row, side, false);
        let wounded = me.current_life() < me.max_life();
        let mut hint = self.tr(Phrase::WorldBagUseSupply).to_owned();
        if let Some((index, stack)) = me
            .bag_slots()
            .into_iter()
            .enumerate()
            .find_map(|(i, cell)| cell.filter(|s| s.item.healing().is_some()).map(|s| (i, s)))
        {
            let item = stack.item;
            self.painting(heal, 5, wounded);
            hint = format!("{hint} · {} ×{}", self.tr(item_name(item)), stack.count);
            if wounded {
                self.cmd.entity(heal).insert(button(
                    "quick-heal",
                    Action::Send(Intent::Consume {
                        slot: index as u8,
                        item,
                    }),
                ));
            } else {
                hint.push_str(" · ");
                hint.push_str(self.tr(Phrase::WorldBagLifeFull));
            }
        } else {
            self.painting(heal, 5, false);
        }
        self.slot_hint(heal, &hint);
    }

    fn pouches(&mut self, row: Entity, view: &Snapshot, side: f32) {
        let m = self.kit.m;
        let group = self.row(row, 6.);
        let bags = self.row(group, 5.);
        let slots = view.me.bag_slots();
        for index in (0..POUCH_LIMIT).rev() {
            let face = self.socket(bags, side, false);
            if let Some(pouch) = slots.chunks(POUCH_SIZE).nth(index) {
                self.painting(face, 15, true);
                let action = Action::Open(Panel::Inventory);
                if index == 0 {
                    self.cmd.entity(face).insert(button("inventory", action));
                } else {
                    self.cmd
                        .entity(face)
                        .insert(choice("pouch", index as u8, false, action));
                }
                let occupied = pouch.iter().flatten().count();
                self.slot_hint(
                    face,
                    &format!(
                        "{} {} · {occupied}/{POUCH_SIZE} · I",
                        self.tr(Phrase::WorldBag),
                        index + 1
                    ),
                );
            } else {
                self.icon(
                    face,
                    glyph::PLUS,
                    side * 0.25,
                    tokens::SILVER.with_alpha(0.38),
                );
            }
        }
        let money = self.row(group, 4.);
        let coin = self.node(
            money,
            Node {
                width: m.px(31.),
                height: m.px(31.),
                ..default()
            },
        );
        self.cmd.entity(coin).insert(crate::AdventureCoin);
        self.bold(money, &view.me.gold.to_string(), tokens::GOLD);
    }
}
