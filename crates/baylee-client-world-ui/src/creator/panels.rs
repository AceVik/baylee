//! The same pair of shelves frames creation, the magnifier and selection.
//! All three leave an uninterrupted drag target in front of the camera.
use baylee_client_core::Phrase;
use baylee_client_kit::{
    Role, controls, fonts::tf_serif, glyph, px_fixed, scroll::WheelScrolls, tokens,
};
use bevy::prelude::*;

use crate::{
    input::{Action, button},
    shell::Canvas,
};

impl Canvas<'_, '_, '_> {
    pub(super) fn shelf_extent(&self) -> (f32, f32) {
        let m = self.kit.m;
        let edge = (self.size.x * 0.02).min(m.scaled(54.));
        let width = m.scaled(450.).min(self.size.x * 0.315);
        (edge, width)
    }

    pub(super) fn short_shelves(&self) -> bool {
        self.size.y < self.kit.m.scaled(830.)
    }

    pub(super) fn shelf(&mut self, left: bool) -> Entity {
        self.side_panel(left, 886.)
    }

    pub(super) fn roster_shelf(&mut self, left: bool) -> Entity {
        self.side_panel(left, 620.)
    }

    fn side_panel(&mut self, left: bool, max_height: f32) -> Entity {
        let m = self.kit.m;
        let (edge, width) = self.shelf_extent();
        let short = self.short_shelves();
        let height = (self.size.y - m.scaled(90.)).clamp(m.hit * 3., m.scaled(max_height));
        // Reserve room for the shell's audio, settings and exit controls.
        let top = ((self.size.y - height) / 2.).max(m.hit + m.scaled(32.));
        let pane = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                left: if left { px_fixed(edge) } else { Val::Auto },
                right: if left { Val::Auto } else { px_fixed(edge) },
                top: px_fixed(top),
                width: px_fixed(width),
                height: px_fixed(height),
                flex_direction: FlexDirection::Column,
                row_gap: m.px(if short { 3. } else { 9. }),
                padding: UiRect::axes(
                    m.px(if width < m.scaled(380.) {
                        7.
                    } else if short {
                        12.
                    } else {
                        17.
                    }),
                    m.px(if short { 8. } else { 15. }),
                ),
                ..default()
            },
        );
        self.engrave(pane);
        self.cmd
            .entity(pane)
            .insert(crate::shell::motion::Piece::Side(left));
        pane
    }

    pub(super) fn shelf_heading(&mut self, pane: Entity, icon: char, title: Phrase) -> Entity {
        let m = self.kit.m;
        let row = self.node(
            pane,
            Node {
                min_height: px_fixed(m.hit),
                column_gap: m.px(8.),
                align_items: AlignItems::Center,
                flex_shrink: 0.,
                ..default()
            },
        );
        self.icon(row, icon, m.text, tokens::GOLD);
        self.cmd.spawn((
            Text::new(self.tr(title)),
            tf_serif(self.kit.fonts, m.head, 640),
            TextColor(tokens::INK),
            Node {
                min_width: px_fixed(0.),
                flex_grow: 1.,
                flex_basis: px_fixed(0.),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(row),
        ));
        self.rule(pane);
        row
    }

    pub(super) fn shelf_body(&mut self, pane: Entity, gap: f32, remember: bool) -> Entity {
        // Only one scroller owns the shell's restored position. Keep the
        // origin at the top when switching between peoples or heroes.
        let m = self.kit.m;
        if remember {
            let body = self.scroller(pane);
            self.cmd
                .entity(body)
                .entry::<Node>()
                .and_modify(move |mut node| {
                    node.padding = UiRect::all(m.px(3.));
                    node.row_gap = m.px(gap);
                });
            return body;
        }
        let view = self
            .cmd
            .spawn((
                Role::Scroll,
                WheelScrolls,
                ScrollPosition::default(),
                Node {
                    flex_grow: 1.,
                    min_height: px_fixed(0.),
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                ChildOf(pane),
                Pickable::default(),
            ))
            .id();
        self.node(
            view,
            Node {
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(m.px(3.)),
                row_gap: m.px(gap),
                ..default()
            },
        )
    }

    pub(super) fn tool(
        &mut self,
        row: Entity,
        icon: char,
        label: Phrase,
        id: &'static str,
        action: Action,
    ) {
        let label = self.tr(label);
        let control = controls::button_compact(
            self.cmd,
            self.kit,
            Some(icon),
            "",
            controls::Weight::Secondary,
            controls::Live::Yes,
            button(id, action),
        );
        self.cmd.entity(control).insert((
            ChildOf(row),
            AccessibleLabel::new(label),
            controls::FocusTooltip,
        ));
        controls::attach_tooltip(self.cmd, control, self.kit, label);
    }

    pub(super) fn origin_heading(&mut self, pane: Entity, allow_return: bool) {
        let row = self.shelf_heading(pane, glyph::SUN, Phrase::WorldCreate);
        if allow_return {
            self.compact(
                row,
                glyph::ARROW_LEFT,
                self.tr(Phrase::WorldRoster),
                button("hero-roster", Action::Creator(super::Pick::Roster)),
            );
        }
    }
}
