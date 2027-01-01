//! One background refresh shared by public scenery and private cosmetics.
//! All local and network reads happen on media workers.
pub use baylee_media::Sticker;
pub use baylee_media::approved;
use baylee_media::{Plane, Rendition};
use std::sync::atomic::AtomicBool;

/// Only the active, verified catalogue supplies filenames and labels.
#[must_use]
pub fn stickers() -> &'static [Sticker] {
    &catalog().stickers
}

/// The id from a message is never an offset, filename or size.
#[must_use]
pub fn sticker(id: u32) -> Option<&'static Sticker> {
    let rows = stickers();
    rows.binary_search_by_key(&id, |s| s.id)
        .ok()
        .and_then(|i| rows.get(i))
}

/// Read on a media worker. The AVIF objects share the plane store and its
/// cache budget. Each is verified in full before opening either decoder.
pub async fn sticker_frames(
    id: u32,
    motion: bool,
    stop: &AtomicBool,
) -> Option<Vec<bevy::prelude::Image>> {
    let row = sticker(id)?;
    let n = usize::try_from(row.file.length).ok()?;
    if !(1..=4_000_000).contains(&n) {
        return None;
    }
    let bytes = back::plane_file(row.file, Rendition::Av1, n).await?;
    if stop.load(std::sync::atomic::Ordering::Relaxed)
        || sticker(id) != Some(row)
        || !row.file.matches(&bytes)
    {
        return None;
    }
    baylee_avif::sticker::check(&bytes, row.frames).ok()?;
    back::decode_sticker(
        bytes,
        if motion { row.frames } else { 1 },
        row.frames == 1,
        stop,
    )
    .await
}

/// Cache the display size. At most 4.5 MiB for a complete loop.
fn tile(pixels: Vec<u8>) -> Option<bevy::prelude::Image> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let input = image::RgbaImage::from_raw(512, 512, pixels)?;
    let scaled = image::imageops::resize(&input, 128, 128, image::imageops::FilterType::Triangle);
    Some(bevy::prelude::Image::new(
        Extent3d {
            width: 128,
            height: 128,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        scaled.into_raw(),
        TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    ))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) use baylee_media::baseline;
pub(crate) use baylee_media::catalog;

// PLATFORM(browser): a page's requests go by its own rules and its files into its browser's store.
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod page;
#[cfg(not(target_arch = "wasm32"))]
use native as back;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::{network_allowed, publish, scene_url};
#[cfg(target_arch = "wasm32")]
use page as back;
#[cfg(target_arch = "wasm32")]
pub(crate) use page::{digest, fetch, is_published, keep_film, kept_film, scene_url};

/// Where newer artwork is published.
const ORIGIN: &str = "https://raw.githubusercontent.com/AceVik/baylee/media-v1";
/// The signed catalog, there and among the files kept here.
const CURRENT: &str = baylee_media::STICKER_CATALOG;
/// The one it replaced here.
const PRIOR: &str = "prior-v3.bin";

pub(crate) use back::plane_still;

/// A film's name where films lie by content: on the media branch and beside a
/// page (`cargo dev web-staging`). `name` is what the repository calls it.
pub(crate) fn file_name(scene: &baylee_media::Scene, name: &str) -> String {
    let ending = name.rsplit_once('.').map_or("avif", |(_, ending)| ending);
    format!("{}.{ending}", baylee_media::hex(&scene.digest))
}

/// The approvals this device holds, the newest first: what a cached film may
/// be played under before anything is asked of the network.
pub(crate) async fn held() -> Vec<&'static baylee_media::Catalog> {
    let installed = back::kept().await;
    let previous = baylee_media::previous().unwrap_or_else(baylee_media::baseline);
    // Another worker may already have completed the update.
    vec![catalog(), installed, previous, baylee_media::baseline()]
}

/// Looks for new signed approvals, once per launch.
pub async fn refreshed() {
    back::refreshed().await;
}

/// Whether the catalog `kept` here stays where it is although `adopted` has come into force. Another
/// client on this computer, or another visit to the page, may have kept a newer one meanwhile.
fn stands(kept: &baylee_media::Catalog, adopted: &baylee_media::Catalog) -> bool {
    kept.revision >= adopted.revision
}

/// The revision of the approvals in force: a picture refused under one may be
/// approved under the next.
#[must_use]
pub fn revision() -> u64 {
    catalog().revision
}

/// Pin both parts of a painting to one verified revision. A refresh
/// between poster and film must not put a different world in motion.
pub(crate) async fn plane(oracle: &str) -> Option<&'static Plane> {
    back::kept().await;
    catalog().plane(oracle)
}

pub(crate) async fn plane_file(plane: &Plane, slot: Rendition) -> Option<Vec<u8>> {
    let file = plane.file(slot);
    if !(1..=slot.limit()).contains(&file.length) {
        return None;
    }
    back::plane_file(file, slot, usize::try_from(file.length).ok()?).await
}

pub(crate) fn bounds(slot: Rendition) -> baylee_avif::Bounds {
    let (width, height) = slot.dimensions();
    baylee_avif::Bounds {
        max_bytes: usize::try_from(slot.limit()).unwrap_or_default(),
        max_side: width,
        pixel_limit: width * height,
        max_samples: 144,
        max_duration_ms: 6_000,
        exact_side: None,
    }
}

fn poster(slot: Rendition, rgba: Vec<u8>) -> bevy::prelude::Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let (width, height) = slot.dimensions();
    bevy::prelude::Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_catalog_in_the_store_stays_there() {
        let [mut older, mut newer] = [baseline().clone(), baseline().clone()];
        older.revision += 1;
        newer.revision += 2;
        assert!(stands(&newer, &older));
        assert!(stands(&older, &older), "nothing to write");
        assert!(!stands(&older, &newer));
    }
}
