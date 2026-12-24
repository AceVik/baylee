//! A player's profile as a book: its chapters, where its pages lie, how
//! groups of lines flow onto them, how it turns, and where the arrow keys
//! lead.
//!
//! Pure measures and states. The client draws a chapter once, as groups of
//! rows; a wide window lays them on the two pages of the open book in the
//! home's picture, a small one on a single page that fills the window.

mod chapter;
mod flow;
mod reach;
mod turn;

pub use chapter::{Chapter, Side};
pub use flow::{Block, Flow, Leaf, Placed, flow};
pub use reach::{Heading, reach};
pub use turn::{INK_LINE, INK_STEP, Ink, Look, Style, Turner, Turning};

use super::home::Area;

/// The left page's paper, in per cent of the master picture.
pub const LEFT_PAPER: Area = Area::of(18.2, 11.0, 49.8, 87.5);
/// The right page's paper.
pub const RIGHT_PAPER: Area = Area::of(50.1, 11.0, 81.8, 87.5);
/// Where the left page is written on.
pub const LEFT: Area = Area::of(21.14, 14.0, 47.79, 82.0);
/// Where the right page is written on.
pub const RIGHT: Area = Area::of(52.39, 14.0, 79.04, 82.0);
/// The foot of a page: a footnote while something is pointed at, else the
/// leaf's number.
pub const FOOT: (f32, f32) = (81.6, 87.0);
/// The ribbon, drawn over the right page; nothing is written under it.
pub const RIBBON: Area = Area::of(51.84, 39.71, 89.96, 100.0);
/// Where the right page's lines end while the ribbon lies beside them, and
/// from which height on it does.
pub const RIBBON_LEFT: f32 = 68.6;
/// The height from which the ribbon lies on the right page.
pub const RIBBON_TOP: f32 = 59.0;

/// A bookmark's width, its top and its foot behind the page's edge.
const TAB: (f32, f32, f32) = (7.9, 7.03, 11.46);
/// How much higher the open chapter's stands.
const TAB_RISE: f32 = 1.04;
/// Where the bookmarks begin over each page, and how far apart.
const TABS: [f32; 2] = [21.51, 52.94];
const TAB_STEP: f32 = 8.455;

/// The bookmark of one chapter, in per cent of the master picture; none for
/// a chapter this reader's book has no bookmark for.
#[must_use]
pub fn tab(chapter: Chapter, owner: bool, open: bool) -> Option<Area> {
    let tabs = Chapter::tabs(owner);
    let at = tabs.iter().position(|c| *c == chapter)?;
    let half = tabs.len() / 2;
    #[allow(clippy::cast_precision_loss)] // at most six
    let x = TABS[at / half] + (at % half) as f32 * TAB_STEP;
    let top = if open { TAB.1 - TAB_RISE } else { TAB.1 };
    Some(Area::of(x, top, x + TAB.0, TAB.2))
}

#[cfg(test)]
mod tests;
