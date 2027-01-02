//! A picture file of any kind as upright sRGB pixels.

use crate::social::media::pictures::within;
use baylee_avif::picture::{
    Film, MAX_MOVING_SIDE, MAX_MS, MAX_SIDE, encode::Frames, file::Picture, undither,
};
use image::{
    AnimationDecoder, DynamicImage, ImageDecoder, ImageFormat, Limits, RgbaImage,
    codecs::{gif::GifDecoder, jpeg::JpegDecoder, png::PngDecoder, webp::WebPDecoder},
    imageops::{self, FilterType},
};
use std::io::Cursor;

/// The most a file may have: a photograph of 64 megapixels.
const MOST_PIXELS: u64 = 64_000_000;
/// The most a frame of a moving one may have: 4K.
const MOST_MOVING: u64 = 9_000_000;
/// Memory for one decoded picture.
const MOST_BYTES: u64 = 400 << 20;
/// Programs that wrote no time, or none to speak of, meant this many
/// milliseconds: what every browser makes of it.
const UNTIMED: u32 = 100;

/// An opened file.
pub(super) enum Source<'a> {
    Still(RgbaImage),
    Moving(Moving<'a>),
}

/// A moving picture that can be started over.
#[derive(Clone, Copy)]
pub(super) struct Moving<'a> {
    bytes: &'a [u8],
    format: ImageFormat,
    /// The size its frames are given in.
    pub size: (u32, u32),
}

/// Opens a file the player chose.
pub(super) fn open(bytes: &[u8]) -> Option<Source<'_>> {
    let format = image::guess_format(bytes).ok()?;
    let input = || Cursor::new(bytes);
    let moving = match format {
        ImageFormat::Gif => true,
        ImageFormat::Png => PngDecoder::new(input()).ok()?.is_apng().ok()?,
        ImageFormat::WebP => WebPDecoder::new(input()).ok()?.has_animation(),
        ImageFormat::Avif => Picture::read(bytes).ok()?.plan.times.len() > 1,
        ImageFormat::Jpeg => false,
        _ => return None,
    };
    if moving {
        let (w, h) = match format {
            ImageFormat::Avif => Picture::read(bytes).ok()?.plan.size,
            ImageFormat::Gif => GifDecoder::new(input()).ok()?.dimensions(),
            ImageFormat::Png => PngDecoder::new(input()).ok()?.dimensions(),
            _ => WebPDecoder::new(input()).ok()?.dimensions(),
        };
        if w == 0 || h == 0 || u64::from(w) * u64::from(h) > MOST_MOVING {
            return None;
        }
        let moving = Moving {
            bytes,
            format,
            size: within((w, h), MAX_MOVING_SIDE),
        };
        // Many a GIF has one frame.
        let mut frames = moving.frames();
        let (first, _) = frames.next()??;
        return Some(if frames.next().is_some() {
            Source::Moving(moving)
        } else {
            Source::Still(RgbaImage::from_raw(moving.size.0, moving.size.1, first)?)
        });
    }
    let image = match format {
        ImageFormat::Jpeg => still(JpegDecoder::new(input()).ok()?)?,
        ImageFormat::Png => still(PngDecoder::new(input()).ok()?)?,
        ImageFormat::WebP => still(WebPDecoder::new(input()).ok()?)?,
        _ => {
            let picture = Picture::read(bytes).ok()?;
            let (w, h) = picture.plan.size;
            let mut rgba = Vec::new();
            let mut film = Film::open(bytes.to_vec(), picture, threads()).ok()?;
            film.next(&mut rgba).ok()?;
            RgbaImage::from_raw(w, h, rgba)?
        }
    };
    let size = within(image.dimensions(), MAX_SIDE);
    Some(Source::Still(resized(image, size)))
}

/// Threads a decoder may use.
pub(super) fn threads() -> u32 {
    std::thread::available_parallelism()
        .map_or(2, |n| u32::try_from(n.get()).map_or(4, |n| n.min(4)))
}

fn still(mut decoder: impl ImageDecoder) -> Option<RgbaImage> {
    let (w, h) = decoder.dimensions();
    if w == 0
        || h == 0
        || u64::from(w) * u64::from(h) > MOST_PIXELS
        || decoder.total_bytes() > MOST_BYTES
    {
        return None;
    }
    let mut limits = Limits::default();
    limits.max_alloc = Some(MOST_BYTES);
    decoder.set_limits(limits).ok()?;
    let orientation = decoder.orientation().ok()?;
    let profile = decoder.icc_profile().ok().flatten();
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    image.apply_orientation(orientation);
    let mut image = image.into_rgba8();
    if let Some(profile) = profile {
        to_srgb(&mut image, &profile);
    }
    Some(image)
}

/// Colours of a wider screen, as phones photograph them, in the ones every
/// screen has. A profile that cannot be used leaves the picture as it is.
fn to_srgb(image: &mut RgbaImage, profile: &[u8]) -> Option<()> {
    use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};
    let from = ColorProfile::new_from_slice(profile).ok()?;
    if from.color_space != DataColorSpace::Rgb {
        return None;
    }
    let way = from
        .create_transform_8bit(
            Layout::Rgba,
            &ColorProfile::new_srgb(),
            Layout::Rgba,
            TransformOptions::default(),
        )
        .ok()?;
    let row = image.width() as usize * 4;
    let mut out = vec![0; row];
    for line in image.chunks_exact_mut(row) {
        way.transform(line, &mut out).ok()?;
        line.copy_from_slice(&out);
    }
    Some(())
}

impl<'a> Moving<'a> {
    /// The frames from the start, a minute of them at most. A file that
    /// breaks off ends there, as it does in a browser.
    pub fn frames(self) -> Frames<'a> {
        let mut left = MAX_MS;
        let frames = self.raw().map_while(move |(mut image, ms)| {
            let ms = if ms <= 10 { UNTIMED } else { ms };
            left = left.checked_sub(ms)?;
            if self.format == ImageFormat::Gif {
                let (w, h) = image.dimensions();
                undither(&mut image, w as usize, h as usize);
            }
            Some(Some((resized(image, self.size).into_raw(), ms)))
        });
        Box::new(frames)
    }

    fn raw(self) -> Box<dyn Iterator<Item = (RgbaImage, u32)> + 'a> {
        let input = Cursor::new(self.bytes);
        let frames = match self.format {
            ImageFormat::Gif => GifDecoder::new(input).map(AnimationDecoder::into_frames),
            ImageFormat::Png => PngDecoder::new(input)
                .and_then(PngDecoder::apng)
                .map(AnimationDecoder::into_frames),
            ImageFormat::WebP => WebPDecoder::new(input).map(AnimationDecoder::into_frames),
            _ => return Box::new(Coded::open(self.bytes).into_iter().flatten()),
        };
        // Times are fractions, and sixty of them in a second add up.
        let mut time = 0f64;
        let frames = frames.into_iter().flatten().map_while(Result::ok);
        Box::new(frames.map(move |frame| {
            let (ms, parts) = frame.delay().numer_denom_ms();
            let from = time.round();
            time += f64::from(ms) / f64::from(parts.max(1));
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // It saturates.
            let ms = (time.round() - from) as u32;
            (frame.into_buffer(), ms)
        }))
    }
}

/// An AVIF's frames.
struct Coded {
    film: Film,
    at: usize,
}

impl Coded {
    fn open(bytes: &[u8]) -> Option<Self> {
        let picture = Picture::read(bytes).ok()?;
        let film = Film::open(bytes.to_vec(), picture, threads()).ok()?;
        Some(Self { film, at: 0 })
    }
}

impl Iterator for Coded {
    type Item = (RgbaImage, u32);

    fn next(&mut self) -> Option<Self::Item> {
        let ms = *self.film.plan().times.get(self.at)?;
        let (w, h) = self.film.plan().size;
        let mut rgba = Vec::new();
        self.film.next(&mut rgba).ok()?;
        self.at += 1;
        Some((RgbaImage::from_raw(w, h, rgba)?, ms))
    }
}

/// `image` at `size`, which is no larger. Halves first, which is quick and
/// takes every pixel into account, and the rest with a filter that keeps lines
/// sharp.
pub(super) fn resized(mut image: RgbaImage, size: (u32, u32)) -> RgbaImage {
    if image.dimensions() == size {
        return image;
    }
    // A colour nobody sees must not run into its neighbours.
    let clear = image.pixels().any(|p| p[3] != 255);
    if clear {
        for p in image.pixels_mut() {
            let a = u32::from(p[3]);
            for c in &mut p.0[..3] {
                *c = ((u32::from(*c) * a + 127) / 255) as u8;
            }
        }
    }
    while image.width() >= size.0 * 2 && image.height() >= size.1 * 2 {
        image = halved(&image);
    }
    if image.dimensions() != size {
        image = imageops::resize(&image, size.0, size.1, FilterType::CatmullRom);
    }
    if clear {
        for p in image.pixels_mut() {
            let a = u32::from(p[3]);
            for c in &mut p.0[..3] {
                *c = ((u32::from(*c) * 255 + a / 2) / a.max(1)).min(255) as u8;
            }
        }
    }
    image
}

/// Each pixel the mean of four.
fn halved(image: &RgbaImage) -> RgbaImage {
    let (w, h) = (image.width() / 2, image.height() / 2);
    let wide = image.width() as usize * 4;
    let mut out = RgbaImage::new(w, h);
    let rows = image.as_raw().chunks_exact(wide * 2);
    for (to, two) in out.chunks_exact_mut(w as usize * 4).zip(rows) {
        let (above, below) = two.split_at(wide);
        let fours = above
            .as_chunks::<8>()
            .0
            .iter()
            .zip(below.as_chunks::<8>().0);
        for (to, (a, b)) in to.as_chunks_mut::<4>().0.iter_mut().zip(fours) {
            for c in 0..4 {
                let sum = [a[c], a[c + 4], b[c], b[c + 4]].map(u16::from);
                to[c] = ((sum.iter().sum::<u16>() + 2) / 4) as u8;
            }
        }
    }
    out
}
