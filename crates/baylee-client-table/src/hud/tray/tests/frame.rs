//! How the dialog is cut into its bands, and what the rail and the head say.

use super::*;
use baylee_client_core::browser::frame::{Frame, Rail};

/// The dialog as it opens holds one whole row beside its rail, so that no
/// name is cut that need not be.
#[test]
fn a_whole_row_fits_beside_the_rail() {
    let frame = Frame::of(Placement::DEFAULT_W, None);
    assert_eq!(frame.rail, Rail::Named);
    assert!(
        frame.list >= TRAY_PANEL_W,
        "a row is {TRAY_PANEL_W}, the list {}",
        frame.list
    );
    assert!(type_beside(frame.list - 2.0 * TRAY_SIDE - 12.0));
}

/// At its least size the list still has two rows, and a row a name.
#[test]
fn the_smallest_dialog_still_shows_two_rows_with_names() {
    let list = Placement::MIN_H - 2.0 - Frame::chrome(true);
    assert!(list >= 2.0 * TRAY_ROW_H, "{list} for two rows");
    let frame = Frame::of(Placement::MIN_W, None);
    let name = frame.list
        - 2.0 * TRAY_SIDE
        - 12.0
        - TRAY_FOCUS
        - TRAY_BOX
        - TRAY_THUMB_W
        - TRAY_COST_W
        - 4.0 * TRAY_GAP;
    assert!(name >= 10.0 * TRAY_CH * TRAY_NAME_SIZE, "{name} for a name");
}
