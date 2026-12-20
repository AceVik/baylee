//! The Android launcher icon: an adaptive one (two 108 dp layers the
//! launcher masks and moves), and the plain squares older launchers read.
//!
//! The painting is one opaque picture, so the foreground is the painting
//! itself, scaled until the moon's circle fills the safe zone (the 66 dp
//! circle no mask ever cuts), and fading out at its edges into the
//! background, which is the same sky carried on past them. The cat, its ears
//! and both tips of the moon lie inside that circle; only the wisteria hangs
//! out of it. There is no monochrome layer: the painting has no outline a
//! single tone would keep, and without one a themed home screen shows this
//! icon as it is.
use super::icon;
use anyhow::Result;
use image::{
    Rgba, RgbaImage,
    imageops::{self, FilterType},
};
use std::{fs, path::Path};

/// A layer's side and the circle every mask leaves, in dp.
const LAYER: f64 = 108.0;
const SAFE: f64 = 66.0;
/// The part of the layers a launcher shows, in dp.
const VIEW: f64 = 72.0;
/// The moon's outer circle in the painting, as shares of its side.
const MOON: (f64, f64, f64) = (0.527, 0.457, 0.424);
/// Each density and its pixels a dp.
const DENSITIES: [(&str, f64); 5] = [
    ("mdpi", 1.0),
    ("hdpi", 1.5),
    ("xhdpi", 2.0),
    ("xxhdpi", 3.0),
    ("xxxhdpi", 4.0),
];
const ADAPTIVE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/launcher_background" />
    <foreground android:drawable="@mipmap/launcher_foreground" />
</adaptive-icon>
"#;

/// Both layers, `side` pixels square.
pub(super) fn layers(source: &RgbaImage, side: u32) -> (RgbaImage, RgbaImage) {
    let dp = f64::from(side) / LAYER;
    // One painting side, so that the moon's radius is the safe circle's.
    let size = SAFE / 2.0 * dp / MOON.2;
    let painting = imageops::resize(
        source,
        size.round() as u32,
        size.round() as u32,
        FilterType::Lanczos3,
    );
    let (left, top) = (
        f64::from(side) / 2.0 - MOON.0 * size,
        f64::from(side) / 2.0 - MOON.1 * size,
    );
    let (left, top) = (left.round() as i64, top.round() as i64);
    let edge = i64::from(painting.width()) - 1;
    let at = |x: u32, y: u32| (i64::from(x) - left, i64::from(y) - top);
    // The sky past the painting's edges: each pixel its nearest one's, soft.
    let carried = RgbaImage::from_fn(side, side, |x, y| {
        let (x, y) = at(x, y);
        *painting.get_pixel(x.clamp(0, edge) as u32, y.clamp(0, edge) as u32)
    });
    let background = imageops::blur(&carried, (3.5 * dp) as f32);
    let fade = 2.4 * dp;
    let foreground = RgbaImage::from_fn(side, side, |x, y| {
        let (x, y) = at(x, y);
        if x < 0 || y < 0 || x > edge || y > edge {
            return Rgba([0, 0, 0, 0]);
        }
        let inside = x.min(y).min(edge - x).min(edge - y) as f64;
        let share = (inside / fade).clamp(0.0, 1.0);
        let share = share * share * (3.0 - 2.0 * share);
        let mut pixel = *painting.get_pixel(x as u32, y as u32);
        pixel[3] = (share * 255.0).round() as u8;
        pixel
    });
    (background, foreground)
}

/// What a launcher with a superellipse mask of `power` shows (2 a circle,
/// 4 a squircle, 0 the whole square), `side` pixels.
pub(super) fn masked(source: &RgbaImage, side: u32, power: i32) -> RgbaImage {
    let whole = (f64::from(side) * LAYER / VIEW).round() as u32;
    let (mut both, foreground) = layers(source, whole);
    imageops::overlay(&mut both, &foreground, 0, 0);
    let cut = (whole - side) / 2;
    let mut shown = imageops::crop_imm(&both, cut, cut, side, side).to_image();
    if power > 0 {
        let half = f64::from(side) / 2.0;
        for (x, y, pixel) in shown.enumerate_pixels_mut() {
            let [dx, dy] = [x, y].map(|v| ((f64::from(v) + 0.5 - half) / half).abs());
            let reach = (dx.powi(power) + dy.powi(power)).powf(1.0 / f64::from(power));
            let cover = ((1.0 - reach) * half + 0.5).clamp(0.0, 1.0);
            pixel[3] = (cover * 255.0).round() as u8;
        }
    }
    shown
}

/// Writes the resource directory `baylee-dev` packs into the APK.
pub(super) fn generate(source: &RgbaImage, res: &Path) -> Result<()> {
    for (density, dp) in DENSITIES {
        let dir = res.join(format!("mipmap-{density}"));
        fs::create_dir_all(&dir)?;
        let (background, foreground) = layers(source, (LAYER * dp) as u32);
        image::DynamicImage::ImageRgba8(background)
            .to_rgb8()
            .save(dir.join("launcher_background.png"))?;
        foreground.save(dir.join("launcher_foreground.png"))?;
        icon(source, (48.0 * dp) as u32, false).save(dir.join("launcher.png"))?;
    }
    let adaptive = res.join("mipmap-anydpi-v26");
    fs::create_dir_all(&adaptive)?;
    fs::write(adaptive.join("launcher.xml"), ADAPTIVE)?;
    Ok(())
}

/// The icon under the three common masks, large and as small as a home
/// screen shows it, on a dark and a light ground.
pub(super) fn review(source: &RgbaImage, directory: &Path) -> Result<()> {
    let mut sheet = RgbaImage::from_pixel(1320, 620, Rgba([18, 22, 40, 255]));
    for y in 460..620 {
        for x in 660..1320 {
            sheet.put_pixel(x, y, Rgba([236, 238, 242, 255]));
        }
    }
    for (at, (name, power)) in [("round", 2), ("squircle", 4), ("square", 0)]
        .into_iter()
        .enumerate()
    {
        let large = masked(source, 400, power);
        large.save(directory.join(format!("android-{name}.png")))?;
        imageops::overlay(&mut sheet, &large, 30 + 430 * at as i64, 30);
        for start in [30, 690] {
            let mut x = start + 210 * at as i64;
            for side in [108, 60] {
                imageops::overlay(&mut sheet, &masked(source, side, power), x, 486);
                x += i64::from(side) + 16;
            }
        }
    }
    sheet.save(directory.join("android-masks.png"))?;
    Ok(())
}
