//! The map's pictures (`art/baylee/table/dungeon/README.md`): decoded off the
//! main thread when the first dungeon comes to a table, because most games
//! never see one.
//!
//! They are drawn at a fifth to a half of their size, so each carries its
//! smaller sizes with it: sampled from the full one, stone and pen lines
//! would crawl. The rooms are kept a second time in grey, since a picture's
//! tint can darken it and never drain its colour.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::tasks::futures_lite::future::poll_once;
use bevy::tasks::{AsyncComputeTaskPool, Task, TaskPool, block_on};
use image::RgbaImage;

/// How many smaller sizes a picture carries.
const SIZES: u32 = 3;
/// The corridor's length in its own height, laid end to end.
const HALL: [u32; 2] = [512, 88];
/// How often the corridor is laid end to end: longer than any way.
const LAID: u32 = 4;
/// The trail's pixels for one unit of the design, and its dots.
const DOT: u32 = 4;
const DOTS: u32 = 48;
/// A dot and the gap after it, and the strip's height, in units.
const STEP: u32 = 12;
const TRAIL: u32 = 7;

/// Every picture a map is made of.
#[derive(Resource, Clone, Debug)]
pub struct MapArt {
    /// The sheet of parchment with its shadow.
    pub sheet: Handle<Image>,
    /// The rooms' scenes, and the same in grey.
    pub rooms: Handle<Image>,
    /// See [`Self::rooms`].
    pub grey: Handle<Image>,
    /// The cartouche, the figure and the mist.
    pub parts: Handle<Image>,
    /// A long corridor.
    pub hall: Handle<Image>,
    /// A row of dots, white with a dark edge.
    pub trail: Handle<Image>,
    /// The seal and the compass rose, white.
    pub ink: Handle<Image>,
}

/// Where the pieces stand in [`MapArt::parts`] and [`MapArt::ink`].
pub(super) const CARTOUCHE: Rect = rect(0.0, 0.0, 1024.0, 386.0);
pub(super) const FIGURE: Rect = rect(640.0, 400.0, 192.0, 192.0);
pub(super) const MIST: Rect = rect(832.0, 400.0, 192.0, 192.0);
pub(super) const COMPASS: Rect = rect(96.0, 0.0, 96.0, 96.0);

const fn rect(x: f32, y: f32, wide: f32, high: f32) -> Rect {
    Rect {
        min: Vec2::new(x, y),
        max: Vec2::new(x + wide, y + high),
    }
}

/// The scene of the kind of room at `cell` of the atlas, inside the edge its
/// neighbours reach into at the smaller sizes.
#[must_use]
pub(super) fn scene([x, y]: [u8; 2]) -> Rect {
    rect(
        f32::from(x) * 192.0 + 2.0,
        f32::from(y) * 192.0 + 2.0,
        188.0,
        188.0,
    )
}

/// The piece of the corridor that is `long` at a height of `high`.
#[must_use]
#[allow(clippy::cast_precision_loss)] // picture sizes
pub(super) fn hall(long: f32, high: f32) -> Rect {
    let whole = (HALL[0] * LAID) as f32;
    rect(
        0.0,
        0.0,
        (long * HALL[1] as f32 / high).min(whole),
        HALL[1] as f32,
    )
}

/// The trail's height at a corridor's scale, a unit being `unit` long, and
/// the piece of it that is `long`.
#[must_use]
#[allow(clippy::cast_precision_loss)] // picture sizes
pub(super) fn trail(long: f32, unit: f32) -> (f32, Rect) {
    let whole = (STEP * DOT * DOTS) as f32;
    let high = (TRAIL * DOT) as f32;
    (
        TRAIL as f32 * unit,
        rect(0.0, 0.0, (long * DOT as f32 / unit).min(whole), high),
    )
}

/// Decodes the pictures once a dungeon is on the table or asked for.
pub fn fetch(
    mut commands: Commands,
    duel: Res<crate::Duel>,
    mut images: ResMut<Assets<Image>>,
    mut painting: Local<Option<Task<Vec<Image>>>>,
) {
    if let Some(task) = painting.as_mut() {
        if let Some(done) = block_on(poll_once(task)) {
            *painting = None;
            commands.insert_resource(MapArt::hang(done, &mut images));
        }
        return;
    }
    if super::wanted(&duel) {
        let pool = AsyncComputeTaskPool::get_or_init(TaskPool::new);
        *painting = Some(pool.spawn(async { paint() }));
    }
}

impl MapArt {
    /// The pictures decoded here and now.
    #[must_use]
    pub fn now(images: &mut Assets<Image>) -> Self {
        Self::hang(paint(), images)
    }

    fn hang(painted: Vec<Image>, images: &mut Assets<Image>) -> Self {
        let mut next = painted.into_iter().map(|image| images.add(image));
        let mut next = || next.next().unwrap_or_default();
        Self {
            sheet: next(),
            rooms: next(),
            grey: next(),
            parts: next(),
            hall: next(),
            trail: next(),
            ink: next(),
        }
    }
}

macro_rules! shipped {
    ($file:literal) => {
        decode(include_bytes!(concat!(
            "../../../../../art/baylee/table/",
            $file
        )))
    };
}

/// The Ring's sheet (`hud::ringmark`), whose light the map borrows.
#[must_use]
pub(in crate::hud) fn ring() -> Image {
    in_every_size(shipped!("ring/out/ring.webp"))
}

/// Every picture in [`MapArt`]'s order.
fn paint() -> Vec<Image> {
    let rooms = shipped!("dungeon/out/dungeon-rooms.webp");
    let mut grey = rooms.clone();
    for pixel in grey.pixels_mut() {
        let [r, g, b, _] = pixel.0.map(u32::from);
        let light = u8::try_from((r * 54 + g * 183 + b * 19) >> 8).unwrap_or(u8::MAX);
        pixel.0[..3].fill(light);
    }
    [
        shipped!("dungeon/out/dungeon-sheet.webp"),
        rooms,
        grey,
        shipped!("dungeon/out/dungeon-parts.webp"),
        laid_out(&shipped!("dungeon/out/dungeon-hall.webp")),
        dots(),
        shipped!("dungeon/out/dungeon-ink.webp"),
    ]
    .map(in_every_size)
    .into()
}

fn decode(bytes: &[u8]) -> RgbaImage {
    image::load_from_memory_with_format(bytes, image::ImageFormat::WebP)
        .map(image::DynamicImage::into_rgba8)
        .unwrap_or_else(|error| {
            warn!("a picture of the dungeon map does not decode: {error}");
            RgbaImage::new(1, 1)
        })
}

/// The corridor's strip laid end to end [`LAID`] times.
fn laid_out(strip: &RgbaImage) -> RgbaImage {
    let one = image::imageops::resize(
        strip,
        HALL[0],
        HALL[1],
        image::imageops::FilterType::Triangle,
    );
    RgbaImage::from_fn(HALL[0] * LAID, HALL[1], |x, y| {
        *one.get_pixel(x % HALL[0], y)
    })
}

/// The dots of a trail: round-ended strokes six units long with a dark edge.
#[allow(clippy::cast_precision_loss)] // picture sizes
fn dots() -> RgbaImage {
    let unit = DOT as f32;
    RgbaImage::from_fn(STEP * DOT * DOTS, TRAIL * DOT, |x, y| {
        let across = (x % (STEP * DOT)) as f32 + 0.5 - STEP as f32 * unit * 0.5;
        let down = y as f32 + 0.5 - TRAIL as f32 * unit * 0.5;
        // From the stroke's middle line, which is four units long.
        let away = Vec2::new((across.abs() - 1.6 * unit).max(0.0), down).length() / unit;
        let white = ((2.1 - away) * unit).clamp(0.0, 1.0);
        let edge = ((3.1 - away) / 1.0).clamp(0.0, 1.0) * 0.75;
        let alpha = white + edge * (1.0 - white);
        let tone = |light: f32| {
            let mixed = (light * white + 0.10 * edge * (1.0 - white)) / alpha.max(1e-3);
            byte(mixed)
        };
        image::Rgba([tone(1.0), tone(1.0), tone(1.0), byte(alpha)])
    })
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // clamped
fn byte(share: f32) -> u8 {
    (share.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// A texture of `full` and its smaller sizes, each a half of the one before.
/// Clear pixels lend no colour, or every edge would grow a dark line.
fn in_every_size(full: RgbaImage) -> Image {
    let size = Extent3d {
        width: full.width(),
        height: full.height(),
        depth_or_array_layers: 1,
    };
    let mut data = full.as_raw().clone();
    let mut last = full;
    let mut sizes = 1;
    while sizes <= SIZES && last.width() > 1 && last.height() > 1 {
        last = half(&last);
        data.extend_from_slice(last.as_raw());
        sizes += 1;
    }
    let mut image = Image::new_uninit(
        size,
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = sizes;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}

fn half(full: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(full.width() / 2, full.height() / 2, |x, y| {
        let four = [(0, 0), (1, 0), (0, 1), (1, 1)]
            .map(|(dx, dy)| full.get_pixel(2 * x + dx, 2 * y + dy).0.map(u32::from));
        let weight: u32 = four.iter().map(|pixel| pixel[3]).sum();
        let mut mean = [0; 4];
        for (channel, mean) in mean.iter_mut().enumerate().take(3) {
            let sum: u32 = four.iter().map(|pixel| pixel[channel] * pixel[3]).sum();
            *mean = u8::try_from(sum / weight.max(1)).unwrap_or(u8::MAX);
        }
        mean[3] = u8::try_from(weight / 4).unwrap_or(u8::MAX);
        image::Rgba(mean)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shipped picture decodes and holds the pieces cut out of it, and
    /// its bytes are those of all its sizes.
    #[test]
    fn every_picture_holds_its_pieces() {
        let painted = paint();
        let size = |at: usize| painted[at].size_f32();
        assert_eq!(painted.len(), 7);
        assert_eq!(ring().size_f32(), Vec2::new(768.0, 256.0));
        assert!(scene([5, 3]).max.cmple(size(1)).all());
        assert_eq!(size(1), size(2));
        for piece in [CARTOUCHE, FIGURE, MIST] {
            assert!(piece.max.cmple(size(3)).all());
        }
        assert!(COMPASS.max.cmple(size(6)).all());
        for image in &painted {
            let bytes: u32 = (0..image.texture_descriptor.mip_level_count)
                .map(|size| (image.width() >> size) * (image.height() >> size) * 4)
                .sum();
            assert_eq!(image.data.as_ref().map(Vec::len), Some(bytes as usize));
            assert!(image.texture_descriptor.mip_level_count > SIZES);
        }
    }

    /// The longest way of the widest map is laid without a gap at its end.
    #[test]
    fn a_corridor_and_a_trail_are_longer_than_any_way() {
        assert!(hall(460.0, 22.0).max.x < (HALL[0] * LAID) as f32);
        assert!(trail(460.0, 1.0).1.max.x < (STEP * DOT * DOTS) as f32);
    }
}
