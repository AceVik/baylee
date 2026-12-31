//! How far two pictures of the same moment are apart.

use image::{Rgba, RgbaImage};

/// The measures `docs/client/perf-client.md` is written in.
#[derive(Clone, Copy, Debug, Default)]
pub struct Apart {
    /// Root of the mean square difference, in 8-bit levels, over the three
    /// colours.
    pub rmse: f64,
    /// Share of pixels with a colour off by more than two levels, 0 to 1.
    pub over_two: f64,
    /// The same with more than eight.
    pub over_eight: f64,
    /// The largest difference of any colour.
    pub most: u8,
}

/// Holds `after` against `before`.
///
/// # Panics
/// If the pictures differ in size.
#[must_use]
pub fn apart(before: &RgbaImage, after: &RgbaImage) -> Apart {
    assert_eq!(before.dimensions(), after.dimensions(), "two sizes");
    let (mut squares, mut two, mut eight, mut most) = (0.0f64, 0u64, 0u64, 0u8);
    for (a, b) in before.pixels().zip(after.pixels()) {
        let mut worst = 0u8;
        for channel in 0..3 {
            let off = a.0[channel].abs_diff(b.0[channel]);
            squares += f64::from(off).powi(2);
            worst = worst.max(off);
        }
        two += u64::from(worst > 2);
        eight += u64::from(worst > 8);
        most = most.max(worst);
    }
    let pixels = f64::from(before.width()) * f64::from(before.height());
    Apart {
        rmse: (squares / (pixels * 3.0)).sqrt(),
        over_two: two as f64 / pixels,
        over_eight: eight as f64 / pixels,
        most,
    }
}

/// Before, after and sixteen times their difference, one under the other
/// where they are wide and side by side where they are tall.
#[must_use]
pub fn sheet(before: &RgbaImage, after: &RgbaImage) -> RgbaImage {
    const GAP: u32 = 8;
    let (width, height) = before.dimensions();
    let wide = width >= height;
    let mut sheet = if wide {
        RgbaImage::new(width, height * 3 + GAP * 2)
    } else {
        RgbaImage::new(width * 3 + GAP * 2, height)
    };
    let mut difference = RgbaImage::new(width, height);
    for ((a, b), out) in before
        .pixels()
        .zip(after.pixels())
        .zip(difference.pixels_mut())
    {
        let off = |c: usize| a.0[c].abs_diff(b.0[c]).saturating_mul(16);
        *out = Rgba([off(0), off(1), off(2), 255]);
    }
    for (number, picture) in [before, after, &difference].into_iter().enumerate() {
        let along = number as i64;
        let (x, y) = if wide {
            (0, along * i64::from(height + GAP))
        } else {
            (along * i64::from(width + GAP), 0)
        };
        image::imageops::replace(&mut sheet, picture, x, y);
    }
    sheet
}

/// Every picture small, in the order given, on one page.
#[must_use]
pub fn page(pictures: &[RgbaImage]) -> RgbaImage {
    const ACROSS: u32 = 8;
    const CELL: (u32, u32) = (400, 240);
    let rows = u32::try_from(pictures.len())
        .unwrap_or(0)
        .div_ceil(ACROSS)
        .max(1);
    let grey = Rgba([60, 60, 60, 255]);
    let mut page = RgbaImage::from_pixel(ACROSS * CELL.0, rows * CELL.1, grey);
    for (at, picture) in (0u32..).zip(pictures) {
        let (w, h) = (f64::from(picture.width()), f64::from(picture.height()));
        let scale = (f64::from(CELL.0 - 8) / w)
            .min(f64::from(CELL.1 - 8) / h)
            .min(1.0);
        let small = image::imageops::resize(
            picture,
            (w * scale) as u32,
            (h * scale) as u32,
            image::imageops::FilterType::Triangle,
        );
        let (x, y) = (at % ACROSS * CELL.0 + 4, at / ACROSS * CELL.1 + 4);
        image::imageops::replace(&mut page, &small, i64::from(x), i64::from(y));
    }
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_picture_is_not_apart_and_one_pixel_is_counted() {
        let one = RgbaImage::from_pixel(10, 10, Rgba([40, 40, 40, 255]));
        let mut two = one.clone();
        assert!(apart(&one, &two).rmse < f64::EPSILON);
        two.put_pixel(3, 3, Rgba([40, 60, 40, 255]));
        let found = apart(&one, &two);
        assert_eq!(found.most, 20);
        assert!((found.over_eight - 0.01).abs() < 1e-9);
        assert!((found.rmse - (400.0f64 / 300.0).sqrt()).abs() < 1e-9);
        assert_eq!(sheet(&one, &two).dimensions(), (10, 46));
    }
}
