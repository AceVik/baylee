//! Card pictures from the CDNs, the gateway mirror and disk all cross the
//! same boundary before Bevy decodes them. The background fill checks only
//! headers, never decompressing a full image just to file it.

use image::{ImageDecoder as _, ImageFormat, ImageReader};
use std::fs::{File, Metadata};
use std::io::{self, Read as _};
use std::path::Path;

/// Bound the encoded input before even the JPEG header reader takes a copy.
pub(super) const LARGEST: u64 = 16 * 1024 * 1024;
/// Scryfall's largest is 745 × 1040. Allow some headroom for crops while
/// bounding both the longest side and the expanded RGBA8 texture.
const LONGEST_SIDE: u32 = 2048;
const MAX_RGBA_BYTES: u64 = 8 * 1024 * 1024;

pub(super) fn picture_fits(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() as u64 > LARGEST {
        return false;
    }
    // Both origins serve .jpg. Use exactly the decoder Bevy will select
    // by extension, even if a mirror sends a different image format.
    let mut reader = ImageReader::with_format(io::Cursor::new(bytes), ImageFormat::Jpeg);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(LONGEST_SIDE);
    limits.max_image_height = Some(LONGEST_SIDE);
    limits.max_alloc = Some(MAX_RGBA_BYTES);
    reader.limits(limits);
    let Ok(header) = reader.into_decoder() else {
        return false;
    };
    // max_alloc is advisory. Enforce the decoded and uploaded sizes here,
    // including the alpha channel Bevy adds to RGB pictures.
    let (width, height) = header.dimensions();
    width > 0
        && height > 0
        && u64::from(width) * u64::from(height) <= MAX_RGBA_BYTES / 4
        && header.total_bytes() <= MAX_RGBA_BYTES
}

/// The metadata-only check used when listing the cache for a fill.
pub(crate) fn possible_file(meta: &Metadata) -> bool {
    meta.is_file() && (1..=LARGEST).contains(&meta.len())
}

/// Size the read from the open handle. A file that grows during the read
/// is a miss and cannot cause an unbounded allocation.
pub(super) fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut file = File::open(path)?;
    let meta = file.metadata()?;
    if !possible_file(&meta) {
        return Ok(None);
    }
    let len = usize::try_from(meta.len()).map_err(io::Error::other)?;
    let mut bytes = vec![0; len];
    file.read_exact(&mut bytes)?;
    Ok((file.read(&mut [0])? == 0 && picture_fits(&bytes)).then_some(bytes))
}

#[cfg(test)]
pub(crate) fn test_jpeg() -> &'static [u8] {
    static ONE_PIXEL: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    ONE_PIXEL.get_or_init(|| {
        let mut out = io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(1, 1)
            .write_to(&mut out, ImageFormat::Jpeg)
            .expect("one pixel of JPEG");
        out.into_inner()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_header_cannot_ask_for_an_oversized_texture() {
        let header = |width: u16, height: u16| {
            let mut jpeg = test_jpeg().to_vec();
            let sof = jpeg
                .windows(2)
                .position(|w| w == [0xff, 0xc0])
                .expect("SOF0");
            jpeg[sof + 5..sof + 7].copy_from_slice(&height.to_be_bytes());
            jpeg[sof + 7..sof + 9].copy_from_slice(&width.to_be_bytes());
            jpeg
        };
        assert!(picture_fits(&header(745, 1040)));
        assert!(picture_fits(&header(2048, 1024)));
        assert!(!picture_fits(&header(2048, 1025)));
        assert!(!picture_fits(&header(2049, 1)));
        assert!(!picture_fits(&header(1, 2049)));
        assert!(!picture_fits(&header(0, 1)));
    }
}
