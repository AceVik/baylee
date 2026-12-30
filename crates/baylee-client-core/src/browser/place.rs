//! Where the sheet stands in its band, and how big it is.

/// Where the sheet stands, and how big it is.
///
/// Logical pixels, and **relative to the band** — the strip of screen between
/// the phase rail and the hand bar, which is the only part of the window the
/// sheet is ever allowed into. Pixels rather than fractions of the band on
/// purpose: what is inside is a grid of cards at a fixed size, so a sheet that
/// scaled with the window would show a different number of columns on every
/// screen and none of them the number the player chose.
///
/// It lives here rather than in the renderer because the whole of it is
/// arithmetic — clamping a rectangle into another rectangle — and arithmetic
/// with a window in front of it is arithmetic nobody tests.
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Placement {
    /// Distance from the band's left edge.
    pub left: f32,
    /// Distance from the band's top edge.
    pub top: f32,
    /// Width of the sheet.
    pub width: f32,
    /// Height of the sheet.
    pub height: f32,
}

impl Placement {
    /// The narrowest: the rail of marks and a row that still has a name.
    pub const MIN_W: f32 = 380.0;
    /// The lowest: every band of a question and two whole rows.
    pub const MIN_H: f32 = 362.0;
    /// As it opens: the rail with its names and one whole row beside it.
    pub const DEFAULT_W: f32 = 1020.0;
    /// As it opens: every band of a question and seven rows and a half. The
    /// half says that the list goes on.
    pub const DEFAULT_H: f32 = 738.0;
    /// The clear the sheet keeps between itself and the band's edge.
    const MARGIN: f32 = 12.0;

    /// The sheet a player who has never moved it gets: the default size, or
    /// as much of it as the band has room for, in the middle.
    #[must_use]
    pub fn centred(band: (f32, f32)) -> Self {
        Self::centred_holding(band, f32::INFINITY)
    }

    /// The same, but no higher than `most`: what the cards in it need. A
    /// question about two cards has no empty half.
    #[must_use]
    pub fn centred_holding(band: (f32, f32), most: f32) -> Self {
        let width = Self::DEFAULT_W;
        let height = Self::DEFAULT_H.min(most);
        Self {
            left: (band.0 - width) / 2.0,
            top: (band.1 - height) / 2.0,
            width,
            height,
        }
        .fit(band)
    }

    /// The same rectangle, brought inside the band.
    ///
    /// Size first and position second, and that order is the whole of it: a
    /// sheet moved before it was shrunk can be pushed off the far edge by its
    /// own width. It never writes itself back to the store either — a window
    /// briefly dragged small must not overwrite where the player put the
    /// sheet on the screen they actually play on.
    ///
    /// A band smaller than the minimum loses: the sheet keeps its minimum and
    /// overflows, because a sheet clamped to nothing is a sheet that is not
    /// there.
    #[must_use]
    pub fn fit(self, band: (f32, f32)) -> Self {
        let room = |band: f32, min: f32| (band - 2.0 * Self::MARGIN).max(min);
        let width = self.width.clamp(Self::MIN_W, room(band.0, Self::MIN_W));
        let height = self.height.clamp(Self::MIN_H, room(band.1, Self::MIN_H));
        let place = |at: f32, size: f32, band: f32| {
            at.clamp(Self::MARGIN, (band - Self::MARGIN - size).max(Self::MARGIN))
        };
        Self {
            left: place(self.left, width, band.0),
            top: place(self.top, height, band.1),
            width,
            height,
        }
    }

    /// The whole band, less the margin every other placement keeps.
    ///
    /// It is deliberately *exactly* [`Self::fit`]'s ceiling rather than a
    /// larger rectangle trusting the clamp, so that a maximised sheet is a
    /// fixed point: fitting it again on a window that has not changed leaves
    /// it alone, and [`Self::is_maximised`] can therefore be an equality.
    #[must_use]
    pub fn maximised(band: (f32, f32)) -> Self {
        Self {
            left: Self::MARGIN,
            top: Self::MARGIN,
            width: band.0 - 2.0 * Self::MARGIN,
            height: band.1 - 2.0 * Self::MARGIN,
        }
        .fit(band)
    }

    /// Whether this is the band filled.
    ///
    /// A tolerance and not an equality, because the sheet is written to a
    /// `Node` in logical pixels and read back through a band that a resized
    /// window recomputes: a maximised sheet on a window dragged one pixel
    /// wider must still restore rather than maximise a second time.
    #[must_use]
    pub fn is_maximised(self, band: (f32, f32)) -> bool {
        let full = Self::maximised(band);
        (self.left - full.left).abs() < 2.0
            && (self.top - full.top).abs() < 2.0
            && (self.width - full.width).abs() < 2.0
            && (self.height - full.height).abs() < 2.0
    }

    /// A rectangle `t` of the way from this one to another.
    ///
    /// All four numbers travel together, which is what makes a maximise read
    /// as the sheet *growing into* the band rather than as a jump: a corner
    /// moving and an edge moving are one movement, and interpolating the
    /// stored rectangle is the only way to say that without the renderer
    /// having to know which of the four changed.
    ///
    /// It is deliberately **not** clamped with [`Self::fit`]. Both ends are
    /// already inside the band — a placement is never handed out otherwise —
    /// and a convex combination of two rectangles inside a box stays inside
    /// it, so a clamp here could only pull the intermediate frames off the
    /// line between them. A `t` outside `0..=1` is the caller's business;
    /// nothing here extrapolates on its own.
    #[must_use]
    pub fn lerp(self, to: Self, t: f32) -> Self {
        let at = |a: f32, b: f32| (b - a).mul_add(t, a);
        Self {
            left: at(self.left, to.left),
            top: at(self.top, to.top),
            width: at(self.width, to.width),
            height: at(self.height, to.height),
        }
    }

    /// The same rectangle moved by a pointer delta, still inside the band.
    #[must_use]
    pub fn moved_by(self, delta: (f32, f32), band: (f32, f32)) -> Self {
        Self {
            left: self.left + delta.0,
            top: self.top + delta.1,
            ..self
        }
        .fit(band)
    }

    /// The same rectangle resized from its bottom-right corner.
    #[must_use]
    pub fn resized_by(self, delta: (f32, f32), band: (f32, f32)) -> Self {
        Self {
            width: self.width + delta.0,
            height: self.height + delta.1,
            ..self
        }
        .fit(band)
    }
}
