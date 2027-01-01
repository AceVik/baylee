//! A picture's frames, one after the other, as straight RGBA.

use super::file::{Picture, Plan};
use super::{BAD, MAX_SIDE, colour};
use crate::{Error, Sample};
use rav1d_safe::{Decoder, Frame, Settings};

/// Decodes one picture. Holds the file, so it can live on a thread or in a
/// process of its own.
pub struct Film {
    bytes: Vec<u8>,
    picture: Picture,
    colour: Decoder,
    alpha: Option<Decoder>,
    next: usize,
}

impl Film {
    /// Prepares to decode `picture`, which was read from these `bytes`.
    ///
    /// # Errors
    /// A decoder that could not be set up.
    pub fn open(bytes: Vec<u8>, picture: Picture, threads: u32) -> Result<Self, Error> {
        let (width, height) = picture.plan.size;
        // Ten bits in two bytes, three full planes, and room for the edges a
        // decoder keeps around them.
        let pixels = (width as usize + 256) * (height as usize + 256);
        // A film's decoder keeps eight frames to refer to, makes the next one
        // and has handed one out.
        let kept = if picture.plan.times.len() > 1 { 11 } else { 2 };
        let open = || {
            let mut settings = Settings::default();
            settings.threads = threads;
            // Each call hands its own frame back.
            settings.max_frame_delay = 1;
            settings.frame_size_limit = width.max(16) * height.max(16);
            settings.max_picture_bytes = Some(pixels * 6 * kept);
            settings.all_layers = false;
            Decoder::with_settings(settings).map_err(|_| Error::Decode("picture"))
        };
        debug_assert!(width <= MAX_SIDE && height <= MAX_SIDE);
        Ok(Self {
            colour: open()?,
            alpha: picture.alpha.as_ref().map(|_| open()).transpose()?,
            bytes,
            picture,
            next: 0,
        })
    }

    /// What the file says about itself.
    #[must_use]
    pub fn plan(&self) -> &Plan {
        &self.picture.plan
    }

    /// Decodes the next frame into `out` and says which one it is. After the
    /// last one comes the first again.
    ///
    /// # Errors
    /// A sample that is no picture of the size the file states.
    pub fn next(&mut self, out: &mut Vec<u8>) -> Result<usize, Error> {
        let at = self.next;
        let size = self.picture.plan.size;
        let sample = |track: &crate::Track| track.samples.get(at).copied().ok_or(BAD);
        let frame = one(&mut self.colour, &self.bytes, sample(&self.picture.colour)?)?;
        colour::rgba(&frame, size, out)?;
        if let (Some(decoder), Some(track)) = (&mut self.alpha, &self.picture.alpha) {
            let frame = one(decoder, &self.bytes, sample(track)?)?;
            colour::mask(&frame, size, out)?;
        }
        self.next = (at + 1) % self.picture.colour.samples.len();
        Ok(at)
    }
}

/// The one frame of one sample.
fn one(decoder: &mut Decoder, bytes: &[u8], sample: Sample) -> Result<Frame, Error> {
    let bad = |_| Error::Decode("picture");
    let bytes = &bytes[sample.offset..sample.offset + sample.len];
    if let Some(frame) = decoder.decode(bytes).map_err(bad)? {
        return Ok(frame);
    }
    decoder.flush().map_err(bad)?.pop().ok_or(BAD)
}
