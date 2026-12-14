//! The stage sits behind the sheets. A drag belongs to its original target,
//! so crossing a slider while turning the model never adjusts the character.
use baylee_client_core::Phrase;
use baylee_client_kit::{glyph, px_fixed, tokens};
use baylee_client_table::shellkit::KitHolds;
use baylee_world_client_core::{Phase, WorldClient};
use baylee_world_protocol::NAME_LIMIT;
use bevy::{prelude::*, window::PrimaryWindow};

use super::actions;
use crate::{
    input::{Action, button},
    shell::Canvas,
};

#[derive(Component)]
pub(super) struct Stage;

fn turn(
    drag: On<PointerDrag>,
    client: Option<ResMut<WorldClient>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    holds: Res<KitHolds>,
) {
    let Some(mut client) = client.filter(|c| c.phase == Phase::Editor && !c.deck_builder) else {
        return;
    };
    let Ok(window) = windows.single() else { return };
    // The drag is already routed to this stage by Bevy picking. Requiring
    // keyboard focus would swallow first drags in a passive window on macOS.
    if holds.0
        || !matches!(
            drag.button,
            PointerButton::Primary | PointerButton::Secondary
        )
    {
        return;
    }
    // Scale to the height used by the orthographic portrait lens, independent
    // of physical pixel density and ultrawide aspect ratios.
    let turns = drag.delta.x / (window.height() * 0.75).max(1.);
    if turns.is_finite() && turns != 0. {
        client.preview_yaw =
            (client.preview_yaw + turns * std::f32::consts::TAU).rem_euclid(std::f32::consts::TAU);
    }
}

impl Canvas<'_, '_, '_> {
    pub(super) fn portrait_controls(&mut self, client: &WorldClient) {
        self.cmd
            .spawn((
                Stage,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                Pickable::default(),
                ChildOf(self.root),
            ))
            .observe(turn);

        let m = self.kit.m;
        let creating = client.selected.is_none();
        let (margin, sheet) = self.sheet_extent(true);
        let left = margin + sheet + m.scaled(12.);
        // On narrow windows the right detail panel ends above the controls.
        let right = if creating && self.size.x >= m.scaled(1100.) {
            self.size.x - m.scaled(32.) - m.scaled(294.).min(self.size.x * 0.23)
        } else {
            self.size.x - m.scaled(16.)
        };
        let target_width = if !creating {
            290.
        } else if self.size.x < m.scaled(1100.) {
            248.
        } else {
            460.
        };
        let width = (right - left).max(0.).min(m.scaled(target_width));
        let centre = self.size.x * if creating { 0.53 } else { 0.65 };
        let x = (centre - width * 0.5).max(left).min(right - width);
        let dock = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                bottom: m.px(12.),
                left: px_fixed(x),
                width: px_fixed(width),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(m.px(12.), m.px(8.)),
                row_gap: m.px(4.),
                ..default()
            },
        );
        self.engrave(dock);
        if creating
            && !client.name.trim().is_empty()
            && let Some(reason) = actions::name_error(client)
        {
            // Grow upwards so the field stays under the cursor.
            self.note(dock, self.tr(reason), tokens::DANGER);
        }
        let row = self.row(dock, 6.);
        if creating {
            self.bold(
                row,
                &format!("{}*", self.tr(Phrase::WorldHeroName)),
                tokens::GOLD,
            );
            self.badge(row, &format!("2–{NAME_LIMIT}"), tokens::MUTED);
        }
        self.spacer(row);
        let labels = !creating || width >= m.scaled(352.);
        self.compact(
            row,
            glyph::REFRESH,
            if labels {
                self.tr(Phrase::WorldRotate)
            } else {
                ""
            },
            button("rotate", Action::Rotate),
        );
        self.compact(
            row,
            glyph::MAGNIFIER,
            if labels {
                self.tr(Phrase::ShelfZoom)
            } else {
                ""
            },
            button("zoom", Action::Zoom),
        );
        if creating {
            self.name_field(dock);
        } else {
            self.spacer(row);
        }
    }
}
