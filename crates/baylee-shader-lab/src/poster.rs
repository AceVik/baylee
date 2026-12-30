//! Old and new pictures side by side with their names on them, for people to
//! judge.

use std::path::{Path, PathBuf};

use ab_glyph::{Font as _, FontVec, PxScale, ScaleFont as _, point};
use anyhow::{Context as _, Result};
use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};

use crate::compare::apart;

/// A cell of the sheet, and the strip above it that holds its words.
const CELL: [u32; 2] = [844, 475];
const WORDS: u32 = 34;
const GAP: u32 = 10;
/// Pairs beside each other.
const PAIRS: u32 = 2;
/// How much of a large picture the close look shows, in its own pixels, and
/// how much of one no larger than a cell.
const CLOSE: [u32; 2] = [422, 237];

/// One moment, drawn by the old shader and by the new.
pub struct Pair {
    /// What it is.
    pub words: String,
    /// The old picture's file.
    pub old: PathBuf,
    /// The new one's.
    pub new: PathBuf,
}

/// The place where two pictures are furthest apart, `size` large, as its
/// upper left corner.
fn furthest(old: &RgbaImage, new: &RgbaImage, size: [u32; 2]) -> [u32; 2] {
    let (width, height) = old.dimensions();
    let step = [size[0] / 2, size[1] / 2];
    let off = |x: u32, y: u32| -> u64 {
        let mut sum = 0;
        for dy in 0..size[1] {
            for dx in 0..size[0] {
                let (a, b) = (old.get_pixel(x + dx, y + dy), new.get_pixel(x + dx, y + dy));
                for channel in 0..3 {
                    let apart = u64::from(a.0[channel].abs_diff(b.0[channel]));
                    sum += apart * apart;
                }
            }
        }
        sum
    };
    let mut best = (0, [(width - size[0]) / 2, (height - size[1]) / 2]);
    let mut y = 0;
    while y + size[1] <= height {
        let mut x = 0;
        while x + size[0] <= width {
            let sum = off(x, y);
            if sum > best.0 {
                best = (sum, [x, y]);
            }
            x += step[0];
        }
        y += step[1];
    }
    best.1
}

/// Writes `words` with its upper left corner at `at`.
fn write(sheet: &mut RgbaImage, font: &FontVec, at: [u32; 2], words: &str) {
    let scale = PxScale::from(25.0);
    let line = font.as_scaled(scale);
    let (mut x, base) = (at[0] as f32, at[1] as f32 + line.ascent());
    for letter in words.chars() {
        let glyph = line.scaled_glyph(letter);
        let next = x + line.h_advance(glyph.id);
        let mut glyph = glyph;
        glyph.position = point(x, base);
        if let Some(drawn) = font.outline_glyph(glyph) {
            let from = drawn.px_bounds().min;
            drawn.draw(|dx, dy, covers| {
                let (px, py) = (from.x as u32 + dx, from.y as u32 + dy);
                if px < sheet.width() && py < sheet.height() {
                    let under = sheet.get_pixel(px, py).0[0];
                    let light = f32::from(under) + (235.0 - f32::from(under)) * covers;
                    sheet.put_pixel(px, py, Rgba([light as u8, light as u8, light as u8, 255]));
                }
            });
        }
        x = next;
    }
}

/// `picture` as large as a cell takes it, and never larger than it is.
fn fitted(picture: &RgbaImage) -> RgbaImage {
    let (w, h) = (picture.width() as f32, picture.height() as f32);
    let scale = (CELL[0] as f32 / w).min(CELL[1] as f32 / h).min(1.0);
    if scale >= 1.0 {
        return picture.clone();
    }
    let size = |of: f32| ((of * scale) as u32).max(1);
    imageops::resize(picture, size(w), size(h), FilterType::Triangle)
}

/// The part of `picture` at `at`, two of a cell's pixels to each of its own.
fn close(picture: &RgbaImage, at: [u32; 2], size: [u32; 2]) -> RgbaImage {
    let part = imageops::crop_imm(picture, at[0], at[1], size[0], size[1]).to_image();
    imageops::resize(&part, size[0] * 2, size[1] * 2, FilterType::Nearest)
}

/// Every pair with its close look: old left, new right, the measures of how
/// far apart they are in the words above.
///
/// # Errors
/// If a file cannot be read.
///
/// # Panics
/// If the two pictures of a pair differ in size.
pub fn sheet(font: &Path, title: &str, pairs: &[Pair]) -> Result<RgbaImage> {
    let bytes = std::fs::read(font).with_context(|| format!("reading {}", font.display()))?;
    let font = FontVec::try_from_vec(bytes).context("a font")?;
    let block = [CELL[0] * 2 + GAP, (CELL[1] + WORDS) * 2 + GAP];
    let rows = u32::try_from(pairs.len())?.div_ceil(PAIRS);
    let size = [
        PAIRS * (block[0] + GAP * 3),
        WORDS * 2 + rows * (block[1] + GAP * 3),
    ];
    let mut sheet = RgbaImage::from_pixel(size[0], size[1], Rgba([26, 26, 28, 255]));
    write(&mut sheet, &font, [GAP, GAP], title);
    for (number, pair) in (0u32..).zip(pairs) {
        let open = |path: &Path| -> Result<RgbaImage> {
            let picture = image::open(path).with_context(|| format!("{}", path.display()))?;
            Ok(picture.to_rgba8())
        };
        let (old, new) = (open(&pair.old)?, open(&pair.new)?);
        let off = apart(&old, &new);
        let left = number % PAIRS * (block[0] + GAP * 3) + GAP;
        let top = number / PAIRS * (block[1] + GAP * 3) + WORDS * 2;
        let near = [CLOSE[0].min(old.width()), CLOSE[1].min(old.height())];
        let at = furthest(&old, &new, near);
        let words = format!(
            "{} · {}x{} · RMSE {:.2}, {:.2} % off by more than 8 of 255",
            pair.words,
            old.width(),
            old.height(),
            off.rmse,
            off.over_eight * 100.0
        );
        let looks = [
            [fitted(&old), fitted(&new)],
            [close(&old, at, near), close(&new, at, near)],
        ];
        let below = format!(
            "where they differ most, twice its size, at {} | {}",
            at[0], at[1]
        );
        for ((line, look), words) in (0u32..).zip(&looks).zip([words, below]) {
            let y = top + line * (CELL[1] + WORDS + GAP);
            write(&mut sheet, &font, [left, y], &words);
            write(&mut sheet, &font, [left + block[0] - 110, y], "new");
            for (column, picture) in (0u32..).zip(look) {
                let x = left + column * (CELL[0] + GAP);
                imageops::replace(&mut sheet, picture, i64::from(x), i64::from(y + WORDS));
            }
        }
    }
    Ok(sheet)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_close_look_goes_where_the_pictures_differ() {
        let old = RgbaImage::from_pixel(64, 48, Rgba([9, 9, 9, 255]));
        let mut new = old.clone();
        assert_eq!(furthest(&old, &new, [16, 16]), [24, 16]);
        new.put_pixel(50, 40, Rgba([90, 9, 9, 255]));
        let [x, y] = furthest(&old, &new, [16, 16]);
        assert!((x..x + 16).contains(&50) && (y..y + 16).contains(&40));
    }
}
