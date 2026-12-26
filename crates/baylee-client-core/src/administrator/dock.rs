//! Where the hands of a followed table stand: side by side in the room the
//! hand has at a player's own table, in one row or in two.

/// Between two cards of a hand that has the room for it.
pub const FAN_GAP: f32 = 4.0;

/// Between two hands.
const CELL_GAP: f32 = 12.0;

/// Between two rows of hands.
const ROW_GAP: f32 = 4.0;

/// A card's height for one of its width.
const TALL: f32 = 88.0 / 63.0;

/// The hand every seat has room for before the longest one decides: the size
/// a hand is kept at.
const USUAL: usize = 7;

/// And how many of a longer one are counted. A hand past it overlaps more.
const MOST: usize = 14;

/// How much of each card's width a hand leaves in sight, as a player's own
/// hand does.
const IN_SIGHT: f32 = 0.3;

/// One seat's place, in the room's own logical pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cell {
    /// From the left edge of the room.
    pub left: f32,
    /// From its upper edge.
    pub top: f32,
    /// How wide.
    pub width: f32,
    /// How tall, the head included.
    pub height: f32,
}

/// The hands of a table, laid out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dock {
    /// Hands in a row.
    pub across: usize,
    /// Rows.
    pub rows: usize,
    /// A hand's width.
    pub width: f32,
    /// A hand's height, the head included.
    pub height: f32,
    /// A card's width.
    pub card_w: f32,
    /// A card's height.
    pub card_h: f32,
}

impl Dock {
    /// Places `seats` hands, the longest of them `longest` cards, in a room of
    /// `width` by `height`, each under a head `head` tall. `None` without a
    /// seat or without the room for one card.
    ///
    /// One row shows the larger cards and two the longer hands, so the
    /// arrangement is the one that shows more of each card's face.
    #[must_use]
    pub fn plan(
        seats: usize,
        longest: usize,
        (width, height): (f32, f32),
        head: f32,
    ) -> Option<Self> {
        let cards = longest.clamp(USUAL, MOST);
        (1..=2_usize)
            .filter(|rows| *rows <= seats)
            .filter_map(|rows| Self::in_rows((seats, rows), cards, (width, height), head))
            .reduce(|one, two| {
                if two.seen(cards) > one.seen(cards) {
                    two
                } else {
                    one
                }
            })
    }

    #[allow(clippy::cast_precision_loss)] // a table has eight seats
    fn in_rows(
        (seats, rows): (usize, usize),
        cards: usize,
        (width, height): (f32, f32),
        head: f32,
    ) -> Option<Self> {
        let across = seats.div_ceil(rows);
        let share = |room: f32, parts: usize, gap: f32| {
            gap.mul_add(-(parts.saturating_sub(1) as f32), room) / parts as f32
        };
        let (cell_w, cell_h) = (share(width, across, CELL_GAP), share(height, rows, ROW_GAP));
        let widest = cell_w / IN_SIGHT.mul_add(cards.saturating_sub(1) as f32, 1.0);
        let card_h = (cell_h - head).min(widest * TALL);
        (card_h > 0.0 && cell_w > 0.0).then_some(Self {
            across,
            rows,
            width: cell_w,
            height: cell_h,
            card_w: card_h / TALL,
            card_h,
        })
    }

    /// How much of a card's face is in sight in a hand of `cards`.
    fn seen(&self, cards: usize) -> f32 {
        self.step(cards).min(self.card_w) * self.card_h
    }

    /// From one card's left edge to the next one's in a hand of `cards`: side
    /// by side while they fit, and overlapping where they do not. The last
    /// card always ends inside the hand's width.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // a hand of cards
    pub fn step(&self, cards: usize) -> f32 {
        let beside = self.card_w + FAN_GAP;
        match cards.saturating_sub(1) {
            0 => beside,
            between => ((self.width - self.card_w) / between as f32).clamp(0.0, beside),
        }
    }

    /// Where the hand of the seat drawn at `at` stands.
    #[must_use]
    #[allow(clippy::cast_precision_loss)] // a table has eight seats
    pub fn cell(&self, at: usize) -> Cell {
        let (row, column) = (at / self.across.max(1), at % self.across.max(1));
        Cell {
            left: column as f32 * (self.width + CELL_GAP),
            top: row as f32 * (self.height + ROW_GAP),
            width: self.width,
            height: self.height,
        }
    }
}
