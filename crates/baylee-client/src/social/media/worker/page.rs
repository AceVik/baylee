//! A page has no files in its chat yet, so nothing is fetched, made or played.
#[path = "page/video.rs"]
pub(in crate::social::media) mod video;

use super::{Flight, Handle, Media, Work};
use std::{sync::Arc, time::Duration};

impl Flight {
    pub(in crate::social::media) fn start(_: &Handle, _: Work) -> Option<Self> {
        None
    }
}

pub(in crate::social::media) struct Reel;

impl Reel {
    pub fn received(_: Media, _: Arc<Vec<u8>>, _: u32) -> Option<Self> {
        None
    }

    pub fn chosen(_: Arc<Vec<u8>>) -> Option<Self> {
        None
    }

    #[allow(clippy::unused_self)] // Like the one that plays.
    pub fn next(&mut self, _: Duration) -> Option<((u32, u32), Vec<u8>)> {
        None
    }
}

pub(in crate::social::media) fn whole(_: &Media, _: &[u8]) -> Option<image::RgbaImage> {
    None
}

/// A page starts no process.
#[must_use]
pub fn helper_if_asked() -> bool {
    false
}
