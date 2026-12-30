//! Where the sheet stands, and what a finger needs of it.

use super::stand::Stand;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::browser::frame::Dock;

/// The strip of screen the sheet is allowed into: below the report button's
/// corner ([`TOP_CLEAR`], #309), above the hand zone. The log panel is sized
/// to it as well.
///
/// One function because three places need the same answer and a band computed
/// twice is a band that can disagree with itself — the overlay places the
/// sheet in it, the drag clamps against it, and a resized window re-fits to
/// it. A window that has not been created yet answers with the size the rest
/// of the overlay falls back to.
pub fn band_of(windows: &Query<&Window>, ui: Option<&UiScale>) -> (f32, f32) {
    band_in(super::scale::window_space(windows, ui).unwrap_or(Vec2::new(1280.0, 720.0)))
}

/// [`band_of`] for a window of this size.
pub fn band_in(window: Vec2) -> (f32, f32) {
    let (top, bottom) = super::sheet_edges(window);
    // Beside a phone's doors, which stay in reach.
    let doors = if bottom < HAND_ZONE_H {
        super::PHONE_DOORS
    } else {
        0.0
    };
    (
        window.x - doors,
        (window.y - top - bottom).max(Placement::MIN_H),
    )
}

/// A question opens its sheet at the centre of the window, even beside
/// the stack. Beside a panel in its column (`stack_clear`) it narrows
/// evenly, keeping that centre; a panel the player put elsewhere (`panel`,
/// band coordinates) it steps aside from by the least that clears it, and
/// only where neither side has the room does it stay centred over it
/// (reports 01a266f2, 01a2667b; docs/client.md §"Combat and table panels
/// (September 2026)"). A sheet opened by hand can use the entire band left
/// of the stack and recover a position chosen by the player.
///
/// It is no higher than `most`, which is what the cards in it need; a docked
/// one and a phone's keep their edge.
#[allow(clippy::too_many_arguments)] // what stands, and where there is room
pub(super) fn tray_placement(
    sorts: Option<triggers::Size>,
    browser: &Browser,
    interaction: Option<&baylee_client_core::Interaction>,
    view: &PlayerView,
    full_band: (f32, f32),
    (stack_clear, panel): (f32, Option<Rect>),
    (stand, settings): (Stand, &crate::settings::ClientSettings),
    most: f32,
) -> (Placement, bool, Option<Dock>) {
    let left_clear = if browser.for_choice() {
        stack_clear
    } else {
        0.0
    };
    let width = full_band.0 - stack_clear - left_clear;
    let (mut band, mut left) = if width >= Placement::MIN_W {
        ((width, full_band.1), left_clear)
    } else {
        (full_band, 0.0)
    };
    let mut dock = None;
    let mut place = if let Some(size) = sorts {
        triggers::placement(band, size)
    } else if browser.compact_targets(view, interaction) {
        let piles: std::collections::BTreeSet<_> = browser
            .rows(view, interaction, Names::projected())
            .iter()
            .filter(|row| row.standing.selectable)
            .map(|row| row.zone)
            .collect();
        compact_target_placement(
            band,
            interaction.map_or(0, |choice| choice.selectable().len()),
            if piles.len() > 1 { piles.len() } else { 0 },
        )
    } else if FINGER.get().phone {
        // A phone has no room to stand beside a sheet: it takes all there is.
        // Under a question's that is the bar and the hand as well, neither of
        // which has an answer to it.
        let height = if browser.for_choice() {
            FINGER.get().whole.max(band.1)
        } else {
            band.1
        };
        Placement {
            left: phone::EDGE,
            top: 0.0,
            width: band.0 - phone::EDGE,
            height,
        }
    } else if browser.for_choice() {
        // Where the player put it, it stands whatever else is open; against
        // an edge it leaves the stack its column.
        match stand {
            Stand::Centre => {}
            Stand::At(_) => (band, left) = (full_band, 0.0),
            Stand::Docked(_) => (band, left) = ((full_band.0 - stack_clear, full_band.1), 0.0),
        }
        let (place, against) = stand.holding(band, most);
        dock = against;
        place
    } else {
        let (place, against) = stand::looked_from(browser, settings, band, most);
        dock = against;
        place
    };
    let maximised = dock.is_none() && place.is_maximised(band);
    place.left += left;
    if browser.for_choice()
        && stand == Stand::Centre
        && let Some(panel) = panel
    {
        place = step_aside(place, full_band.0, panel);
    }
    (place, maximised, dock)
}

/// What a finger needs of the sheet being drawn, in the canvas's units.
/// Nothing under a mouse.
#[derive(Clone, Copy, Default)]
pub(super) struct Finger {
    /// A control's least side.
    pub(super) side: f32,
    /// The least size of letters.
    pub(super) letters: f32,
    /// The sheet is a phone's: all of its table, with no air to spare.
    pub(super) phone: bool,
    /// The height from the band's top to a phone's lower edge, its bar and
    /// hand included.
    pub(super) whole: f32,
}

thread_local! {
    pub(super) static FINGER: std::cell::Cell<Finger> = const {
        std::cell::Cell::new(Finger { side: 0.0, letters: 0.0, phone: false, whole: 0.0 })
    };
}

/// A control's side in the sheet: `side`, or as much as a finger needs.
pub(super) fn tall(side: f32) -> f32 {
    side.max(FINGER.get().side)
}

/// The size of the sheet's small letters, never under eleven points on glass.
pub(super) fn letters(size: f32) -> f32 {
    size.max(FINGER.get().letters)
}

/// The air inside the sheet: `air`, or a phone's.
pub(super) fn air(air: f32) -> f32 {
    if FINGER.get().phone {
        air.min(phone::PAD)
    } else {
        air
    }
}

/// How tall a row of the list is, the air over and under its picture, and how
/// wide the picture.
pub(super) fn list_row() -> (f32, f32, f32) {
    if FINGER.get().phone {
        let pad = 2.0;
        (phone::ROW, pad, (phone::ROW - 2.0 * pad) * 63.0 / 88.0)
    } else {
        (TRAY_ROW_H, TRAY_ROW_PAD, TRAY_THUMB_W)
    }
}

/// The gap a question's sheet keeps from a stack panel it steps aside from,
/// and from the window's edges while it does.
pub(super) const ASIDE_GAP: f32 = 12.0;

/// `place` moved across by the least that takes it off `panel`, inside a
/// band `width` wide; `place` itself where it lies clear, or where neither
/// side has the room (a narrow window, a panel put in the middle).
pub(super) fn step_aside(place: Placement, width: f32, panel: Rect) -> Placement {
    let sheet = Rect::new(
        place.left,
        place.top,
        place.left + place.width,
        place.top + place.height,
    );
    if sheet.intersect(panel).is_empty() {
        return place;
    }
    [
        panel.min.x - ASIDE_GAP - place.width,
        panel.max.x + ASIDE_GAP,
    ]
    .into_iter()
    .filter(|left| *left >= ASIDE_GAP && left + place.width <= width - ASIDE_GAP)
    .min_by(|a, b| (a - place.left).abs().total_cmp(&(b - place.left).abs()))
    .map_or(place, |left| Placement { left, ..place })
}

/// Small complete offers keep the board visible and all rows directly reachable.
pub(super) fn compact_target_placement(
    band: (f32, f32),
    count: usize,
    headings: usize,
) -> Placement {
    let width = 640.0_f32.min((band.0 - 24.0).max(0.0));
    let number = |count| f32::from(u16::try_from(count).unwrap_or(u16::MAX));
    let (rows, headings) = (number(count), number(headings));
    let height = (150.0 + rows * TRAY_ROW_H + headings * super::groups::HEAD_H)
        .min((band.1 - 24.0).max(0.0));
    Placement {
        left: (band.0 - width) / 2.0,
        top: (band.1 - height) / 2.0,
        width,
        height,
    }
}
