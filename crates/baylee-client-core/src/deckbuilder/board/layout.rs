//! Fit by spending spare width on continuations of the longest columns.
//! Below the readable pitch the surface grows downwards.

use super::{Card, Column, Heading};

const GAP: f32 = 8.;

/// Keep copy counts on the table, clear of the print and its neighbour.
fn gutter(column: &Column) -> f32 {
    if usize::try_from(column.count).unwrap_or_default() > column.cards.len() {
        if column.count >= 100 { 42. } else { 32. }
    } else {
        0.
    }
}
/// Reserved vertical space for the label and share.
pub const HEAD: f32 = 34.;

fn units(n: usize) -> f32 {
    f32::from(u16::try_from(n).unwrap_or(u16::MAX))
}

/// A rectangle in content coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    /// Left.
    pub x: f32,
    /// Top.
    pub y: f32,
    /// Horizontal extent.
    pub width: f32,
    /// Vertical extent.
    pub height: f32,
}

impl Bounds {
    /// Whether the selection rectangle touches this name bar.
    #[must_use]
    pub fn intersects(self, a: [f32; 2], b: [f32; 2]) -> bool {
        self.x < a[0].max(b[0])
            && self.x + self.width > a[0].min(b[0])
            && self.y < a[1].max(b[1])
            && self.y + self.height > a[1].min(b[1])
    }
}

/// One card in a stack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Row it represents.
    pub card: Card,
    /// Entire picture.
    pub rect: Bounds,
    /// Only this part of the picture takes presses and box selection.
    pub exposed: f32,
    /// How much of its width does, where cards lie over one another sideways.
    pub reach: f32,
}

impl Place {
    /// The part no other card lies over.
    #[must_use]
    pub const fn open(&self) -> Bounds {
        Bounds {
            x: self.rect.x,
            y: self.rect.y,
            width: self.reach,
            height: self.exposed,
        }
    }
}

/// Measured contents of a board or sideboard.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layout {
    /// Column indices and the rectangles spanning their stacks.
    pub heads: Vec<(usize, Bounds)>,
    /// Pictures in drawing order.
    pub places: Vec<Place>,
    /// Scroll extent.
    pub height: f32,
    /// Chosen width of an ordinary card.
    pub width: f32,
}

/// Space available after the toolbar and strips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    /// Viewport width.
    pub width: f32,
    /// Viewport height.
    pub height: f32,
    /// Minimum height of a name bar, including touch reach.
    pub bar: f32,
    /// Explicit width from the slider, or automatic.
    pub size: Option<f32>,
}

impl Area {
    fn pitch(self, width: f32) -> f32 {
        self.bar.max(width * 0.19)
    }

    fn capacity(self, width: f32) -> usize {
        let room = self.height - HEAD - width * 1.4;
        let pitch = self.pitch(width);
        // Neither the deck nor a continuation of it can exceed 250 rows.
        1 + (1..250_u16)
            .take_while(|i| f32::from(*i) * pitch <= room)
            .count()
    }

    fn fits(self, columns: &[Column], w: f32) -> bool {
        let mut left = self.width + GAP;
        let cap = self.capacity(w);
        for col in columns {
            let n = col.cards.len().max(1);
            let stacks = match col.heading {
                Heading::Grid | Heading::Side => {
                    let rows = (1..=250_u16)
                        .take_while(|r| f32::from(*r) * (w * 1.4 + GAP) <= self.height + GAP)
                        .count();
                    if rows == 0 {
                        return false;
                    }
                    n.div_ceil(rows)
                }
                Heading::Leaders => {
                    left -= w * 1.22 + GAP;
                    if HEAD + 1.4 * w * 1.22 + units(n - 1) * self.pitch(w * 1.22) > self.height {
                        return false;
                    }
                    continue;
                }
                _ => {
                    if HEAD + 1.4 * w > self.height {
                        return false;
                    }
                    n.div_ceil(cap)
                }
            };
            left -= units(stacks) * (w + gutter(col) + GAP);
        }
        left >= 0.
    }

    fn chosen(self, columns: &[Column]) -> f32 {
        let limit = self.width.max(1.);
        if let Some(size) = self.size {
            return size.clamp(80., 240.).min(limit);
        }
        let mut low = if columns
            .iter()
            .any(|c| matches!(c.heading, Heading::Grid | Heading::Side))
        {
            64_u16
        } else {
            84
        };
        let mut high = 195_u16;
        while low < high {
            let mid = (low + high).div_ceil(2);
            if self.fits(columns, f32::from(mid)) {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        f32::from(low).min(limit)
    }

    /// Main and side are separate scroll surfaces. Heads span continuations.
    #[must_use]
    pub fn layout(self, columns: &[Column]) -> Layout {
        let w = self.chosen(columns);
        let mut out = Layout {
            width: w,
            ..Layout::default()
        };
        let mut x = 0.;
        let mut y = 0.;
        let cap = self.capacity(w);
        for (index, col) in columns.iter().enumerate() {
            let leader = col.heading == Heading::Leaders;
            let grid = matches!(col.heading, Heading::Grid | Heading::Side);
            let width = if leader {
                (w * 1.22).min(self.width)
            } else {
                w
            };
            let gutter = gutter(col).min((self.width - 1.).max(0.));
            let width = width.min(self.width - gutter);
            let pitch = width + gutter + GAP;
            let height = width * 1.4;
            if x + width + gutter > self.width {
                x = 0.;
                y = out.height + GAP;
            }
            if grid {
                x = self.spread(col, &mut out, [x, y], [width, gutter]);
                continue;
            }
            let n = col.cards.len().max(1);
            let spare = (self.width - x + GAP) / pitch;
            let room = (1..=250_u16)
                .take_while(|i| f32::from(*i) <= spare)
                .count()
                .max(1);
            let stacks = if leader { 1 } else { n.div_ceil(cap).min(room) };
            let head = Bounds {
                x,
                y,
                width: units(stacks) * pitch - GAP,
                height: HEAD,
            };
            out.heads.push((index, head));
            let per = n.div_ceil(stacks);
            let step = ((self.height - y - HEAD - height) / units(per.saturating_sub(1).max(1)))
                .min(if leader { height + GAP } else { width * 0.36 })
                .floor()
                .max(self.pitch(width));
            out.height = out.height.max(y + HEAD + height);
            for (lane, cards) in col.cards.chunks(per).enumerate() {
                let left = x + units(lane) * pitch;
                for (i, &card) in cards.iter().enumerate() {
                    let top = y + HEAD + units(i) * step;
                    let rect = Bounds {
                        x: left,
                        y: top,
                        width,
                        height,
                    };
                    let exposed = if i + 1 == cards.len() {
                        height
                    } else {
                        step.min(height)
                    };
                    out.places.push(Place {
                        card,
                        rect,
                        exposed,
                        reach: width,
                    });
                    out.height = out.height.max(top + height);
                }
            }
            x += head.width + GAP;
        }
        out
    }

    /// Whole pictures in rows from `at` on. Returns where the next would stand.
    fn spread(self, col: &Column, out: &mut Layout, at: [f32; 2], size: [f32; 2]) -> f32 {
        let [left, mut y] = at;
        let [width, gutter] = size;
        let (height, pitch) = (width * 1.4, width + gutter + GAP);
        // A sideboard stays one row for as long as every card shows enough of
        // itself to be told apart.
        let gaps = units(col.cards.len().saturating_sub(1).max(1));
        let fan = ((self.width - left - width - gutter) / gaps).floor();
        let fanned =
            col.heading == Heading::Side && fan < pitch && fan >= self.bar.max(width * 0.4);
        let (step, reach) = if fanned { (fan, fan) } else { (pitch, width) };
        let mut x = left;
        for (i, &card) in col.cards.iter().enumerate() {
            if x + width + gutter > self.width {
                x = left;
                y += height + GAP;
            }
            out.places.push(Place {
                card,
                rect: Bounds {
                    x,
                    y,
                    width,
                    height,
                },
                exposed: height,
                reach: if i + 1 == col.cards.len() {
                    width
                } else {
                    reach
                },
            });
            out.height = out.height.max(y + height);
            x += step;
        }
        x
    }
}
