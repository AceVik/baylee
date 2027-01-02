//! A page has no files in its chat yet, so nothing is fetched, made or played.
#[path = "page/video.rs"]
pub(in crate::social::media) mod video;

use super::{Cipher, Flight, Handle, Media, Spot, Work};
use std::{sync::Arc, time::Duration};

impl Flight {
    pub(in crate::social::media) fn start(_: &Handle, _: Work) -> Option<Self> {
        None
    }

    pub(in crate::social::media) fn look(_: &Handle, _: Media, spot: Spot) -> Option<Self> {
        match spot {}
    }
}

pub(in crate::social::media) struct Reel;

impl Reel {
    pub fn received(_: Media, _: Cipher, _: u32) -> Option<Self> {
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

pub(in crate::social::media) fn whole(_: &Media, _: &Cipher) -> Option<image::RgbaImage> {
    None
}

/// A page starts no process.
#[must_use]
pub fn helper_if_asked() -> bool {
    false
}
