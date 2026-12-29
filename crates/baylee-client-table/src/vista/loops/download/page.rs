//! The browser's films: those the page was published with, beside it and in the
//! browser's own cache, and newer signed ones in the browser's store.

use std::sync::Arc;

use super::Asset;
use crate::media;

impl Asset {
    /// The film without asking another host for it: a newer one from the store,
    /// one of the page's own from beside it.
    pub(in super::super) async fn cached(self) -> Option<Arc<[u8]>> {
        if media::is_published(&self.scene) {
            return self.load().await;
        }
        let kept = media::kept_film(&self.file(), self.length()?).await?;
        self.approved(kept).await
    }

    pub(in super::super) async fn load(self) -> Option<Arc<[u8]>> {
        let url = media::scene_url(&self.scene, self.name);
        let bytes = media::fetch(&url, self.length()?).await?;
        let film = self.approved(bytes).await?;
        if !media::is_published(&self.scene) {
            media::keep_film(&self.file(), &film).await;
        }
        Some(film)
    }

    fn file(self) -> String {
        media::file_name(&self.scene, self.name)
    }

    async fn approved(self, bytes: Vec<u8>) -> Option<Arc<[u8]>> {
        let digest = media::digest(&bytes).await?;
        if !self.approves(bytes.len(), &digest) {
            bevy::log::warn!("Failed integrity check for {}", self.name);
            return None;
        }
        Some(bytes.into())
    }
}
