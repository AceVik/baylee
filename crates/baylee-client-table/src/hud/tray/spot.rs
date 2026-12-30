//! The row the keyboard stands on is kept in sight, and a card it shows large
//! is shown beside its row.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use crate::HoverSpot;
use crate::shellkit::focus::spatial::Room;
use baylee_client_core::browser::spot::Spot;
use baylee_client_kit::scroll::ListScrolled;

/// How many frames a row that was gone to is waited for: the list is drawn
/// anew for it, and a row has no place before it was laid out once.
const LAID_OUT_IN: u8 = 4;

/// Scrolls the row the keyboard went to into the list, and stands a preview
/// it opened beside it.
pub fn show_the_spot(
    mut duel: ResMut<crate::Duel>,
    rows: Query<(Entity, &TrayCard)>,
    mut room: Room,
    ui: Option<Res<UiScale>>,
    mut went: Local<(Option<ObjectId>, u8)>,
    mut moved: MessageWriter<ListScrolled>,
) {
    let row = match duel.browser.spot() {
        Some(Spot::Row(card)) if duel.browser.is_open() => Some(card),
        _ => None,
    };
    if went.0 != row {
        *went = (row, LAID_OUT_IN);
    }
    let Some(card) = row else { return };
    let shown = duel.hovered == Some(card) && duel.hovered_at.is_none();
    if went.1 == 0 && !shown {
        return;
    }
    went.1 = went.1.saturating_sub(1);
    let Some((row, _)) = rows.iter().find(|(_, row)| row.object == card) else {
        return;
    };
    let Some(place) = room.rect(row) else { return };
    if went.1 > 0 {
        room.reveal(row, &mut moved);
    }
    if shown {
        let ui = ui.as_deref().map_or(1.0, |ui| ui.0);
        let scale = room.logical(row) * ui;
        duel.hovered_at = Some(HoverSpot::Card(Rect::from_corners(
            place.min * scale,
            place.max * scale,
        )));
    }
}
