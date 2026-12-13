//! Budget the space available for cards. Keep continuous panel and camera
//! motion out of the layout solver: a pan must never re-seat a player.

use super::{Arrangement, Duel, TableLayout};
use baylee_client_core::{BoardModel, layout::Seat, tableview::TableFrame};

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
            .map(|lane| lane.groups.iter().filter(|g| g.proposed.is_none()).count())
            .max()
            .unwrap_or_default();
        return TableLayout::playing_ring(seats, aspect, busiest);
    }
    TableLayout::arranged_in(seats, aspect, duel.arrangement, duel.visiting, frame)
}
