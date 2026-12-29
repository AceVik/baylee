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
    /// A row with ten characters of name left in it: the fixed furniture a
    /// row carries — the checkbox, the thumbnail, four pips of cost and the
    /// zone badge — plus the shortest name worth reading. Below this the
    /// prose is squeezed out and the row is a line of marks.
    pub const MIN_W: f32 = 356.0;
    /// The head, the footer, and two whole rows between them.
    ///
    /// It was 314, with the zone tabs on a row of their own. They went into
    /// the title bar on 14.09.2026, which is `TRAY_TAB_H` and one
    /// `TRAY_HEAD_GAP` — 30 px — that the chrome no longer spends, and the
    /// floor comes down by exactly that so it stays "two whole rows" rather
    /// than two and a bit.
    pub const MIN_H: f32 = 284.0;
    /// One row wide — what `TRAY_PANEL_W` in the renderer computes.
    ///
    /// It was 854, ten columns of a card grid, because the sheet used to draw
    /// cards and a search wanted forty of them at once. The dialog is a list
    /// now (`docs/proposals/redesign-proposal.md` §6), and a list is read down rather
    /// than across: past a comfortable measure, width buys a longer blank
    /// stretch in the middle of every row and nothing else. Height is what
    /// buys rows, and it is the axis that grew.
    ///
    /// It moved from 661 to 662 on the change of text face: the zone badge is
    /// measured out of the shipped font and `Kommandozone` sets 1.2 px wider
    /// in Alegreya Sans than it did in Inter. That is the seam this number
    /// and `TRAY_PANEL_W` exist to keep honest, and it is the whole of what a
    /// change of family cost the layout.
    ///
    /// It moved again, 662 → 692, when `TRAY_TYPE_W` was measured against the
    /// type lines a **German** catalog prints rather than against the one
    /// English line it had been taken from. 30 px is what it costs to stop
    /// clipping one row in thirteen at a table of legends; the reasoning is
    /// on that constant.
    ///
    /// And 692 → 702 on 14.09.2026, which is the thumbnail column and nothing
    /// else: the owner asked for a bigger picture on each row, and a column
    /// ten pixels wider is ten pixels of row. [`Self::MIN_W`] moved with it,
    /// both being the same row with a different amount of name left in it.
    ///
    /// **The first line above stopped being true after that.** The number
    /// went 702 → 900 with nothing written down, and `TRAY_PANEL_W` is 702
    /// to this day: the sheet has been 198 px wider than one row for as long
    /// as it has been 900, and the seam those two constants exist to keep
    /// honest was held by a **floor** — `the_default_width_is_one_whole_row`
    /// asserts `DEFAULT_W >= TRAY_PANEL_W`, which 900 passes by not being
    /// the number the doc says it is. A one-sided bound is the right shape
    /// here, because the slack goes to the columns that flex and more of it
    /// is more name; what was wrong was a sentence claiming an equality the
    /// test never asked for.
    ///
    /// 900 → 1020 on 19.09.2026, the owner asking for the dialog to be
    /// *"etwas größer"*, and it is the **width** that grew for the reason the
    /// second paragraph gives turned the other way up. Measured on the
    /// machine this was asked on, at a 1728 × 1052 window: the band is 1728
    /// wide and 837 tall, so the sheet was taking 52% of the one and 88% of
    /// the other. Height had nowhere left to go — the next stop is a ninth
    /// and a half row at 808, which is 96% of that band and the very thing
    /// [`Self::DEFAULT_H`] refuses — and the width had 800 px of room. 1020
    /// is 59% of it, and all 120 of the new pixels reach the two columns
    /// carrying words.
    pub const DEFAULT_W: f32 = 1020.0;
    /// The chrome, and eight rows and a **half**.
    ///
    /// The half row is the point. A grid was cut to four whole rows because
    /// most of a fifth was space nothing could ever be put in; a list is the
    /// other way round — a row cut through by the bottom edge is what says
    /// the list continues, and it says it without a scrollbar.
    ///
    /// The chrome it is derived from cannot be computed here: the header, the
    /// zone tabs, the controls and the footer are text line boxes, which are
    /// font metrics rather than constants. `TRAY_CHROME_H` in the renderer is
    /// that measurement and `the_default_height_shows_half_a_row` holds this
    /// number to the arithmetic over it.
    ///
    /// It is derived with the **footer present**, which a hand-opened sheet
    /// has no use for: the sheet a question opens is the one whose size
    /// nobody chose, because a sheet opened by hand is furniture the player
    /// drags, resizes and keeps ([`Browser::placement`]).
    ///
    /// It was 649 and eight and a half rows. The owner asked for taller rows
    /// on 14.09.2026, which raises a row from 55.9 to 69.9 — so the count came
    /// down half a row with it and the sheet opened 49 px taller rather than
    /// 119, at 698.
    ///
    /// It was 698 until the zone tabs moved into the title bar later the same
    /// day. That is one row of chrome and one gap — 30 px — and **the sheet
    /// spent them on a row** rather than giving them back: 144 of chrome and
    /// eight and a half rows of 69.87 is 737.9, which is this number. The two
    /// paragraphs above said "seven and a half" for four days and so did
    /// `TRAY_ROWS`' own doc beside the constant, while `TRAY_ROWS` itself read
    /// 8.5 and `the_default_height_shows_half_a_row` held the arithmetic
    /// green the whole time. The count of rows is what the owner chose and
    /// the chrome is what it costs; what the prose got wrong was which way
    /// the 30 px went.
    ///
    /// It did **not** move on 19.09.2026 when the owner asked for a bigger
    /// dialog, and that is a measurement rather than an omission.
    /// [`Self::DEFAULT_W`] carries it: at the window this was asked on the
    /// band is 837 tall and this sheet already takes 88% of it, the next stop
    /// up is 96%, and a list has no size between two halves of a row. The
    /// width is where the room was, so the width is what grew.
    pub const DEFAULT_H: f32 = 738.0;
    /// The clear the sheet keeps between itself and the band's edge.
    const MARGIN: f32 = 12.0;

    /// The sheet a player who has never moved it gets: the default size, or
    /// as much of it as the band has room for, in the middle.
    #[must_use]
    pub fn centred(band: (f32, f32)) -> Self {
        let width = Self::DEFAULT_W;
        let height = Self::DEFAULT_H;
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
