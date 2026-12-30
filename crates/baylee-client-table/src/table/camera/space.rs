//! Only persistent HUD elements reserve space. Opening a stack, answer
//! drawer or menu must leave both the cards and their hit targets in place.

use super::{Arrangement, Canvas, Duel, TableLayout};
use crate::hud::PlayersStrip;
use baylee_client_core::layout::{LaneKind, Seat, phone};
use baylee_client_core::{BoardModel, tableview::TableFrame};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

#[cfg(test)]
mod tests;

/// The permanent strip of seat buttons.
#[derive(SystemParam)]
pub struct TableSpace<'w, 's> {
    strips: Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static Visibility,
        ),
        With<PlayersStrip>,
    >,
}

impl TableSpace<'_, '_> {
    pub(super) fn available(
        &self,
        mut canvas: Canvas,
        layout: &TableLayout,
        formation: bool,
    ) -> Canvas {
        let Ok((node, place, visibility)) = self.strips.single() else {
            return canvas;
        };
        if *visibility == Visibility::Hidden {
            return canvas;
        }
        // A phone's table has the whole width over the question's bar: the
        // plates and the tools lie over its far corners, which the lean
        // leaves empty.
        if TableFrame::of(canvas.window.x, canvas.window.y) == TableFrame::Phone {
            canvas.bottom = canvas.bottom.max(crate::hud::PHONE_FLOOR);
            // Both flanks stay in view. Leave the left general's library
            // and shield clear of the seat column, even at large text.
            if formation {
                let edge = (place.translation.x + node.size().x / 2.) * node.inverse_scale_factor;
                canvas.left = canvas.left.max(edge.min(canvas.window.x * 0.25));
                canvas.right = canvas.right.max(crate::hud::PHONE_DOORS);
            }
            return canvas;
        }
        // How far it stands up over the hand's shelf. Under a finger its
        // chips are taller, and from three seats the tray lifts them too.
        let top = (place.translation.y - node.size().y / 2.) * node.inverse_scale_factor;
        let over = canvas.window.y - canvas.bottom - top;
        let usual = crate::hud::STRIPS_H;
        let takes = match layout.on_felt().count() {
            // Even three chips can cover the near player's graveyard on a
            // compact ring.
            3..=4 => over.max(usual),
            // Two of the usual size stand beside the near player's piles,
            // and larger ones over the command zone.
            0..=2 if over > usual => over,
            0..=2 => 0.,
            // `ring_home` keeps the usual strip of a larger ring free.
            _ => (over - usual).max(0.),
        };
        let band = (canvas.window.y - canvas.top - canvas.bottom).max(0.);
        canvas.bottom += takes.min(band * 0.42);
        canvas
    }
}

/// Count a group once and leave headroom for hands of normal size. A
/// temporary selection, mana plan or fan must not rearrange the table.
pub(crate) fn playing_layout(duel: &Duel, seats: &[Seat], board: &BoardModel) -> TableLayout {
    let aspect = duel.canvas_aspect.unwrap_or(16.0 / 9.0);
    let frame = duel.canvas_frame.unwrap_or(TableFrame::Wide);
    let across = crate::boards::across(duel).filter(|_| seats.len() > 2);
    let laid = |player| across.is_none_or(|other| player == other || player == seats[0].player);
    let pods = || board.pods.iter().filter(|pod| laid(pod.player));
    let rows = || pods().flat_map(|pod| &pod.lanes);
    if duel.emperor().is_some() && seats.len() == 6 {
        // The ring lays each team in roster order. Start at its first
        // general, then restore the viewer-first order used by visits,
        // colours and the hand. A departure leaves the chair in place.
        let offset = usize::from(seats[0].player.get() % 3);
        let mut formation = seats.to_vec();
        formation.rotate_right(offset);
        let busiest = rows()
            .map(|lane| stable_cells(duel, lane))
            .max()
            .unwrap_or_default();
        let mut layout = TableLayout::playing_ring(&formation, aspect, busiest);
        layout.slots.rotate_left(offset);
        for (index, slot) in layout.slots.iter_mut().enumerate() {
            slot.ring_index = index;
            slot.is_local = index == 0;
        }
        return layout;
    }
    if frame == TableFrame::Phone
        && (seats.len() <= 2 || matches!(duel.arrangement, Arrangement::Ring | Arrangement::Free))
    {
        let held: Vec<phone::Rows> = seats
            .iter()
            .map(|seat| {
                let pod = board.pods.iter().find(|pod| pod.player == seat.player);
                LaneKind::ALL.map(|kind| {
                    pod.is_some_and(|pod| {
                        let mut lanes = pod.lanes.iter();
                        lanes.any(|lane| lane.kind == kind && !lane.groups.is_empty())
                    })
                })
            })
            .collect();
        let busiest = rows().map(|lane| stable_cells(duel, lane)).max();
        let busiest = busiest.unwrap_or_default();
        return across
            .and_then(|other| TableLayout::phone_pair(seats, other, aspect, &held, busiest))
            .unwrap_or_else(|| TableLayout::phone(seats, aspect, &held, busiest));
    }
    // The free table lays its boards over this same live ring.
    if seats.len() >= 3
        && matches!(duel.arrangement, Arrangement::Ring | Arrangement::Free)
        && frame != TableFrame::Phone
    {
        let busiest = rows()
            .map(|lane| stable_cells(duel, lane))
            .max()
            .unwrap_or_default();
        return TableLayout::playing_ring(seats, aspect, busiest);
    }
    TableLayout::arranged_in(seats, aspect, duel.arrangement, duel.visiting, frame)
}

/// The cells a row holds, counted by what its cards **are** and never by
/// what they are doing.
///
/// On the felt a pile splits for every visible difference: a selection or
/// a mana plan's taps, and the turn's own passing states, a tapped land, a
/// damaged or a summoning-sick creature (`PublicObject::summary_key`).
/// Counted as drawn, one tapped Forest of two made a ninth group on a
/// board of eight (report 01a27b44d4ec, 15.12.2026): every board grew from
/// eight cells to twelve and the camera stood back the moment the spell it
/// paid for was cast, until the land untapped a round later. So the count
/// merges what only the moment tells apart, on a row that could change the
/// size of the ring.
fn stable_cells(duel: &Duel, lane: &baylee_client_core::board::Lane) -> usize {
    let cells = lane.groups.len();
    let Some(view) = duel.view.as_ref() else {
        return cells;
    };
    if cells <= 8 {
        return cells;
    }
    let mut keys = std::collections::HashSet::new();
    let mut count = 0;
    for group in &lane.groups {
        if group.individual.is_some()
            || group.status.is_face_down()
            || view
                .object(group.representative)
                .is_none_or(|o| keys.insert(at_rest(o).summary_key()))
        {
            count += 1;
            if count == 24 {
                break;
            }
        }
    }
    count
}

/// The object as it is grouped at rest: untapped, undamaged and no longer
/// new to the battlefield ([`stable_cells`]).
fn at_rest(object: &baylee_view::PublicObject) -> baylee_view::PublicObject {
    let mut rest = object.clone();
    rest.status = baylee_view::ObjectStatus::from_bits(
        rest.status.bits() & !baylee_view::ObjectStatus::TAPPED.bits(),
    );
    rest.damage = 0;
    rest.summoning_sick = false;
    rest
}
