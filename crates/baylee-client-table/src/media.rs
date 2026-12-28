//! One background refresh shared by public scenery and private cosmetics.
//! All local and network reads happen on media workers.
pub use baylee_media::approved;

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) use baylee_media::baseline;
pub(crate) use baylee_media::catalog;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::{network_allowed, publish, scene_url};
#[cfg(target_arch = "wasm32")]
pub(crate) use page::{digest, fetch};

// PLATFORM(browser): a page asks the gateway it came from, under the page's own rules.
#[cfg(target_arch = "wasm32")]
mod page;

/// A film's name where films lie by content: on the media branch and beside a
/// page (`cargo dev web-staging`). `name` is what the repository calls it.
pub(crate) fn file_name(scene: &baylee_media::Scene, name: &str) -> String {
    let ending = name.rsplit_once('.').map_or("avif", |(_, ending)| ending);
    format!("{}.{ending}", baylee_media::hex(&scene.digest))
}

/// The approvals this device holds, the newest first: what a cached film may
/// be played under before anything is asked of the network.
pub(crate) fn held() -> Vec<&'static baylee_media::Catalog> {
    // PLATFORM(browser): a page keeps no files of its own to look through;
    // the approvals it was published with are `catalog`'s.
    #[cfg(target_arch = "wasm32")]
    return Vec::new();
    #[cfg(not(target_arch = "wasm32"))]
    {
        let installed = native::installed();
        let previous = baylee_media::previous().unwrap_or_else(baylee_media::baseline);
        // Another worker may already have completed the update.
        vec![catalog(), installed, previous, baylee_media::baseline()]
    }
}

/// The revision of the approvals in force: a picture refused under one may be
/// approved under the next.
#[must_use]
pub fn revision() -> u64 {
    catalog().revision
}

/// Check for new signed approvals once per launch. Call on a worker only.
pub fn refresh() {
    // PLATFORM-TODO(browser): a page plays the films it was published with. A newer signed
    // revision reaches it with the next release; its rules allow it no other origin, so the
    // gateway would have to hand the revision on.
    #[cfg(not(target_arch = "wasm32"))]
    native::refresh();
}

#[cfg(not(target_arch = "wasm32"))]
mod native;
