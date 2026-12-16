//! The world renderer keeps the hero animated under a private camera.
//! Portrait and inventory read the same authoritative equipment list.

use baylee_client_core::Phrase;
use baylee_client_kit::{fonts::tf, px_fixed, tokens};
use baylee_world_protocol::{Character, Slot};
use bevy::{
    prelude::*,
    ui::{ColorStop, RadialGradient, RadialGradientShape, UiPosition},
};

use super::{details::Preview, gestures::Cell, worn};
use crate::{
    projection::{SLOTS, slot_name},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn paper_doll(&mut self, parent: Entity, me: &Character) {
        let m = self.kit.m;
        let height = if self.size.y < m.scaled(800.) {
            338.
        } else {
            390.
        };
        let stage = self.node(
            parent,
            Node {
                flex_grow: 1.,
                min_height: m.px(height),
                border: UiRect::all(px_fixed(1.)),
                border_radius: BorderRadius::all(m.px(6.)),
                ..default()
            },
        );
        self.cmd.entity(stage).insert((
            BorderColor {
                top: tokens::GOLD.with_alpha(0.40),
                bottom: tokens::BRONZE.with_alpha(0.32),
                ..BorderColor::all(tokens::BORDER)
            },
            BackgroundGradient::from(RadialGradient::new(
                UiPosition::CENTER.at_y(Val::Percent(36.)),
                RadialGradientShape::Ellipse(Val::Percent(55.), Val::Percent(75.)),
                vec![
                    ColorStop::percent(Color::srgba(0.40, 0.32, 0.22, 0.93), 0.),
                    ColorStop::percent(Color::srgba(0.11, 0.20, 0.24, 0.85), 57.),
                    ColorStop::percent(tokens::OPAQUE.with_alpha(0.92), 100.),
                ],
            )),
        ));
        self.slot_column(stage, me, &SLOTS[..3]);
        let figure = self.node(
            stage,
            Node {
                flex_grow: 1.,
                min_width: px_fixed(0.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        );
        self.cmd
            .entity(figure)
            .insert((Cell::Portrait, Pickable::default()));
        if let Some(image) = self.character_portrait {
            self.cmd.spawn((
                ImageNode::new(image.clone()),
                Node {
                    width: m.px(height * 360. / 620.),
                    max_width: Val::Percent(100.),
                    aspect_ratio: Some(360. / 620.),
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(figure),
            ));
        } else {
            self.portrait(figure, me.appearance.people, 138.);
        }
        self.slot_column(stage, me, &SLOTS[3..]);
    }

    fn slot_column(&mut self, parent: Entity, me: &Character, slots: &[Slot]) {
        let m = self.kit.m;
        let rack = self.node(
            parent,
            Node {
                width: Val::Percent(22.),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceEvenly,
                row_gap: m.px(8.),
                padding: UiRect::vertical(m.px(8.)),
                ..default()
            },
        );
        for &slot in slots {
            let mount = self.node(
                rack,
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: m.px(3.),
                    ..default()
                },
            );
            let item = worn(me, slot);
            let cell = Cell::Worn { slot, item };
            self.cmd
                .entity(mount)
                .insert((cell, Pickable::default(), Preview::Worn(slot, item)));
            let (label, ink) = if let Some(gear) = item {
                self.item_art(mount, gear, 58., true);
                self.equipment_button(mount, gear, cell);
                (Phrase::WorldEquipped, tokens::GAIN)
            } else {
                self.empty_slot(mount, slot, 58.);
                (Phrase::WorldEmpty, tokens::MUTED)
            };
            for (phrase, color) in [(slot_name(slot), tokens::INK), (label, ink)] {
                self.cmd.spawn((
                    Text::new(self.tr(phrase)),
                    tf(self.kit.fonts, m.small),
                    TextColor(color),
                    TextLayout::new(Justify::Center, bevy::text::LineBreak::WordOrCharacter),
                    Node {
                        align_self: AlignSelf::Stretch,
                        flex_shrink: 0.,
                        min_width: px_fixed(0.),
                        ..default()
                    },
                    Pickable::IGNORE,
                    ChildOf(mount),
                ));
            }
        }
    }
}
