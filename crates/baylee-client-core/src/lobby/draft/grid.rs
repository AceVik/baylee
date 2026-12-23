//! How large the cards of an open pack are, and where they stand.
//!
//! Every card of a pack is seen at once: a drafter compares them, so none may
//! hide below an edge. Where that would make them too small to read, a window
//! as low as a phone's, they stand in one row that moves sideways instead.

/// A printed card's width over its height.
pub const RATIO: f32 = 63.0 / 88.0;
/// A card is never drawn wider: past this the print gains nothing.
pub const WIDEST: f32 = 260.0;
/// Below this width a card's name can no longer be read off its print.
pub const NARROWEST: f32 = 120.0;
/// How many columns a pack may stand in.
const COLUMNS: std::ops::RangeInclusive<usize> = 4..=8;
/// Of the row's width, how much one card may take: the next one shows, so
/// nobody takes the first card for the only one.
const ROW_SHARE: f32 = 0.72;

/// The cards of one pack in their area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PackLayout {
    /// All of them at once.
    Grid {
        /// Cards beside each other in a full row.
        columns: usize,
        /// Rows, the last of which may be short.
        rows: usize,
        /// One card's width.
        width: f32,
    },
    /// One row that moves sideways and comes to rest on a card.
    Row {
        /// One card's width.
        width: f32,
    },
}

impl PackLayout {
    /// The layout of `count` cards in an area of `width` by `height`, `gap`
    /// apart. `row` asks for the sideways row whatever the size, as a phone
    /// held sideways does.
    ///
    /// Among four to eight columns the widest card wins, then fewer rows,
    /// then fewer columns.
    #[must_use]
    pub fn of(count: usize, width: f32, height: f32, gap: f32, row: bool) -> Self {
        let side_by_side = Self::Row {
            width: (height * RATIO)
                .min(width * ROW_SHARE)
                .min(WIDEST)
                .floor()
                .max(1.0),
        };
        if row {
            return side_by_side;
        }
        let share = |room: f32, parts: usize| {
            let parts = parts as f32;
            (room - gap * (parts - 1.0)) / parts
        };
        let mut best: Option<(f32, usize, usize)> = None;
        for columns in COLUMNS {
            let rows = count.div_ceil(columns).max(1);
            let card = share(width, columns)
                .min(share(height, rows) * RATIO)
                .min(WIDEST)
                .floor();
            if best.is_none_or(|(widest, fewest, _)| {
                card > widest || ((card - widest).abs() < 0.5 && rows < fewest)
            }) {
                best = Some((card, rows, columns));
            }
        }
        match best {
            Some((width, rows, columns)) if width >= NARROWEST => Self::Grid {
                columns,
                rows,
                width,
            },
            _ => side_by_side,
        }
    }

    /// One card's width.
    #[must_use]
    pub const fn width(self) -> f32 {
        match self {
            Self::Grid { width, .. } | Self::Row { width } => width,
        }
    }

    /// One card's height.
    #[must_use]
    pub fn height(self) -> f32 {
        self.width() / RATIO
    }

    /// Whether the cards stand in the row that moves sideways.
    #[must_use]
    pub const fn sideways(self) -> bool {
        matches!(self, Self::Row { .. })
    }

    /// The card an arrow key leads to from `at`. Left and right walk the pack
    /// through its rows; up and down keep the column, on a short last row the
    /// nearest card of it. An edge holds: nothing wraps round a pack.
    #[must_use]
    pub fn step(self, count: usize, at: usize, step: Step) -> usize {
        let last = count.saturating_sub(1);
        let at = at.min(last);
        let Self::Grid { columns, rows, .. } = self else {
            return match step {
                Step::Left | Step::Up => at.saturating_sub(1),
                Step::Right | Step::Down => (at + 1).min(last),
            };
        };
        // A short last row stands centred, so the card under a column is
        // found by where it is drawn and not by its number.
        let shift = |row: usize| {
            let held = if row + 1 == rows {
                count - row * columns
            } else {
                columns
            };
            (held, (columns - held) as f32 / 2.0)
        };
        let (row, column) = (at / columns, at % columns);
        let middle = column as f32 + shift(row).1;
        let onto = |row: usize| {
            let (held, start) = shift(row);
            let column = (middle - start).round().max(0.0) as usize;
            row * columns + column.min(held - 1)
        };
        match step {
            Step::Left => at.saturating_sub(1),
            Step::Right => (at + 1).min(last),
            Step::Up if row > 0 => onto(row - 1),
            Step::Down if row + 1 < rows => onto(row + 1),
            Step::Up | Step::Down => at,
        }
    }
}

/// An arrow key's direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// To the card before.
    Left,
    /// To the card after.
    Right,
    /// To the row above.
    Up,
    /// To the row below.
    Down,
}

#[cfg(test)]
mod tests;
