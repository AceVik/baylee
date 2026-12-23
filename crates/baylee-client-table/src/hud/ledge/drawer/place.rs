//! Where the drawer stands so that it covers none of the players' strip.
//!
//! The drawer and the strip grow out of the same edge, the drawer centred
//! and the strip from the left, and from three seats the strip reaches past
//! where the drawer's left edge was. Each chip is a seat's button: during an
//! attack declaration a press on one sends the waiting creatures at that
//! seat (`attack::aim`), during a question that can target a player it
//! targets that player. The open sheet, its folded pill and the line that
//! says what an attack is bringing all stood over the last chips (report
//! 01a27b892711, 15.12.2026: two of five covered; measured live on
//! 16.12.2026, three of five at 1280 × 720 and the fifth at 1920 × 1080).
//!
//! So, at a ring (three seats and more: the camera keeps the strip's band
//! clear of every seat only there; a duel's drawer stands as it did, at
//! 1280 px reaching 28 px into the second chip's end), in this order, the
//! drawer stands
//!
//! 1. where it always stood, centred, when that is clear of the strip;
//! 2. narrowed, still centred, until it ends clear of it, while that leaves
//!    it [`NARROWEST`];
//! 3. one row high (the folded pill, a line of combat), right of the strip on
//!    the same edge, in the band the camera already keeps clear of every
//!    seat's place for the strip (`camera::reaches_the_strips`,
//!    `camera::space::TableSpace`), while that leaves it [`BESIDE`]: lifted,
//!    it would lie on the near boards' land rows at three and four seats;
//! 4. otherwise on the strip's top line, at its full width.
//!
//! It stands still while it is open ([`Memory::place`]): a chip's numbers
//! change its width by a few pixels, and a panel that followed them would
//! step sideways every time a life total lost a digit; a panel on its way
//! out never moves. Where the reading changes how it must stand (a sheet
//! folded to its pill, a declaration answered and the line of combat in its
//! place), what hangs goes at once and the drawer opens afresh where the
//! new form stands (`sync_drawer`).

use baylee_client_core::tableview::TableFrame;
use bevy::math::{Rect, Vec2};

use super::MAX_W;

/// The narrowest the drawer is made to stand clear of the strip, centred:
/// the declaration's four seat buttons in a row. Below it, it stands on the
/// strip.
pub(in crate::hud) const NARROWEST: f32 = 480.0;

/// The narrowest room a one-row drawer takes beside the strip: the folded
/// pill's title, count and two controls, or a line of combat on two lines.
pub(in crate::hud) const BESIDE: f32 = 300.0;

/// Between the strip and the drawer, beside it or above it.
pub(in crate::hud) const STRIP_AIR: f32 = 6.0;

/// What the drawer keeps from the window's right edge beside the strip.
const EDGE: f32 = crate::hud::EDGE;

/// The share of its room the open panel takes (`max_width` 96 %).
const PANEL_SHARE: f32 = 0.96;

/// The share of its room the folded pill takes (`width` 86 %), and its
/// widest.
#[cfg(test)]
const PILL_SHARE: f32 = 0.86;
#[cfg(test)]
const PILL_MAX: f32 = 520.0;

/// How the drawer stands clear of the players' strip: the room its node
/// spans, and how far over the shelf's lip it stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clear {
    /// How far its room keeps in from the window's left edge.
    pub(in crate::hud) left: f32,
    /// And from its right edge.
    pub(in crate::hud) right: f32,
    /// How far over its place on the shelf's lip it stands: onto the
    /// strip's top line, or not at all.
    pub(in crate::hud) lift: f32,
}

impl Clear {
    /// Where the drawer stands in a `window` (UI units) whose players'
    /// strip is laid out at `strip`, when its bottom edge would otherwise be
    /// `bottom` above the window's foot; `row` is the width a one-row
    /// drawer needs (the folded pill, a line of combat), `None` for a sheet.
    #[must_use]
    pub(in crate::hud) fn of(
        window: Vec2,
        strip: Option<Rect>,
        bottom: f32,
        row: Option<f32>,
    ) -> Self {
        // A phone's sheet is shaped for its 390 px (`touch`), and a strip's
        // height over it is a fifth of what is left of the table.
        let phone = TableFrame::of(window.x, window.y) == TableFrame::Phone;
        let Some(strip) = strip.filter(|s| !phone && s.width() > 0.0 && s.height() > 0.0) else {
            return Self::default();
        };
        let reach = strip.max.x + STRIP_AIR;
        if reach <= Self::default().panel_left(window.x) {
            return Self::default();
        }
        let narrowed = Self {
            left: reach,
            right: reach,
            lift: 0.0,
        };
        if narrowed.room(window.x) * PANEL_SHARE >= NARROWEST {
            return narrowed;
        }
        let beside = Self {
            left: reach,
            right: EDGE,
            lift: 0.0,
        };
        if row.is_some_and(|need| {
            let room = beside.room(window.x);
            room >= BESIDE && room * PANEL_SHARE >= need
        }) {
            return beside;
        }
        Self {
            left: 0.0,
            right: 0.0,
            lift: Self::onto(window, strip, bottom),
        }
    }

    /// Whether it stands one way rather than another: centred, narrowed,
    /// beside the strip or on it. The lift's height is not a way of
    /// standing; it follows the strip's top line.
    #[must_use]
    pub(in crate::hud) fn stands_as(self, other: Self) -> bool {
        (self.left - other.left).abs() < 0.5
            && (self.right - other.right).abs() < 0.5
            && (self.lift > 0.0) == (other.lift > 0.0)
    }

    /// How far over `bottom` the strip's top line and its air stand.
    fn onto(window: Vec2, strip: Rect, bottom: f32) -> f32 {
        (window.y - strip.min.y + STRIP_AIR - bottom).max(0.0)
    }

    /// The width the drawer's node spans in a window `width` wide.
    fn room(self, width: f32) -> f32 {
        (width - self.left - self.right).max(0.0)
    }

    /// The open panel's left edge: centred in its room, [`MAX_W`] at most.
    fn panel_left(self, width: f32) -> f32 {
        self.left + (self.room(width) - self.panel_width(width)) / 2.0
    }

    /// The open panel's width.
    fn panel_width(self, width: f32) -> f32 {
        MAX_W.min(self.room(width) * PANEL_SHARE)
    }

    /// The open panel's footprint, `tall` high, standing on a bottom edge
    /// `bottom` above the window's foot (before the lift).
    #[cfg(test)]
    #[must_use]
    pub(in crate::hud) fn panel(self, window: Vec2, bottom: f32, tall: f32) -> Rect {
        self.footprint(window, bottom, tall, self.panel_width(window.x))
    }

    /// The folded pill's footprint, likewise.
    #[cfg(test)]
    #[must_use]
    pub(in crate::hud) fn pill(self, window: Vec2, bottom: f32, tall: f32) -> Rect {
        let wide = PILL_MAX.min(self.room(window.x) * PILL_SHARE);
        self.footprint(window, bottom, tall, wide)
    }

    #[cfg(test)]
    fn footprint(self, window: Vec2, bottom: f32, tall: f32, wide: f32) -> Rect {
        let foot = window.y - bottom - self.lift;
        let left = self.left + (self.room(window.x) - wide) / 2.0;
        Rect::new(left, foot - tall, left + wide, foot)
    }
}

/// What the drawer is asked to stand as this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asking {
    /// Nothing: what hangs from it, if anything, is on its way out.
    Nothing,
    /// A sheet, taller than a row.
    Sheet,
    /// A dungeon's map, which takes the window's width and so stands on the
    /// strip rather than beside it.
    Map,
    /// One row high (the folded pill, a line of combat), needing this width.
    Row(f32),
}

/// What the drawer keeps between frames to stand still: the strip's right
/// edge it was placed by, the window it was placed in, and where it stood.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Memory {
    /// The strip's right edge the placement was decided by, in this window.
    by: Option<(f32, [u32; 2])>,
    /// Where the drawer stood last frame.
    stood: Clear,
}

impl Memory {
    /// Where the drawer stands this frame, in a `window` whose strip is laid
    /// out at `strip` (a frame old), for what it is `asked` to stand as, over
    /// its foot at `bottom`.
    ///
    /// - A drawer closing (nothing asked, a panel leaving) stands where it
    ///   stood: a leaving panel never moves.
    /// - Open, it is placed by the strip's widest right edge since it was
    ///   placed in this window: a chip a digit narrower moves nothing, one
    ///   that grew into the drawer moves it.
    /// - A resized window's strip still stands where the old window laid
    ///   it out; it hangs from the foot, so it is read moved by the change
    ///   of height, and the decision is taken again on the next frame.
    pub(in crate::hud) fn place(
        &mut self,
        window: Vec2,
        strip: Option<Rect>,
        bottom: f32,
        asked: Asking,
    ) -> Clear {
        let row = match asked {
            Asking::Sheet | Asking::Map => None,
            Asking::Row(need) => Some(need),
            Asking::Nothing => {
                let stood = match strip {
                    Some(strip) if self.stood.lift > 0.0 => Clear {
                        lift: Clear::onto(window, strip, bottom),
                        ..self.stood
                    },
                    _ => self.stood,
                };
                self.stood = stood;
                return stood;
            }
        };
        let key = [window.x.to_bits(), window.y.to_bits()];
        let read = match (self.by, strip) {
            (Some((right, at)), Some(mut strip)) if at == key => {
                strip.max.x = strip.max.x.max(right);
                self.by = Some((strip.max.x, key));
                Some(strip)
            }
            (Some((_, at)), Some(strip)) => {
                let fall = window.y - f32::from_bits(at[1]);
                self.by = None;
                Some(Rect {
                    min: strip.min + Vec2::Y * fall,
                    max: strip.max + Vec2::Y * fall,
                })
            }
            (None, Some(strip)) => {
                self.by = Some((strip.max.x, key));
                Some(strip)
            }
            (_, None) => None,
        };
        let phone = TableFrame::of(window.x, window.y) == TableFrame::Phone;
        self.stood = match read.filter(|_| asked == Asking::Map && !phone) {
            Some(strip) => Clear {
                left: 0.0,
                right: 0.0,
                lift: Clear::onto(window, strip, bottom),
            },
            None => Clear::of(window, read, bottom, row),
        };
        self.stood
    }

    /// Where the drawer stood last frame.
    pub(in crate::hud) const fn stood(&self) -> Clear {
        self.stood
    }

    /// Forgets the strip it was placed by: the drawer is shut.
    pub(in crate::hud) fn forget(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: Vec2 = Vec2::new(1280.0, 720.0);
    const FULL_HD: Vec2 = Vec2::new(1920.0, 1080.0);
    /// The drawer's foot over the window's, and the strip's height, as the
    /// shelf stands at the default text step.
    const FOOT: f32 = 199.0;
    const STRIP_TALL: f32 = 41.0;
    /// A pill (any width it has room for) and a short line of combat.
    const ROWS: [Option<f32>; 3] = [None, Some(0.0), Some(330.0)];

    /// The strip from the window's left edge to `right`, on the shelf.
    fn strip(window: Vec2, right: f32) -> Rect {
        let foot = window.y - FOOT;
        Rect::new(12.0, foot - STRIP_TALL, right, foot)
    }

    fn apart(a: Rect, b: Rect) -> bool {
        a.intersect(b).is_empty()
    }

    /// A strip that ends before the centred drawer begins moves nothing:
    /// a duel on a wide window stands as it always has, and a phone keeps
    /// its own sheet where it is.
    #[test]
    fn a_short_strip_leaves_the_drawer_where_it_was() {
        for row in ROWS {
            assert_eq!(
                Clear::of(FULL_HD, Some(strip(FULL_HD, 358.0)), FOOT, row),
                Clear::default()
            );
            assert_eq!(Clear::of(FULL_HD, None, FOOT, row), Clear::default());
            let phone = Vec2::new(844.0, 390.0);
            assert_eq!(
                Clear::of(phone, Some(strip(phone, 258.0)), FOOT, row),
                Clear::default()
            );
        }
    }

    /// Measured live (16.12.2026): the strip ends at 535 px for three
    /// seats, 712 for four and 889 for five. The drawer, open or folded,
    /// covers none of it at 1280 and at 1920, a tall sheet or a one-line
    /// one, and stays on the window and as wide as its form needs.
    #[test]
    fn neither_the_sheet_nor_its_pill_covers_a_chip() {
        for window in [LAPTOP, FULL_HD] {
            for right in [535.0, 712.0, 889.0, 1100.0] {
                let chips = strip(window, right);
                let strip = Some(chips);
                for row in ROWS {
                    let clear = Clear::of(window, strip, FOOT, row);
                    for tall in [31.0, 120.0, 480.0] {
                        let panel = clear.panel(window, FOOT, tall);
                        let pill = clear.pill(window, FOOT, tall);
                        let at =
                            format!("{window} strip to {right}, {row:?}, {tall} tall: {clear:?}");
                        assert!(apart(panel, chips), "{at}: the sheet {panel:?}");
                        assert!(apart(pill, chips), "{at}: the pill {pill:?}");
                        assert!(panel.min.x >= 0.0 && panel.max.x <= window.x, "{at}");
                        let least = if clear.left > clear.right {
                            (BESIDE * PANEL_SHARE).max(row.unwrap_or_default())
                        } else {
                            NARROWEST.min(MAX_W)
                        };
                        assert!(panel.width() >= least - 0.5, "{at}: {} wide", panel.width());
                    }
                }
            }
        }
        // Five seats on a laptop: the pill beside the strip, a line too long
        // for the room left there and the sheet on the strip; eight lift all.
        let pill = Clear::of(LAPTOP, Some(strip(LAPTOP, 889.0)), FOOT, Some(0.0));
        assert!(pill.left > 889.0 && pill.lift == 0.0, "{pill:?}");
        let line = Clear::of(LAPTOP, Some(strip(LAPTOP, 889.0)), FOOT, Some(400.0));
        assert!(line.left == 0.0 && line.lift >= STRIP_TALL, "{line:?}");
        let sheet = Clear::of(LAPTOP, Some(strip(LAPTOP, 889.0)), FOOT, None);
        assert!(sheet.left == 0.0 && sheet.lift >= STRIP_TALL, "{sheet:?}");
        let eight = Clear::of(LAPTOP, Some(strip(LAPTOP, 1100.0)), FOOT, Some(0.0));
        assert!(eight.left == 0.0 && eight.lift >= STRIP_TALL, "{eight:?}");
    }

    /// The drawer stands still while it is open: a strip a digit narrower
    /// moves nothing, one that grew into it does, a leaving panel stays
    /// where it stood, and a resized window reads the old strip moved by the
    /// change of height rather than where it no longer stands.
    #[test]
    fn the_drawer_stands_still_while_it_is_open() {
        let mut memory = Memory::default();
        let open = Asking::Row(0.0);
        let first = memory.place(LAPTOP, Some(strip(LAPTOP, 712.0)), FOOT, open);
        assert!(first.left > 712.0, "{first:?}");
        assert_eq!(
            memory.place(LAPTOP, Some(strip(LAPTOP, 706.0)), FOOT, open),
            first
        );
        let grown = memory.place(LAPTOP, Some(strip(LAPTOP, 730.0)), FOOT, open);
        assert!(grown.left > 730.0, "{grown:?}");
        // The question answered: the leaving pill stays where it stood, even
        // as the strip shrinks under it.
        assert_eq!(
            memory.place(LAPTOP, Some(strip(LAPTOP, 400.0)), FOOT, Asking::Nothing),
            grown
        );
        memory.forget();
        // A sheet on the strip at five seats; the window made taller under
        // it: the strip as the old window laid it out, moved down by the
        // difference, puts the sheet where the new strip will be.
        let sheet = memory.place(LAPTOP, Some(strip(LAPTOP, 889.0)), FOOT, Asking::Sheet);
        let taller = Vec2::new(LAPTOP.x, LAPTOP.y + 360.0);
        let resized = memory.place(taller, Some(strip(LAPTOP, 889.0)), FOOT, Asking::Sheet);
        assert!(
            (resized.lift - sheet.lift).abs() < 1e-3,
            "{resized:?} {sheet:?}"
        );
        let settled = memory.place(taller, Some(strip(taller, 889.0)), FOOT, Asking::Sheet);
        assert!(settled.stands_as(resized), "{settled:?} {resized:?}");
    }
}
