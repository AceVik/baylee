//! Compare against a separately reviewed capture, never rewrite the reference.
use anyhow::{Context, Result, ensure};
use image::RgbImage;
use std::path::{Path, PathBuf};

/// Count changed pixels, allowing minor renderer rounding and compression.
fn changes(before: &RgbImage, after: &RgbImage) -> Result<(usize, usize)> {
    ensure!(
        before.dimensions() == after.dimensions(),
        "the capture dimensions changed"
    );
    let pixels = before.len() / 3;
    ensure!(pixels != 0, "capture was empty");
    let changed = before
        .pixels()
        .zip(after.pixels())
        .filter(|(left, right)| left.0.iter().zip(right.0).any(|(&a, b)| a.abs_diff(b) > 24))
        .count();
    Ok((changed, pixels))
}

pub(super) fn compare(path: &Path) -> Result<()> {
    let Some(directory) = std::env::var_os("BAYLEE_E2E_REFERENCE") else {
        return Ok(());
    };
    let reference =
        PathBuf::from(directory).join(path.file_name().context("missing screenshot name")?);
    ensure!(
        reference.canonicalize()? != path.canonicalize()?,
        "reference is the current run"
    );
    let before = image::open(&reference)?.into_rgb8();
    let after = image::open(path)?.into_rgb8();
    let (changed, pixels) = changes(&before, &after)?;
    eprintln!("{}: {changed}/{pixels} pixels differ", path.display());
    // Allow renderer drift, and report a significant disagreement with
    // the separately reviewed baseline.
    ensure!(
        changed <= pixels / 16,
        "visually changed {changed}/{pixels} pixels"
    );
    Ok(())
}

#[test]
fn rounding_is_ignored_but_missing_content_and_size_changes_are_visible() -> Result<()> {
    let baseline = RgbImage::new(32, 16);
    let mut actual = RgbImage::from_pixel(32, 16, image::Rgb([7, 13, 9]));
    assert_eq!(changes(&baseline, &actual)?, (0, 512));
    actual.put_pixel(1, 2, image::Rgb([255, 0, 0]));
    assert_eq!(changes(&baseline, &actual)?, (1, 512));
    assert!(changes(&baseline, &RgbImage::new(16, 32)).is_err());
    Ok(())
}
