//! A window's picture, scaled and written by this program.

use bevy::prelude::Image;
use image::{ImageFormat, RgbImage, imageops};

/// The picture as the renderer read it back.
pub(super) struct Frame(RgbImage);

impl Frame {
    pub(super) fn of(image: Image) -> Option<Self> {
        Some(Self(image.try_into_dynamic().ok()?.to_rgb8()))
    }

    pub(super) fn size(&self) -> (u32, u32) {
        self.0.dimensions()
    }

    /// The picture at this size as a PNG.
    #[allow(clippy::unused_async, clippy::unused_async_trait_impl)] // a page's browser answers later
    pub(super) async fn png(&self, width: u32, height: u32) -> Option<Vec<u8>> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        if (width, height) == self.0.dimensions() {
            self.0.write_to(&mut bytes, ImageFormat::Png).ok()?;
        } else {
            imageops::thumbnail(&self.0, width, height)
                .write_to(&mut bytes, ImageFormat::Png)
                .ok()?;
        }
        Some(bytes.into_inner())
    }
}
