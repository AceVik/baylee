//! Budget the space available for cards. Keep continuous panel and camera
//! motion out of the layout solver: a pan must never re-seat a player.

use super::{Arrangement, Canvas, Duel, TableLayout};
use crate::hud::{DrawerRoot, LogPanel, MenuPanel, PlayersStrip, StackPanel, TrayPanel};
use baylee_client_core::{BoardModel, layout::Seat, tableview::TableFrame};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[cfg(test)]
mod tests;

type Panel = Or<(
    With<DrawerRoot>,
    With<StackPanel>,
    With<MenuPanel>,
    With<TrayPanel>,
    With<LogPanel>,
    With<PlayersStrip>,
)>;

type PanelGeometry = (
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static Visibility,
    Has<DrawerRoot>,
    Has<StackPanel>,
    Has<PlayersStrip>,
);

/// Absolute HUD panels only. In particular a preview or ability bubble is
/// attached to the card under the pointer and must never move its anchor.
#[derive(SystemParam)]
pub struct TableSpace<'w, 's> {
    panels: Query<'w, 's, PanelGeometry, Panel>,
    time: Option<Res<'w, Time<Real>>>,
    stack: Local<'s, StackSpace>,
}

#[derive(Default)]
struct StackSpace {
    age: f32,
    width: f32,
}

impl StackSpace {
    /// A spell resolving immediately should not send the camera in and
    /// back out. Keep the reservation through brief gaps in a long chain.
    fn update(&mut self, width: f32, dt: f32) -> f32 {
        const DWELL: f32 = 0.18;
        if width > 0. {
            self.age = (self.age + dt).min(DWELL);
            if self.age >= DWELL {
                self.width = width;
            }
        } else {
            self.age = (self.age - dt).max(0.);
            if self.age <= 0. {
                self.width = 0.;
            }
        }
        self.width
    }
}

impl TableSpace<'_, '_> {
    pub(super) fn available(
        &mut self,
        mut canvas: Canvas,
        duel: &Duel,
        layout: &TableLayout,
    ) -> Canvas {
        let window = canvas.window;
        let mut stack = 0.0_f32;
        let mut drawer = 0.0_f32;
        for (node, transform, visibility, bottom, is_stack, players) in &self.panels {
            if *visibility == Visibility::Hidden {
                continue;
            }
            let size = node.size() * node.inverse_scale_factor;
            if size.min_element() <= 0. {
                continue;
            }
            if players {
                // Large rings reserve this strip in ring_home. On a
                // compact ring even three chips can reach the land row
                // or the graveyard on the near player's left.
                if (3..=4).contains(&layout.on_felt().count()) {
                    drawer = drawer.max(size.y.max(crate::hud::STRIPS_H));
                }
            } else if bottom {
                drawer = drawer.max(size.y);
            } else if is_stack {
                if size.y > 64. {
                    stack = size.x + 18.;
                }
            } else if size.x < window.x * 0.46 {
                let centre = transform.translation * node.inverse_scale_factor;
                let left = centre.x - size.x * 0.5;
                let right = window.x - centre.x - size.x * 0.5;
                if left.abs() < 42. {
                    canvas.left = canvas.left.max(left + size.x + 8.);
                } else if right.abs() < 42. {
                    canvas.right = canvas.right.max(right + size.x + 8.);
                }
            }
        }
        let dt = self.time.as_deref().map_or(0.2, Time::delta_secs);
        canvas.right = canvas.right.max(self.stack.update(stack, dt));
        if canvas.right + canvas.left > window.x * 0.49 {
            // A modal leaves no playable column between the other panels.
            // Keep at least half the viewport for the board.
            let k = window.x * 0.49 / (canvas.left + canvas.right);
            canvas.left *= k;
            canvas.right *= k;
        }
        let band = (window.y - canvas.top - canvas.bottom).max(0.);
        canvas.bottom += drawer.min(band * 0.42);
        if duel.inspection.overview(duel)
            && let Some(slot) = duel.visiting.and_then(|id| layout.shown(id))
        {
            // A slight push towards the active seat within a full-table
            // shot. The other player and the dial always stay visible.
            let push = slot.center.normalize_or_zero() * 0.035;
            canvas.left += (-push.x).max(0.) * window.x;
            canvas.right += push.x.max(0.) * window.x;
            canvas.top += push.y.max(0.) * band;
            canvas.bottom += (-push.y).max(0.) * band;
        }
        canvas
    }
}

/// Count a group once and leave headroom for hands of normal size. A
/// temporary selection, mana plan or fan must not rearrange the table.
pub(crate) fn playing_layout(duel: &Duel, seats: &[Seat], board: &BoardModel) -> TableLayout {
    let aspect = duel.canvas_aspect.unwrap_or(16.0 / 9.0);
    let frame = duel.canvas_frame.unwrap_or(TableFrame::Wide);
    if seats.len() >= 3 && duel.arrangement == Arrangement::Ring && frame != TableFrame::Phone {
        let busiest = board
            .pods
            .iter()
            .flat_map(|pod| &pod.lanes)
            .map(|lane| stable_cells(duel, lane))
            .max()
            .unwrap_or_default();
        return TableLayout::playing_ring(seats, aspect, busiest);
    }
    TableLayout::arranged_in(seats, aspect, duel.arrangement, duel.visiting, frame)
}

/// A selection splits a pile, but selecting a whole pile leaves it as
/// one cell. Recover the grouping before the proposal only on a row
/// that could change the size of the ring.
fn stable_cells(duel: &Duel, lane: &baylee_client_core::board::Lane) -> usize {
    let cells = lane.groups.len();
    let Some(view) = duel.view.as_ref() else {
        return cells;
    };
    if cells <= 8 || !lane.groups.iter().any(|g| g.proposed.is_some()) {
        return cells;
    }
    let mut keys = std::collections::HashSet::new();
    let mut count = 0;
    for group in &lane.groups {
        if group.individual.is_some()
            || group.status.is_face_down()
            || view
                .object(group.representative)
                .is_none_or(|o| keys.insert(o.summary_key()))
        {
            count += 1;
            if count == 24 {
                break;
            }
        }
    }
    count
}
