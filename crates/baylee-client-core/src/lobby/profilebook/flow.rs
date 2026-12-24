//! Groups of lines onto pages.
//!
//! A chapter is a list of blocks: a heading and the rows under it, each with
//! its height. Nothing scrolls: what does not fit goes on on the chapter's
//! next leaf, under its heading again, and a heading never stands alone. A
//! block is not torn while it fits on an empty page as a whole.

use super::Side;

/// A heading and its rows.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Block {
    /// The page it belongs to while two lie open.
    pub side: Side,
    /// The heading's height; zero for a block without one.
    pub head: f32,
    /// The rows' heights, from the top.
    pub rows: Vec<f32>,
    /// The space before it, dropped at the top of a page.
    pub gap: f32,
}

/// How the pages lie.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Flow {
    /// Two pages side by side, each block on its own side, this high.
    Spread(f32),
    /// One leaf after another, every block in reading order, in so many
    /// columns this high.
    Pages(usize, f32),
}

/// One heading or row in its place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    /// Which block.
    pub block: usize,
    /// Which of its rows; none for the heading.
    pub row: Option<usize>,
    /// Which column of the leaf; on a spread 0 is the left page.
    pub column: usize,
    /// Its top, from the column's.
    pub y: f32,
    /// Its height.
    pub h: f32,
}

/// What stands on one leaf: a spread, or one page of a small window.
pub type Leaf = Vec<Placed>;

/// Where a column's writing has come to.
#[derive(Clone, Copy, Default)]
struct Pen {
    leaf: usize,
    column: usize,
    y: f32,
}

/// Lays the blocks out. There is always one leaf, if an empty one.
#[must_use]
pub fn flow(blocks: &[Block], how: Flow) -> Vec<Leaf> {
    let mut leaves = vec![Leaf::new()];
    let (columns, height) = match how {
        Flow::Spread(height) => (2, height),
        Flow::Pages(columns, height) => (columns.max(1), height),
    };
    let mut pens = [
        Pen::default(),
        Pen {
            column: 1,
            ..Pen::default()
        },
    ];
    for (at, block) in blocks.iter().enumerate() {
        let spread = matches!(how, Flow::Spread(_));
        let pen = &mut pens[usize::from(spread && block.side == Side::Right)];
        let on = |pen: &mut Pen| {
            if spread || pen.column + 1 >= columns {
                pen.leaf += 1;
                pen.column = if spread { pen.column } else { 0 };
            } else {
                pen.column += 1;
            }
            pen.y = 0.0;
        };
        if pen.y > 0.0 {
            pen.y += block.gap;
        }
        let whole = block.head + block.rows.iter().sum::<f32>();
        if pen.y > 0.0 && pen.y + whole > height + 0.5 && whole <= height + 0.5 {
            on(pen);
        }
        let mut headed = false;
        for (row, h) in block.rows.iter().copied().enumerate() {
            let need = if headed { h } else { block.head + h };
            // Half a unit of grace: heights are sums of rounded lines.
            if pen.y > 0.0 && pen.y + need > height + 0.5 {
                on(pen);
                headed = false;
            }
            let mut put = |row: Option<usize>, h: f32| {
                while leaves.len() <= pen.leaf {
                    leaves.push(Leaf::new());
                }
                leaves[pen.leaf].push(Placed {
                    block: at,
                    row,
                    column: pen.column,
                    y: pen.y,
                    h,
                });
                pen.y += h;
            };
            if !headed && block.head > 0.0 {
                put(None, block.head);
            }
            headed = true;
            put(Some(row), h);
        }
    }
    leaves
}
