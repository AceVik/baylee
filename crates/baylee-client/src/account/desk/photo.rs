//! Reading the player's photo and making the picture that is sent.
//!
//! The file is untrusted. Its kind is told by its first bytes, its claimed
//! sides are checked before a pixel is decoded, and the decoder may allocate
//! only so much. What is sent is encoded anew from the pixels, so no metadata
//! of the file leaves the device.

use baylee_client_core::picture::{Crop, MAX_PIXELS, MAX_SIDE, sides_ok};
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::imageops::FilterType;
use image::{
    DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, Limits, RgbaImage,
};
use std::io::Cursor;

/// The longest side the client works on: enough that the smallest useful
/// square is still sharp, and within every graphics card's texture size.
const WORKED: u32 = 3072;

/// Why a file is no picture for a profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    /// Not a PNG, JPEG or WebP, or a broken one.
    NoPicture,
    /// Its sides are too small or too large.
    Sides,
    /// The file is larger than any that is read.
    Bytes,
}

/// Decodes a file upright and no larger than [`WORKED`].
pub(crate) fn read(bytes: &[u8]) -> Result<RgbaImage, Trouble> {
    if bytes.len() as u64 > baylee_client_core::picture::MAX_FILE {
        return Err(Trouble::Bytes);
    }
    let format = image::guess_format(bytes)
        .ok()
        .filter(|f| matches!(f, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP))
        .ok_or(Trouble::NoPicture)?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    // Four bytes a pixel, and the decoder's own working memory.
    limits.max_alloc = Some(MAX_PIXELS * 6);
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|error| match error {
        image::ImageError::Limits(_) => Trouble::Sides,
        _ => Trouble::NoPicture,
    })?;
    let (width, height) = decoder.dimensions();
    // Pixels of two bytes a channel take twice the memory: such a picture may
    // have half as many.
    if !sides_ok(width, height) || decoder.total_bytes() > MAX_PIXELS * 4 {
        return Err(Trouble::Sides);
    }
    let upright = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut picture = DynamicImage::from_decoder(decoder).map_err(|_| Trouble::NoPicture)?;
    if width.max(height) > WORKED {
        picture = picture.resize(WORKED, WORKED, FilterType::Triangle);
    }
    picture.apply_orientation(upright);
    Ok(picture.into_rgba8())
}

/// The square PNG that is sent: the pixels of `crop` and nothing else.
pub(crate) fn cut(picture: &RgbaImage, crop: &Crop) -> Result<Vec<u8>, Trouble> {
    let (x, y, side) = crop.pixels();
    let square = image::imageops::crop_imm(picture, x, y, side, side).to_image();
    let out = crop.out();
    let square = if out == side {
        square
    } else {
        image::imageops::resize(&square, out, out, FilterType::Lanczos3)
    };
    let mut png = Vec::new();
    PngEncoder::new_with_quality(&mut png, CompressionType::Best, PngFilter::Adaptive)
        .write_image(&square, out, out, image::ExtendedColorType::Rgba8)
        .map_err(|_| Trouble::NoPicture)?;
    Ok(png)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    const RED: Rgba<u8> = Rgba([220, 30, 30, 255]);
    const BLUE: Rgba<u8> = Rgba([30, 30, 220, 255]);

    /// Left half red, right half blue.
    fn halves(width: u32, height: u32) -> RgbaImage {
        RgbaImage::from_fn(width, height, |x, _| if x < width / 2 { RED } else { BLUE })
    }

    fn encoded(picture: &RgbaImage, format: ImageFormat) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        let picture = DynamicImage::ImageRgba8(picture.clone());
        let picture = if format == ImageFormat::Jpeg {
            DynamicImage::ImageRgb8(picture.into_rgb8())
        } else {
            picture
        };
        picture.write_to(&mut bytes, format).expect("encodes");
        bytes.into_inner()
    }

    /// A JPEG whose `Exif` says "turn me a quarter to the right" and where
    /// it was taken (a made-up place, as bytes to look for).
    fn phone_photo() -> Vec<u8> {
        let jpeg = encoded(&halves(64, 32), ImageFormat::Jpeg);
        let place = b"52.0000N 13.0000E";
        let mut tiff = b"MM\0\x2a\0\0\0\x08".to_vec();
        // Two entries: Orientation = 6, and ImageDescription with the place.
        tiff.extend([0, 2]);
        tiff.extend([0x01, 0x0e, 0, 2, 0, 0, 0, 17, 0, 0, 0, 38]);
        tiff.extend([0x01, 0x12, 0, 3, 0, 0, 0, 1, 0, 6, 0, 0]);
        tiff.extend([0, 0, 0, 0]);
        tiff.extend(place);
        let mut exif = b"Exif\0\0".to_vec();
        exif.extend(tiff);
        let length = u16::try_from(exif.len() + 2).expect("short").to_be_bytes();
        let mut photo = jpeg[..2].to_vec();
        photo.extend([0xff, 0xe1]);
        photo.extend(length);
        photo.extend(exif);
        photo.extend(&jpeg[2..]);
        photo
    }

    /// The names of a PNG's chunks.
    fn chunks(png: &[u8]) -> Vec<String> {
        let mut at = 8;
        let mut names = Vec::new();
        while let Some(head) = png.get(at..at + 8) {
            let length = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
            names.push(String::from_utf8_lossy(&head[4..]).into_owned());
            at += length + 12;
        }
        names
    }

    /// A phone's photo is turned upright, and what is sent holds pixels and
    /// nothing else: the place it was taken stays on the device.
    #[test]
    fn a_photo_is_turned_upright_and_loses_its_metadata() {
        let photo = phone_photo();
        assert!(photo.windows(8).any(|w| w == b"52.0000N"));
        let picture = read(&photo).expect("reads");
        assert_eq!(picture.dimensions(), (32, 64));
        assert!(picture.get_pixel(16, 4)[0] > 180, "red is on top now");
        assert!(picture.get_pixel(16, 60)[2] > 180, "and blue below");
        let png = cut(&picture, &Crop::new(32, 64)).expect("encodes");
        let names = chunks(&png);
        assert!(
            names
                .iter()
                .all(|n| ["IHDR", "IDAT", "IEND"].contains(&&**n)),
            "{names:?}"
        );
        assert!(!png.windows(8).any(|w| w == b"52.0000N"));
        let sent = image::load_from_memory(&png).expect("a PNG");
        assert_eq!((sent.width(), sent.height()), (256, 256));
    }

    /// The square that is shown is the square that is sent.
    #[test]
    fn the_chosen_square_is_cut() {
        let picture = halves(1200, 600);
        let mut crop = Crop::new(1200, 600);
        crop.drag(-9.0, 0.0);
        let png = cut(&picture, &crop).expect("encodes");
        let sent = image::load_from_memory(&png).expect("a PNG").into_rgba8();
        assert_eq!(sent.dimensions(), (512, 512));
        assert!(sent.pixels().all(|p| p[2] > 200 && p[0] < 60), "all blue");
    }

    #[test]
    fn every_kind_is_read_and_a_large_one_made_smaller() {
        for format in [ImageFormat::Png, ImageFormat::Jpeg, ImageFormat::WebP] {
            let picture = read(&encoded(&halves(40, 20), format)).expect("reads");
            assert_eq!(picture.dimensions(), (40, 20), "{format:?}");
        }
        let large = encoded(&halves(4096, 1024), ImageFormat::Jpeg);
        assert_eq!(read(&large).expect("reads").dimensions(), (3072, 768));
    }

    /// A PNG's header, sealed with its own checksum, over no pixels.
    fn claims(width: u32, height: u32, bits: u8) -> Vec<u8> {
        let mut png = encoded(&halves(16, 16), ImageFormat::Png);
        png[16..20].copy_from_slice(&width.to_be_bytes());
        png[20..24].copy_from_slice(&height.to_be_bytes());
        png[24] = bits;
        let sum = png[12..29].iter().fold(u32::MAX, |sum, byte| {
            (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
                (sum >> 1) ^ (0xedb8_8320 & (sum & 1).wrapping_neg())
            })
        });
        png[29..33].copy_from_slice(&(!sum).to_be_bytes());
        png
    }

    /// Nothing is decoded that claims impossible sides, and nothing that is
    /// no picture gets further than its first bytes.
    #[test]
    fn a_hostile_file_is_refused() {
        let mut file = encoded(&halves(16, 16), ImageFormat::Png);
        file.resize(
            usize::try_from(baylee_client_core::picture::MAX_FILE).unwrap() + 1,
            0,
        );
        assert_eq!(read(&file), Err(Trouble::Bytes));
        // Too long a side, and sides that are fine alone and together 256
        // megapixels. The checksum is right, so it is the size that refuses.
        for (width, height) in [(60_000, 60_000), (16_385, 16), (16_000, 16_000)] {
            let bomb = claims(width, height, 8);
            assert_eq!(read(&bomb), Err(Trouble::Sides), "{width} × {height}");
        }
        assert!(
            read(&claims(16, 16, 8)).is_ok(),
            "the checksum is a right one"
        );
        // As many pixels as may be, and twice the bytes.
        assert_eq!(read(&claims(8_000, 8_000, 16)), Err(Trouble::Sides));
        let small = encoded(&halves(8, 200), ImageFormat::Png);
        assert_eq!(read(&small), Err(Trouble::Sides));
        let good = encoded(&halves(64, 64), ImageFormat::Jpeg);
        for bad in [
            &b""[..],
            b"GIF89a",
            b"<svg xmlns='http://www.w3.org/2000/svg'/>",
            b"\x89PNG\r\n\x1a\n",
            &good[..40],
        ] {
            assert_eq!(read(bad), Err(Trouble::NoPicture), "{bad:?}");
        }
    }
}
