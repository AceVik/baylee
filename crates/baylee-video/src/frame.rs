//! Pictures as the encoders take them: ten bits, 4:2:0, limited range BT.709.
//!
//! Ten bits also where the source has eight: the encoder then rounds less
//! between its own steps, which costs no data and saves some (measured with
//! Apple's H.265 encoder: 15 % less for the same quality).

use crate::{
    Error,
    file::{LEAST_SIDE, MOST_SHORT_SIDE, MOST_SIDE},
};

/// How large a picture is. Both sides are even.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// Pixels in a line.
    pub wide: u32,
    /// Lines.
    pub high: u32,
}

impl Size {
    /// A size a video message may have.
    ///
    /// # Errors
    ///
    /// [`Error::Limit`] outside the limits of [`crate::file`], or with an odd side.
    pub fn new(wide: u32, high: u32) -> Result<Self, Error> {
        let (short, long) = (wide.min(high), wide.max(high));
        if !(LEAST_SIDE..=MOST_SHORT_SIDE).contains(&short)
            || long > MOST_SIDE
            || (wide | high) % 2 != 0
        {
            return Err(Error::Limit);
        }
        Ok(Self { wide, high })
    }

    /// Its pixels.
    pub fn area(self) -> u64 {
        u64::from(self.wide) * u64::from(self.high)
    }
}

/// A picture in memory: a plane of brightness, then one of blue and red
/// difference in turn, each sample in the upper ten bits of its sixteen (what
/// every platform calls P010).
pub struct Planes {
    size: Size,
    samples: Vec<u16>,
}

impl Planes {
    /// A black picture.
    pub fn new(size: Size) -> Self {
        let bright = size.area() as usize;
        let mut samples = vec![16 << 8; bright];
        samples.resize(bright + bright / 2, 128 << 8);
        Self { size, samples }
    }

    /// Its size.
    pub fn size(&self) -> Size {
        self.size
    }

    /// The lines of brightness.
    pub fn bright(&self) -> std::slice::ChunksExact<'_, u16> {
        self.samples[..self.size.area() as usize].chunks_exact(self.size.wide as usize)
    }

    /// The lines of colour, half as many.
    pub fn colour(&self) -> std::slice::ChunksExact<'_, u16> {
        self.samples[self.size.area() as usize..].chunks_exact(self.size.wide as usize)
    }

    /// All samples, line after line, brightness first.
    pub fn samples_mut(&mut self) -> &mut [u16] {
        &mut self.samples
    }
}

/// A line in eight bits, rounded.
#[cfg(any(target_vendor = "apple", target_os = "linux", target_os = "windows"))]
pub(crate) fn shallow(from: &[u16], to: &mut [u8]) {
    for (to, from) in to.iter_mut().zip(from) {
        *to = u8::try_from((u32::from(*from) + 128) >> 8).unwrap_or(u8::MAX);
    }
}
