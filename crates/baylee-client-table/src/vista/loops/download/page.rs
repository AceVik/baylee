//! The browser's films: files beside the page, in the browser's own cache.
//!
// PLATFORM(browser): there is no disk to keep them on and the page's policy
// allows no other host, so a page plays the films it was published with, and a
// newer signed catalog reaches it with the next page.

use std::sync::Arc;

use super::Asset;

impl Asset {
    /// The browser keeps its own cache behind [`Self::load`].
    #[allow(clippy::unused_self)] // the desktop looks this film up on its disk
    pub(in super::super) fn cached(self) -> Option<Arc<[u8]>> {
        None
    }

    pub(in super::super) async fn load(self) -> Option<Arc<[u8]>> {
        let limit = self.length()?;
        let url = format!(
            "assets/loops/{}",
            crate::media::file_name(&self.scene, self.name)
        );
        let bytes = crate::media::fetch(&url, limit).await?;
        let digest = crate::media::digest(&bytes).await?;
        if !self.approves(bytes.len(), &digest) {
            bevy::log::warn!("Failed integrity check for {}", self.name);
            return None;
        }
        Some(bytes.into())
    }
}
