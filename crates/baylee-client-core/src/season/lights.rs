//! The lights on the tree: every candle, glass ball and star that shines by
//! itself, read from the table the painting was made with, and sorted into
//! cells, so that the shader asks only the few that reach a pixel.

use serde::Deserialize;

/// The grid the tree is divided into.
pub const CELLS: (usize, usize) = (6, 12);
/// How many lights a cell can name.
pub const EACH: usize = 16;
/// How many lights a tree can have.
pub const LIGHTS: usize = 64;

/// What shines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A flame, which flickers.
    Candle,
    /// A glass ball, which glints now and then.
    Ball,
    /// A fairy light or a lantern, which twinkles softly.
    Lamp,
    /// The star at the top, which glows.
    Star,
    /// One of the highlights the painter set brightest, on glass, brass or
    /// ribbon: every few seconds one of them flashes.
    Spark,
}

impl Kind {
    /// How far its light reaches, in radii of the thing itself.
    #[must_use]
    pub const fn reach(self) -> f32 {
        match self {
            Self::Candle => 17.0,
            Self::Ball => 2.4,
            Self::Lamp => 7.0,
            Self::Star => 3.6,
            Self::Spark => 14.0,
        }
    }
}

/// One light. Lengths are shares of the tree's height, so that the shader
/// can measure a distance; `x` runs to the tree's width over its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// What shines.
    pub kind: Kind,
    /// Its middle.
    pub at: (f32, f32),
    /// The radius of the thing itself.
    pub size: f32,
    /// Its colour, in linear light.
    pub colour: [f32; 3],
    /// Where in its rhythm it begins, 0 to 1.
    pub phase: f32,
}

/// The lights of one tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Lights {
    /// All of them.
    pub all: Vec<Light>,
    /// For each cell, row by row, which of them reach it: their places in
    /// `all`, and `u8::MAX` for none.
    pub cells: [[u8; EACH]; CELLS.0 * CELLS.1],
}

/// The table as the painting's makers wrote it: places in per cent of the
/// tree's picture, sizes in per cent of its width.
#[derive(Deserialize)]
struct Table {
    lights: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    kind: Kind,
    x: f32,
    y: f32,
    r: f32,
    tint: String,
    phase: f32,
}

/// `#rrggbb` in linear light.
fn linear(colour: &str) -> Option<[f32; 3]> {
    let hex = colour.strip_prefix('#').filter(|hex| hex.len() == 6)?;
    let mut out = [0.0; 3];
    for (i, channel) in out.iter_mut().enumerate() {
        let byte = u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()?;
        let c = f32::from(byte) / 255.0;
        *channel = if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        };
    }
    Some(out)
}

impl Lights {
    /// Reads the table of a tree that is this many times as wide as high.
    /// `None` for one that is not ours.
    #[must_use]
    pub fn read(text: &str, wide: f32) -> Option<Self> {
        let table: Table = serde_json::from_str(text).ok()?;
        if wide <= 0.0 || table.lights.len() > LIGHTS {
            return None;
        }
        let light = |row: &Row| {
            Some(Light {
                kind: row.kind,
                at: (row.x / 100.0 * wide, row.y / 100.0),
                size: row.r / 100.0 * wide,
                colour: linear(&row.tint)?,
                phase: row.phase,
            })
        };
        let all = table.lights.iter().map(light).collect::<Option<Vec<_>>>()?;
        Some(Self {
            cells: cells(&all, wide)?,
            all,
        })
    }
}

/// Which lights reach which cell, or `None` if one is reached by too many.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // under a hundred
fn cells(lights: &[Light], wide: f32) -> Option<[[u8; EACH]; CELLS.0 * CELLS.1]> {
    let mut cells = [[u8::MAX; EACH]; CELLS.0 * CELLS.1];
    let size = (wide / CELLS.0 as f32, 1.0 / CELLS.1 as f32);
    for (i, cell) in cells.iter_mut().enumerate() {
        let (column, row) = (i % CELLS.0, i / CELLS.0);
        let from = (column as f32 * size.0, row as f32 * size.1);
        // The cells at the rim have what lies beyond the tree too.
        let outside = |v: f32, from: f32, size: f32, first: bool, last: bool| {
            let low = if first { 0.0 } else { (from - v).max(0.0) };
            let high = if last {
                0.0
            } else {
                (v - from - size).max(0.0)
            };
            low.max(high)
        };
        let mut free = cell.iter_mut();
        for (n, light) in lights.iter().enumerate() {
            let x = outside(
                light.at.0,
                from.0,
                size.0,
                column == 0,
                column + 1 == CELLS.0,
            );
            let y = outside(light.at.1, from.1, size.1, row == 0, row + 1 == CELLS.1);
            if x.hypot(y) < light.size * light.kind.reach() {
                *free.next()? = n as u8;
            }
        }
    }
    Some(cells)
}
