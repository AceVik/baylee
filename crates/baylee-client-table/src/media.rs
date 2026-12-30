//! One background refresh shared by public scenery and private cosmetics.
//! All local and network reads happen on media workers.
pub use baylee_media::approved;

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
const CURRENT: &str = "catalog.bin";
/// The one it replaced here.
const PRIOR: &str = "prior.bin";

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

/// Public plane files need both the client's mapping and a signed approval.
pub(crate) async fn plane_file(oracle: &str, column: usize) -> Option<Vec<u8>> {
    let row = include_str!(concat!(env!("OUT_DIR"), "/planes.tsv"))
        .lines()
        .find(|line| line.split_once('\t').is_some_and(|(key, _)| key == oracle))?;
    let pin = baylee_media::from_hex::<32>(row.split('\t').nth(column)?).ok()?;
    let _ = back::kept().await;
    if !approved(&pin) {
        refreshed().await;
        if !approved(&pin) {
            return None;
        }
    }
    let (suffix, limit) = match column {
        1 => ("avif", 150 * 1024),
        2 => ("avif", 4 * 1024 * 1024),
        3 => ("mp4", 4 * 1024 * 1024),
        _ => return None,
    };
    back::plane_file(pin, suffix, limit).await
}

fn poster(rgba: Vec<u8>) -> bevy::prelude::Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    bevy::prelude::Image::new(
        Extent3d {
            width: 1280,
            height: 720,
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
