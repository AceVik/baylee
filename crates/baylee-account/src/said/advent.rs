//! An Advent picture before any decoder sees it.
use crate::{
    Error,
    advent::{AssetMeta, Mime},
};
use image::{ImageDecoder as _, codecs::webp::WebPDecoder};
use std::io::Cursor;

/// Check a complete image from Central, the table gateway or the sealed cache.
/// The service authorizes the viewer. A separate signing key authorizes the
/// entire encoded file, including any chunks after the poster.
///
/// # Errors
/// Refuses mismatched lengths, digests, formats or dimensions. Entitlement comes
/// from the authenticated table, so this function alone never authorizes a read.
pub fn check_advent_image(meta: &AssetMeta, bytes: &[u8]) -> Result<(), Error> {
    if !baylee_media::approved(&meta.digest) {
        return Err(Error::Rejected);
    }
    meta.verify(bytes)?;
    // Nothing above inspects the image or invokes a codec.
    let Mime::Webp = meta.mime;
    let decoder = WebPDecoder::new(Cursor::new(bytes)).map_err(|_| Error::Rejected)?;
    if decoder.has_animation()
        || decoder.dimensions() != (u32::from(meta.width), u32::from(meta.height))
    {
        return Err(Error::Rejected);
    }
    Ok(())
}
