//! Worker-only image boundary. Only pixels cross from the input to the encoder.
use baylee_client_core::social::media::{Description, Kind, MAX_PLAIN, Media};
use image::{
    DynamicImage, ImageDecoder, ImageEncoder, ImageFormat, ImageReader, Limits, RgbaImage,
    codecs::{
        jpeg::JpegEncoder,
        webp::{WebPDecoder, WebPEncoder},
    },
    imageops::FilterType,
};
use std::io::Cursor;

pub(super) fn pick(bytes: &[u8]) -> Option<RgbaImage> {
    if u64::try_from(bytes.len()).ok()? > crate::filepick::Kind::Chat.most() {
        return None;
    }
    let mut image = decode(bytes, None)?;
    if image.width().max(image.height()) > 2048 {
        image = image.resize(2048, 2048, FilterType::Triangle);
    }
    Some(image.into_rgba8())
}

pub(super) fn receive(file: &Media, bytes: &[u8]) -> Option<RgbaImage> {
    if file.description.what != Kind::Picture || !file.matches(bytes) {
        return None;
    }
    let dims = (file.description.width, file.description.height);
    let image = decode(bytes, Some(dims))?.into_rgba8();
    (image.dimensions() == dims).then_some(image)
}

fn decode(bytes: &[u8], declared: Option<(u32, u32)>) -> Option<DynamicImage> {
    let (side, budget) = if declared.is_some() {
        (2048, 32 << 20)
    } else {
        (32768, 200_000_000)
    };
    let mut bounds = Limits::default();
    bounds.max_image_width = Some(side);
    bounds.max_image_height = Some(side);
    bounds.max_alloc = Some(budget);
    let format = image::guess_format(bytes).ok()?;
    let input = Cursor::new(bytes);
    match format {
        // Ours are lossless. Nothing else is decoded from a message.
        ImageFormat::WebP if declared.is_some() && bytes.get(12..16) != Some(b"VP8L") => None,
        ImageFormat::WebP => {
            let decoder = WebPDecoder::new(input).ok()?;
            if decoder.has_animation() {
                return None;
            }
            pixels(decoder, declared, bounds)
        }
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::Gif => {
            // Only our two output formats are accepted from a message.
            if declared.is_some() && format != ImageFormat::Jpeg {
                return None;
            }
            let mut reader = ImageReader::with_format(input, format);
            reader.limits(bounds.clone());
            pixels(reader.into_decoder().ok()?, declared, bounds)
        }
        _ => None,
    }
}

fn pixels(
    mut decoder: impl ImageDecoder,
    declared: Option<(u32, u32)>,
    bounds: Limits,
) -> Option<DynamicImage> {
    let (w, h) = decoder.dimensions();
    if w == 0
        || h == 0
        || u64::from(w) * u64::from(h) > 50_000_000
        || declared.is_some_and(|size| size != (w, h))
        || decoder.total_bytes() > bounds.max_alloc?
    {
        return None;
    }
    decoder.set_limits(bounds).ok()?;
    // Ours went out upright and say nothing about it.
    let orientation = if declared.is_none() {
        Some(decoder.orientation().ok()?)
    } else {
        None
    };
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    if let Some(orientation) = orientation {
        image.apply_orientation(orientation);
    }
    Some(image)
}

/// The small picture of a line.
pub(super) fn tile(image: &RgbaImage) -> RgbaImage {
    let (w, h) = image.dimensions();
    let longer = w.max(h);
    if longer <= super::TILE {
        return image.clone();
    }
    let of = |side: u32| (side * super::TILE / longer).max(1);
    image::imageops::resize(image, of(w), of(h), FilterType::Triangle)
}

/// What cannot be seen does not leave the device.
fn clear(image: &mut RgbaImage) {
    for pixel in image.pixels_mut() {
        if pixel[3] == 0 {
            pixel.0 = [0; 4];
        }
    }
}

pub(super) fn describe(image: &RgbaImage) -> Description {
    let preview = image::imageops::resize(image, 4, 3, FilterType::Triangle)
        .pixels()
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    Description {
        what: Kind::Picture,
        width: image.width(),
        height: image.height(),
        ms: 0,
        preview,
    }
}

/// Tighten quality before resizing. Preserve transparency on every pass.
pub(super) fn encode(mut image: RgbaImage) -> Option<(Description, Vec<u8>)> {
    let alpha = image.pixels().any(|p| p[3] != 255);
    clear(&mut image);
    loop {
        let (w, h) = image.dimensions();
        let rgb = (!alpha).then(|| {
            image::RgbImage::from_fn(w, h, |x, y| {
                let [red, green, blue, _] = image.get_pixel(x, y).0;
                image::Rgb([red, green, blue])
            })
        });
        for quality in [90, 80, 68, 54, 40] {
            let mut out = Vec::new();
            if let Some(rgb) = &rgb {
                JpegEncoder::new_with_quality(&mut out, quality)
                    .encode_image(rgb)
                    .ok()?;
            } else {
                WebPEncoder::new_lossless(&mut out)
                    .write_image(&image, w, h, image::ExtendedColorType::Rgba8)
                    .ok()?;
            }
            if u32::try_from(out.len()).ok()? <= MAX_PLAIN {
                return Some((describe(&image), out));
            }
            if alpha {
                break;
            }
        }
        if w.max(h) <= 1 {
            return None;
        }
        image = image::imageops::resize(
            &image,
            (w * 3 / 4).max(1),
            (h * 3 / 4).max(1),
            FilterType::Triangle,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_client_core::social::media::{Sealed, api};

    fn file(description: Description, bytes: &[u8]) -> Media {
        Sealed::new(description, bytes)
            .unwrap()
            .stored(api::Stored {
                id: uuid::Uuid::now_v7().into_bytes(),
                expires: 1,
            })
            .unwrap()
    }

    #[test]
    fn exif_is_applied_and_only_pixels_survive() {
        let mut original = Vec::new();
        let mut encoder = JpegEncoder::new(&mut original);
        let mut metadata =
            b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0".to_vec();
        let markers = [
            "name=sample.jpg",
            "location=fixture",
            "camera=Test",
            "time=00:00:00",
        ];
        metadata.extend(markers.join("\0").bytes());
        encoder.set_exif_metadata(metadata).unwrap();
        encoder.encode_image(&image::RgbImage::new(32, 16)).unwrap();
        let image = pick(&original).unwrap();
        assert_eq!(image.dimensions(), (16, 32));
        let (description, fresh) = encode(image).unwrap();
        for marker in markers {
            let carries =
                |bytes: &[u8]| bytes.windows(marker.len()).any(|s| s == marker.as_bytes());
            assert!(carries(&original));
            assert!(!carries(&fresh));
        }
        assert_eq!(
            receive(&file(description, &fresh), &fresh)
                .unwrap()
                .dimensions(),
            (16, 32)
        );
    }

    #[test]
    fn transparent_pixels_survive_and_a_false_size_fails() {
        let image = RgbaImage::from_pixel(15, 9, image::Rgba([1, 2, 3, 100]));
        let (mut d, bytes) = encode(image.clone()).unwrap();
        assert_eq!(receive(&file(d.clone(), &bytes), &bytes).unwrap(), image);
        d.width += 1;
        assert!(receive(&file(d, &bytes), &bytes).is_none());
    }

    #[test]
    fn compressed_large_picture_is_refused_before_pixel_allocation() {
        let mut bytes = Vec::new();
        JpegEncoder::new(&mut bytes)
            .encode_image(&image::RgbImage::new(16, 16))
            .unwrap();
        let start = bytes.windows(2).position(|s| s == [255, 192]).unwrap();
        bytes[start + 5..start + 9].copy_from_slice(&[0x40, 0, 0x40, 0]);
        assert!(pick(&bytes).is_none());
        let d = describe(&RgbaImage::new(16, 16));
        assert!(receive(&file(d, &bytes), &bytes).is_none());
    }

    #[test]
    fn what_is_seen_through_says_nothing_about_what_was_there() {
        let mut image = RgbaImage::from_pixel(8, 6, image::Rgba([200, 30, 90, 0]));
        image.put_pixel(7, 5, image::Rgba([10, 20, 30, 255]));
        let (d, bytes) = encode(image).unwrap();
        let back = receive(&file(d, &bytes), &bytes).unwrap();
        assert_eq!(back.get_pixel(0, 0).0, [0; 4]);
        assert_eq!(back.get_pixel(7, 5).0, [10, 20, 30, 255]);
    }

    #[test]
    fn a_tile_keeps_the_shape_within_its_side() {
        let t = tile(&RgbaImage::new(2048, 1024));
        assert_eq!(t.dimensions(), (560, 280));
        assert_eq!(tile(&RgbaImage::new(2048, 1)).dimensions(), (560, 1));
        assert_eq!(tile(&RgbaImage::new(90, 40)).dimensions(), (90, 40));
    }
}
