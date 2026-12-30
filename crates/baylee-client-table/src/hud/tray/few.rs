//! A few cards: how large each of them is shown, which piles of an order
//! stand side by side, and how high the dialog has to be for all of it.
//!
//! Worked out before anything is drawn, because the dialog is no higher than
//! what it holds.

use super::groups::head_high;
use super::rail::rail_high;
#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;
use baylee_client_core::Interaction;
use baylee_client_core::browser::FEW;
use baylee_client_core::browser::frame::{Beside, Dock, Frame, Handful, Rail};

/// The list's scrollbar and the air round it.
pub(super) const BAR: f32 = 12.0;
/// The air between two trays, and inside one.
pub(super) const TRAYS_GAP: f32 = 12.0;
pub(super) const TRAYS_PAD: f32 = 10.0;
/// A tray narrower than this shows no card one could read.
const TRAY_LEAST: f32 = 230.0;

/// The list of a few cards, laid out before it is drawn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Few {
    /// The cards as pictures, where they are shown as such.
    pub large: Option<Handful>,
    /// The width of a tray, where each pile of an order has one of its own
    /// and they stand side by side.
    pub tray: Option<f32>,
    /// How high the whole dialog has to be.
    pub high: f32,
}

/// What the dialog shows, as far as its size goes.
#[derive(Clone, Copy)]
pub(super) struct Shows<'a> {
    pub browser: &'a Browser,
    pub view: &'a PlayerView,
    pub interaction: Option<&'a Interaction>,
    pub mode: ViewMode,
}

/// The bands of a dialog `width` wide against `dock`: a short offer has no
/// rail, and a phone's stands its answers beside the list.
pub(super) fn frame_of(
    width: f32,
    dock: Option<Dock>,
    compact: bool,
    (answering, figures): (bool, bool),
) -> Frame {
    let mut frame = Frame::of(width, dock);
    if compact {
        frame.list += frame.rail.width();
    } else if FINGER.get().phone {
        let thumb = if answering { super::thumb::THUMB } else { 0.0 };
        frame.list = width - Rail::Marks.width() - thumb;
        frame.rail = Rail::Marks;
        frame.beside = if frame.list - Frame::ASIDE >= Frame::LIST {
            Beside::Next
        } else {
            Beside::Over
        };
    }
    if figures && !compact && frame.beside == Beside::Next {
        frame.list -= Frame::ASIDE;
    }
    frame
}

/// The width the lines of a list share: the dialog's rim stands in it too.
pub(super) fn measure_of(frame: Frame) -> f32 {
    frame.list - 2.0 * air(TRAY_SIDE) - BAR - 2.0
}

/// How high the head is.
pub(super) fn head_of_it() -> f32 {
    if FINGER.get().phone {
        crate::shellkit::phone::CONTROL + 3.0
    } else {
        Frame::HEAD
    }
}

/// How high the row of controls is.
pub(super) fn controls_of_it() -> f32 {
    if FINGER.get().phone {
        crate::shellkit::phone::CONTROL + 4.0
    } else {
        Frame::CONTROLS.max(FINGER.get().side)
    }
}

/// Everything but the list, from top to bottom.
fn chrome(asked: Option<&Interaction>, dock: Option<Dock>) -> f32 {
    let bands = 2.0 + head_of_it() + controls_of_it();
    let Some(asked) = asked.filter(|it| it.bounds().is_some() && !FINGER.get().phone) else {
        return bands;
    };
    let foot = Frame::FOOT.max(FINGER.get().side + 6.0);
    let chosen = if asked.is_ordering() || dock == Some(Dock::Bottom) {
        0.0
    } else {
        Frame::TRAY
    };
    bands + chosen + foot
}

/// How many trays an order's piles stand in side by side in `measure`, and
/// how wide each is; `None` where they have to stand one over the other.
fn trays(piles: usize, measure: f32) -> Option<f32> {
    #[expect(clippy::cast_precision_loss)] // two or three
    let count = piles as f32;
    let wide = (measure - (count - 1.0) * TRAYS_GAP) / count;
    (piles == 1 || piles <= 3 && wide >= TRAY_LEAST).then_some(wide)
}

/// How the list is laid out where it holds a few cards, in a dialog that
/// stands at `place` and may be lower than that.
pub(super) fn few(
    shows: Shows<'_>,
    (place, dock): (Placement, Option<Dock>),
    rules: f32,
) -> Option<Few> {
    let Shows {
        browser,
        view,
        interaction,
        mode,
    } = shows;
    if browser.compares()
        || browser.compact_targets(view, interaction)
        || !browser.lists_at_most(FEW, view, interaction)
    {
        return None;
    }
    let asked = interaction.filter(|_| browser.answers_here(interaction));
    let frame = frame_of(
        place.width,
        dock,
        false,
        (asked.is_some(), shows.browser.has_aside()),
    );
    let measure = measure_of(frame);
    let chrome = chrome(asked, dock)
        + rules
        + if browser.gathers() {
            compare::strip_height()
        } else {
            0.0
        };
    let room = place.height - chrome;
    let row = match mode {
        ViewMode::Large if !FINGER.get().phone => TRAY_BIG_ROW_H,
        _ => list_row().0,
    };
    #[expect(clippy::cast_precision_loss)] // a handful
    let rows = |lines: usize| lines as f32 * row;
    if let Some(order) = asked.and_then(Interaction::arrangement) {
        let cards = order.dealt().len();
        let tray = trays(order.rows().len(), measure)?;
        let inner = tray - 2.0 * (TRAYS_PAD + 1.0);
        let around =
            super::arrange::tray_head() + 2.0 * (TRAYS_PAD + 1.0) + 2.0 * air(TRAY_SIDE) + LIST_AIR;
        let large = (mode == ViewMode::Grid)
            .then(|| super::tiles::handful(&[cards], false, inner, room - around));
        let list = large.map_or_else(|| rows(cards), |large| large.high);
        return Some(Few {
            large,
            tray: Some(tray),
            high: chrome + around + list,
        });
    }
    let mut blocks = browser.blocks(view, interaction);
    let mut measure = measure;
    if let Some([left, right]) = columns(browser, view, frame) {
        measure = half_measure(frame);
        let count = |zone| browser.tab_count(zone, view);
        blocks = vec![(count(left).max(count(right)), true)];
    }
    let headed = blocks.iter().any(|(_, headed)| *headed);
    let lines: Vec<usize> = blocks.iter().map(|(lines, _)| *lines).collect();
    let large = (mode == ViewMode::Grid)
        .then(|| super::tiles::handful(&lines, headed, measure, room - LIST_AIR));
    // Smaller than the smallest tile they are better as tiles, in a list that
    // scrolls: several blocks on a phone with the statistics beside them.
    if large.is_some_and(|large| large.card < TRAY_BIG_THUMB_W) {
        return None;
    }
    let list = large.map_or_else(
        || {
            let heads = blocks.iter().filter(|(_, headed)| *headed).count();
            #[expect(clippy::cast_precision_loss)] // a handful
            let heads = heads as f32 * head_high();
            rows(lines.iter().sum()) + heads
        },
        |large| large.high,
    );
    // A look round the piles walks down the rail, which is there whole.
    let rail = if asked.is_some() {
        0.0
    } else {
        rail_high(browser, view, frame.rail)
    };
    Some(Few {
        large,
        tray: None,
        high: chrome + (list.ceil() + LIST_AIR + TRAY_FOCUS).max(rail),
    })
}

/// The air over the list and under it.
pub(super) const LIST_AIR: f32 = 8.0;

pub(super) fn half_measure(frame: Frame) -> f32 {
    measure_of(Frame {
        list: frame.list / 2.0,
        ..frame
    })
}

/// Two lone commanders also share a row in the unticked overview.
pub(super) fn columns(
    browser: &Browser,
    view: &PlayerView,
    frame: Frame,
) -> Option<[BrowseZone; 2]> {
    if let Some(sides) = browser.sides() {
        return Some(sides);
    }
    if browser.for_choice()
        || !browser.ticked().is_empty()
        || FINGER.get().phone
        || half_measure(frame) < TRAY_LEAST
    {
        return None;
    }
    match browser.zones(view).as_slice() {
        &[a @ BrowseZone::Command(_), b @ BrowseZone::Command(_)]
            if browser.tab_count(a, view) == 1 && browser.tab_count(b, view) == 1 =>
        {
            Some([a, b])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_piles_stand_side_by_side_where_a_card_can_be_read_in_each() {
        let wide = measure_of(frame_of(Placement::DEFAULT_W, None, false, (true, false)));
        let tray = trays(2, wide).expect("room for two");
        assert!((tray * 2.0 + TRAYS_GAP - wide).abs() < 0.01, "{tray}");
        assert!(trays(3, wide).is_some(), "and for three");
        let column = measure_of(frame_of(420.0, Some(Dock::Right), false, (true, false)));
        assert_eq!(trays(2, column), None, "one over the other in a column");
        assert!(trays(1, column).is_some());
    }
}
