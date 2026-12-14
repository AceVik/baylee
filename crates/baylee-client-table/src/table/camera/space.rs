//! Only persistent HUD elements reserve space. Opening a stack, answer
//! drawer or menu must leave both the cards and their hit targets in place.

use super::{Arrangement, Canvas, Duel, TableLayout};
use crate::hud::PlayersStrip;
use baylee_client_core::{BoardModel, layout::Seat, tableview::TableFrame};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[cfg(test)]
mod tests;

/// The permanent strip of seat buttons on compact rings.
#[derive(SystemParam)]
pub struct TableSpace<'w, 's> {
    strips: Query<'w, 's, (&'static ComputedNode, &'static Visibility), With<PlayersStrip>>,
}

impl TableSpace<'_, '_> {
    pub(super) fn available(&self, mut canvas: Canvas, layout: &TableLayout) -> Canvas {
        // Larger rings already reserve the strip in ring_home. Even three
        // chips can cover the near player's graveyard on a compact ring.
        if (3..=4).contains(&layout.on_felt().count())
            && let Ok((node, visibility)) = self.strips.single()
            && *visibility != Visibility::Hidden
        {
            let height = node.size().y * node.inverse_scale_factor;
            let band = (canvas.window.y - canvas.top - canvas.bottom).max(0.);
            canvas.bottom += height.max(crate::hud::STRIPS_H).min(band * 0.42);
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
