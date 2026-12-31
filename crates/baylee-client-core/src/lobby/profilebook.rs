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
pub mod story;
mod turn;
pub mod visit;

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
/// The end of the ribbon, which lies between later leaves and comes out
/// under the right page's foot onto the table. It lies on no paper, so
/// nothing that is written can be under it.
pub const RIBBON_END: Area = Area::of(52.21, 87.6, 56.99, 100.0);
/// The same part of the ribbon's picture (1037 x 926), in its pixels.
pub const RIBBON_END_CUT: (f32, f32, f32, f32) = (10.0, 736.0, 140.0, 926.0);

/// The upper edge of both pages as it is painted, from left to right: the
/// pages bow, so it is no straight line.
const PAGE_TOP: [(f32, f32); 13] = [
    (20.59, 11.07),
    (25.44, 11.20),
    (33.90, 10.16),
    (42.39, 9.70),
    (46.32, 10.42),
    (49.08, 11.72),
    (50.92, 11.78),
    (52.94, 10.74),
    (56.88, 9.70),
    (65.33, 9.96),
    (73.79, 11.26),
    (77.94, 11.39),
    (79.78, 11.26),
];

/// How high the paper begins at `x`, in per cent of the master picture.
#[must_use]
pub fn page_top(x: f32) -> f32 {
    match PAGE_TOP.iter().position(|(at, _)| x < *at) {
        Some(0) => PAGE_TOP[0].1,
        None => PAGE_TOP[PAGE_TOP.len() - 1].1,
        Some(next) => {
            let ((x0, y0), (x1, y1)) = (PAGE_TOP[next - 1], PAGE_TOP[next]);
            y0 + (y1 - y0) * (x - x0) / (x1 - x0)
        }
    }
}

/// A bookmark's width, how far it comes out over the page's edge, and how
/// far it goes on behind the page.
const TAB: (f32, f32, f32) = (7.9, 4.4, 1.9);
/// The pages' edge bows by more than a per cent; the bookmarks follow it by
/// a third only, so their heads stand nearly in a line as a hand would sew
/// them, round an edge this high.
const TAB_LEVEL: (f32, f32) = (0.65, 10.2);
/// How much further the open chapter's comes out.
const TAB_RISE: f32 = 0.6;
/// No bookmark begins higher than this: the beam ends at 5.3.
const TAB_TOP: f32 = 5.35;
/// Where the bookmarks begin over each page, and how far apart.
const TABS: [f32; 2] = [21.51, 52.94];
const TAB_STEP: f32 = 8.455;
/// How each bookmark was sewn in: a little longer or shorter than its
/// neighbours, in per cent of the master, and tilted by so many degrees.
const TAB_SEWN: [(f32, f32); 6] = [
    (0.08, -1.1),
    (-0.14, 0.7),
    (0.10, -0.4),
    (-0.10, 0.9),
    (0.12, -0.8),
    (-0.12, 1.2),
];

/// A bookmark as it comes out from behind a page.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tongue {
    /// All of it, in per cent of the master picture: what the page covers too.
    pub area: Area,
    /// Where the page's edge crosses its middle.
    pub edge: f32,
    /// Its tilt in degrees, clockwise.
    pub tilt: f32,
}

/// The bookmark in place `at` of `of`, the first half of them (the larger
/// half of an odd number) over the left page: at most three over each.
#[must_use]
pub fn tab(at: usize, of: usize, open: bool) -> Option<Tongue> {
    let left = of.div_ceil(2);
    let (page, place) = if at < left { (0, at) } else { (1, at - left) };
    if at >= of || place >= 3 {
        return None;
    }
    #[allow(clippy::cast_precision_loss)] // at most three
    let x = TABS[page] + place as f32 * TAB_STEP;
    let (longer, tilt) = TAB_SEWN[page * 3 + place];
    let edge = page_top(x + TAB.0 * 0.5);
    let out = TAB.1 + TAB_LEVEL.0 * (edge - TAB_LEVEL.1) + if open { TAB_RISE } else { longer };
    Some(Tongue {
        area: Area::of(x, (edge - out).max(TAB_TOP), x + TAB.0, edge + TAB.2),
        edge,
        tilt: if open { 0.0 } else { tilt },
    })
}

#[cfg(test)]
mod tests;
