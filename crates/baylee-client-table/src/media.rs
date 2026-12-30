//! One background refresh shared by public scenery and private cosmetics.
//! All local and network reads happen on media workers.
pub use baylee_media::approved;
use baylee_media::{Plane, Rendition};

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
const CURRENT: &str = baylee_media::PLANE_CATALOG;
/// The one it replaced here.
const PRIOR: &str = "prior-v2.bin";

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
