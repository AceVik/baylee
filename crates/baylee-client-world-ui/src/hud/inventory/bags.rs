//! Separately framed, numbered bags. Slot identity stays the same in
//! the shop, on the character sheet and in move, split and sale requests.
use baylee_client_core::Phrase;
use baylee_client_kit::{Role, glyph, px_fixed, tokens};
use baylee_world_protocol::{Character, Command as Intent, Item, POUCH_SIZE, Stack};
use bevy::{
    prelude::*,
    ui::{ColorStop, LinearGradient},
};

use super::{Sale, details::Preview, gestures::Cell, item_panel, sale::Goods};
use crate::{
    input::{Action, button, choice},
    projection::{item_name, rarity_color},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    #[allow(
        clippy::too_many_lines,
        reason = "the bag grid and its slots, drawn in one pass"
    )]
    pub(super) fn bags(&mut self, parent: Entity, me: &Character, npc: Option<u16>) {
        let m = self.kit.m;
        let slots = me.bag_slots();
        let occupied = slots.iter().flatten().count();
        self.section(
            parent,
            self.tr(Phrase::WorldBag),
            &format!("{occupied} / {}", slots.len()),
        );
        let width = (0.96 * self.size.x / m.factor).min(1208.) - 62.;
        let space = width * if npc.is_some() { 0.5 } else { 0.61 } - 20.;
        let together = space >= 470. && slots.len() > POUCH_SIZE;
        let side = if together {
            ((space - 104.) / 8.).clamp(44., 72.)
        } else {
            ((space - 46.) / 4.).clamp(44., 72.)
        };
        let column = self.column(parent, 8.);
        let mut rack = column;
        for (number, page) in slots.chunks(POUCH_SIZE).enumerate() {
            if together && number % 2 == 0 {
                rack = self.row(column, 12.);
            }
            let bag = self.bag_frame(rack, side);
            self.bag_heading(bag, number + 1, page.iter().flatten().count());
            for (line, row) in page.chunks(4).enumerate() {
                let items = self.row(bag, 6.);
                for (column, &stack) in row.iter().enumerate() {
                    let i = number * POUCH_SIZE + line * 4 + column;
                    let slot = u8::try_from(i).expect("bounded bag");
                    let cell = Cell::Bag { slot, stack };
                    let tile = self.bag_cell(items, side, cell);
                    let Some(stack) = stack else { continue };
                    self.cmd.entity(tile).insert(Preview::Bag {
                        stack,
                        selling: npc.is_some(),
                    });
                    if let Some(npc) = npc {
                        let goods = Goods::Stack {
                            slot,
                            stack,
                            count: 1,
                        };
                        let selected = self.selection.sale.is_some_and(
                            |sale| matches!(sale.goods, Goods::Stack{slot:at,..} if at == slot),
                        );
                        self.cmd.entity(tile).insert(choice(
                            "bag-item",
                            slot,
                            selected,
                            Action::Sale(Sale { npc, goods }),
                        ));
                        if selected {
                            self.cmd.entity(tile).insert(BorderColor::all(tokens::GOLD));
                        }
                    } else if let Some(intent) = cell.equip() {
                        // Only the first copy of a template receives its
                        // catalogue shortcut. Extra drops keep slot identity.
                        if me.equipped.contains(&stack.item)
                            || slots[..i]
                                .iter()
                                .flatten()
                                .any(|other| other.item == stack.item)
                        {
                            self.cmd.entity(tile).insert(choice(
                                "bag-item",
                                slot,
                                false,
                                Action::Send(intent),
                            ));
                        } else {
                            self.equipment_button(tile, stack.item, cell);
                        }
                    } else if let Some((slot, item)) = cell.consume() {
                        let selected = self.selection.consumable == Some((slot, item));
                        self.cmd.entity(tile).insert(choice(
                            "bag-item",
                            slot,
                            selected,
                            Action::SelectConsumable { slot, item },
                        ));
                        if selected {
                            self.cmd.entity(tile).insert(BorderColor::all(tokens::GOLD));
                        }
                    }
                }
            }
        }
        let money = self.row(parent, 6.);
        self.spacer(money);
        self.bold(money, &me.gold.to_string(), tokens::GOLD);
        let coin = self.node(
            money,
            Node {
                width: m.px(29.),
                height: m.px(29.),
                flex_shrink: 0.,
                ..default()
            },
        );
        let label = AccessibleLabel::new(self.tr(Phrase::EchoesGold));
        self.cmd.entity(coin).insert((crate::AdventureCoin, label));
        if npc.is_none()
            && let Some((slot, item)) = self.selection.consumable
        {
            let row = self.row(parent, 8.);
            self.bold(row, self.tr(item_name(item)), tokens::INK);
            if me.current_life() < me.max_life() {
                self.submit(
                    row,
                    self.tr(Phrase::WorldBagUseSupply),
                    button("bag-consume", Action::Send(Intent::Consume { slot, item })),
                );
            } else {
                self.note(row, self.tr(Phrase::WorldBagLifeFull), tokens::SILVER);
            }
        }
    }

    fn bag_heading(&mut self, bag: Entity, number: usize, count: usize) {
        let m = self.kit.m;
        let row = self.row(bag, 8.);
        self.icon(row, glyph::ZONES, m.small, tokens::BRONZE);
        let name = Phrase::WorldPouch.fill(self.lang(), &[&number.to_string()]);
        self.cmd.spawn((
            Text::new(name),
            baylee_client_kit::fonts::tf_bold(self.kit.fonts, m.text),
            TextColor(tokens::GOLD),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(row),
        ));
        self.spacer(row);
        self.badge(row, &format!("{count} / {POUCH_SIZE}"), tokens::SILVER);
        self.rule(bag);
    }

    pub(super) fn equipment_button(&mut self, entity: Entity, item: Item, cell: Cell) {
        let Some(request) = cell.equip() else { return };
        let index = (0u8..)
            .zip(Item::ALL)
            .find(|(_, key)| *key == item)
            .expect("catalogue item")
            .0;
        self.cmd
            .entity(entity)
            .insert(choice("equipment", index, false, Action::Send(request)));
    }

    fn bag_frame(&mut self, parent: Entity, side: f32) -> Entity {
        let m = self.kit.m;
        let bag = self.node(
            parent,
            Node {
                flex_grow: 1.,
                // Four cells, three six-pixel gutters, padding and rim.
                // Keep the frame at full width during text measurement.
                min_width: m.px(side * 4. + 38.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: m.px(6.),
                padding: UiRect::all(m.px(9.)),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(13.)),
                ..default()
            },
        );
        self.cmd.entity(bag).insert((
            BackgroundGradient::from(LinearGradient::to_bottom(vec![
                ColorStop::percent(Color::srgba(0.25, 0.20, 0.15, 0.56), 0.),
                ColorStop::percent(Color::srgba(0.075, 0.10, 0.13, 0.60), 21.),
                ColorStop::percent(Color::srgba(0.025, 0.045, 0.063, 0.85), 100.),
            ])),
            BorderColor::all(tokens::BRONZE.with_alpha(0.34)),
        ));
        bag
    }

    fn bag_cell(&mut self, row: Entity, side: f32, cell: Cell) -> Entity {
        let m = self.kit.m;
        let tile = self.node(
            row,
            Node {
                width: m.px(side),
                height: m.px(side),
                border: UiRect::all(px_fixed(1.5)),
                border_radius: BorderRadius::all(m.px(12.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.,
                ..default()
            },
        );
        self.cmd.entity(tile).insert((
            cell,
            Role::Tile,
            Pickable::default(),
            BackgroundColor(Color::srgba(0.019, 0.035, 0.053, 0.72)),
            BorderColor {
                top: Color::srgb(0.015, 0.013, 0.019),
                bottom: Color::srgb(0.282, 0.228, 0.181),
                left: Color::srgb(0.050, 0.048, 0.052),
                right: Color::srgb(0.192, 0.151, 0.119),
            },
        ));
        if let Cell::Bag {
            stack: Some(stack), ..
        } = cell
        {
            self.cmd
                .entity(tile)
                .insert(item_panel(rarity_color(stack.item.rarity())));
            self.item_art(tile, stack.item, side - 6., true);
            if stack.item.stackable() {
                self.stack_label(tile, stack);
            }
        }
        tile
    }

    fn stack_label(&mut self, parent: Entity, stack: Stack) {
        let m = self.kit.m;
        let badge = self.node(
            parent,
            Node {
                position_type: PositionType::Absolute,
                right: m.px(1.),
                bottom: m.px(1.),
                padding: UiRect::horizontal(m.px(4.)),
                border_radius: BorderRadius::all(m.px(9.)),
                ..default()
            },
        );
        self.cmd
            .entity(badge)
            .insert(BackgroundColor(tokens::OPAQUE.with_alpha(0.96)));
        self.badge(badge, &stack.count.to_string(), tokens::INK);
    }
}
