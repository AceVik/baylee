//! The stage sits behind the sheets. A drag belongs to its original target,
//! so crossing a slider while turning the model never adjusts the character.
use baylee_client_core::Phrase;
use baylee_client_kit::{controls, glyph, px_fixed, tokens};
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
    outside: Res<baylee_client_table::outside::OuterKeys>,
) {
    let Some(mut client) = client.filter(|c| c.phase == Phase::Editor && !c.deck_builder) else {
        return;
    };
    let Ok(window) = windows.single() else { return };
    // The drag is already routed to this stage by Bevy picking. Requiring
    // keyboard focus would swallow first drags in a passive window on macOS.
    if holds.0
        || outside.report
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
        let (margin, shelf) = self.shelf_extent();
        let width = (self.size.x - 2. * (margin + shelf + m.scaled(10.)))
            .max(0.)
            .min(m.scaled(410.));
        let dock = self.glass(
            self.root,
            Node {
                position_type: PositionType::Absolute,
                bottom: m.px(if self.short_shelves() { 8. } else { 22. }),
                left: px_fixed((self.size.x - width) * 0.5),
                width: px_fixed(width),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(m.px(12.), m.px(if self.short_shelves() { 5. } else { 9. })),
                row_gap: m.px(3.),
                ..default()
            },
        );
        self.engrave(dock);
        let invalid = if creating {
            actions::name_error(client)
        } else {
            None
        };
        let row = self.row(dock, 6.);
        if creating {
            self.bold(
                row,
                &format!("{}*", self.tr(Phrase::WorldHeroName)),
                tokens::GOLD,
            );
            if let Some(reason) = invalid.filter(|&reason| reason != Phrase::WorldHeroRequired) {
                // A long hint grows upward. The field stays under the cursor.
                let label = self.column(row, 0.);
                self.note(label, self.tr(reason), tokens::DANGER);
            } else {
                self.badge(row, &format!("2–{NAME_LIMIT}"), tokens::MUTED);
            }
        }
        self.spacer(row);
        self.tool(
            row,
            glyph::REFRESH,
            Phrase::WorldRotate,
            "rotate",
            Action::Rotate,
        );
        self.tool(
            row,
            glyph::MAGNIFIER,
            Phrase::ShelfZoom,
            "zoom",
            Action::Zoom,
        );
        if creating {
            self.name_field(dock);
        } else {
            self.spacer(row);
        }
        let live = invalid.map_or(controls::Live::Yes, |why| controls::Live::No(self.tr(why)));
        let label = self.tr(Phrase::WorldEnter);
        let enter = controls::wide_button(
            self.cmd,
            self.kit,
            label,
            controls::Weight::Primary,
            live,
            None,
            button("enter", Action::Enter),
        );
        self.cmd.entity(dock).add_child(enter);
    }
}
