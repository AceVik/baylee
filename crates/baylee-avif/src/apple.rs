//! Apple hardware decoder for 8-bit, limited-range BT.709 video. A session
//! stays on its worker. Feed one validated sample at a time in decode order,
//! retaining only the surfaces needed for bounded HEVC frame reordering.

mod ffi;
mod nv12;
mod session;
#[cfg(test)]
mod tests;

use crate::{AlignedPlanes, Bounds, Error, Frame, nv12::Destination};
use session::{Pixel, Session};

const MAX_PENDING: usize = 16;

/// A hardware HEVC decoder might be available. Session creation also checks
/// actual allocation and rejects any system software fallback.
pub fn hevc_supported() -> bool {
    session::available(session::HEVC)
}

/// A hardware AV1 decoder might be available.
pub fn av1_supported() -> bool {
    session::available(session::AV1)
}

/// Native decoder, retaining at most 16 unconsumed output surfaces.
pub struct Decoder {
    width: u32,
    height: u32,
    pending: Vec<(usize, Pixel)>,
    session: Session,
}

fn geometry(width: u32, height: u32) -> Result<(), Error> {
    if !Bounds::SHIPPED_LOOP.contains_frame(width, height)
        || !width.is_multiple_of(2)
        || !height.is_multiple_of(2)
    {
        return Err(Error::OutOfBounds("hardware frame size"));
    }
    Ok(())
}

impl Decoder {
    fn new(width: u32, height: u32, session: Session) -> Self {
        Self {
            width,
            height,
            session,
            pending: Vec::with_capacity(MAX_PENDING),
        }
    }

    /// # Errors
    ///
    /// The HEVC stream must have explicit VPS, SPS and PPS and a hardware
    /// session must accept the requested geometry.
    pub fn hevc(sets: &[Vec<u8>; 3], width: u32, height: u32) -> Result<Self, Error> {
        geometry(width, height)?;
        if !hevc_supported()
            || sets.iter().zip([32, 33, 34]).any(|(set, kind)| {
                !(3..=usize::from(u16::MAX)).contains(&set.len()) || set[0] >> 1 != kind
            })
        {
            return Err(Error::Unsupported("hardware HEVC configuration"));
        }
        Ok(Self::new(
            width,
            height,
            Session::hevc(sets, width, height)?,
        ))
    }

    /// # Errors
    ///
    /// Only 8-bit 4:2:0 AV1 Main sequences with hardware support are accepted.
    pub fn av1(config: &[u8], width: u32, height: u32) -> Result<Self, Error> {
        geometry(width, height)?;
        if !(4..=65536).contains(&config.len())
            || config[0] != 0x81
            || config[1] >> 5 != 0
            || config[2] & 0x7c != 0x0c
            || !av1_supported()
        {
            return Err(Error::Unsupported("hardware AV1 configuration"));
        }
        Ok(Self::new(
            width,
            height,
            Session::av1(config, width, height)?,
        ))
    }

    /// Submit one packet, keyed by its checked presentation index.
    ///
    /// # Errors
    ///
    /// Refuses duplicate or excessive pending packets and failed output.
    pub fn decode(&mut self, data: &[u8], index: usize) -> Result<(), Error> {
        if data.is_empty()
            || data.len() > Bounds::SHIPPED_LOOP.max_bytes
            || index >= Bounds::SHIPPED_LOOP.max_samples as usize
            || self.pending.len() >= MAX_PENDING
            || self.pending.iter().any(|(i, _)| *i == index)
        {
            return Err(Error::Decode(
                "invalid sample or excessive hardware reordering",
            ));
        }
        let pixel = self.session.decode(data)?;
        pixel.check(self.width as usize, self.height as usize)?;
        self.pending.push((index, pixel));
        Ok(())
    }

    fn remove(&mut self, index: usize) -> Option<Pixel> {
        let slot = self.pending.iter().position(|(i, _)| *i == index)?;
        Some(self.pending.swap_remove(slot).1)
    }

    /// Release a late frame without locking or reading its planes.
    ///
    /// # Errors
    ///
    /// Invalid indices are refused. Returns false if the frame has yet to arrive.
    pub fn discard(&mut self, index: usize) -> Result<bool, Error> {
        if index >= Bounds::SHIPPED_LOOP.max_samples as usize {
            return Err(Error::Decode("invalid hardware frame index"));
        }
        Ok(self.remove(index).is_some())
    }

    /// Copy the requested surface into reusable tightly packed planes.
    ///
    /// # Errors
    ///
    /// Fails if the image cannot be mapped. Returns false if not queued.
    pub fn take(&mut self, index: usize, out: &mut Frame) -> Result<bool, Error> {
        let Some(pixel) = self.remove(index) else {
            return Ok(false);
        };
        let (w, h) = (self.width as usize, self.height as usize);
        pixel.copy(w, h, Destination::frame(out, self.width, self.height))?;
        Ok(true)
    }

    /// Copy directly from a locked surface into the vista upload slot.
    ///
    /// # Errors
    ///
    /// Fails if the image cannot be mapped. Returns false if not queued.
    pub fn take_aligned(&mut self, index: usize, out: &mut AlignedPlanes) -> Result<bool, Error> {
        let Some(pixel) = self.remove(index) else {
            return Ok(false);
        };
        let (w, h) = (self.width as usize, self.height as usize);
        pixel.copy(w, h, Destination::aligned(out, self.width, self.height))?;
        Ok(true)
    }
}
