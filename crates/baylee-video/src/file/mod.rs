//! The file a video message is: `WebM` with AV1 and Opus, or MP4 with H.265 or
//! H.264 and AAC.
//!
//! There is one way to write a [`Movie`]. So reading only has to find its
//! pictures and sounds: [`Movie::read`] writes what it found once more, and
//! takes the file if both are the same. A box that is not expected, a second
//! track, a name, a place or a date cannot hide in one.
#![forbid(unsafe_code)]

use crate::{Error, stream::Setup};

mod mp4;
mod webm;

/// The longest video.
pub const MOST_MS: u32 = 120_000;
/// The longest side.
pub const MOST_SIDE: u32 = 3840;
/// The longest shorter side.
pub const MOST_SHORT_SIDE: u32 = 2160;
/// The shortest side.
pub const LEAST_SIDE: u32 = 32;
/// The widest and highest block a chip fills up to.
const BLOCK: (u32, u32) = (64, 16);
/// Samples in a second of sound, and its clock.
pub const RATE: u32 = 48_000;

/// One video.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Movie<'a> {
    /// Its pictures.
    pub video: Video<'a>,
    /// What is heard with them.
    pub sound: Option<Sound<'a>>,
    /// How long it is, in milliseconds.
    pub ms: u32,
}

/// The pictures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Video<'a> {
    /// The headers that come before them.
    pub setup: Setup,
    /// In the order they are decoded.
    pub pictures: Vec<Picture<'a>>,
    /// How many pixels at the right and at the bottom of each decoded picture
    /// belong to none: some chips write AV1 only in whole blocks. Otherwise
    /// the stream itself says where a picture ends, and both are 0.
    pub cut: (u32, u32),
}

/// One coded picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picture<'a> {
    /// When it is shown, in milliseconds.
    pub ms: u32,
    /// As [`Setup::picture`] keeps it.
    pub coded: &'a [u8],
}

/// The sound: Opus beside AV1, each packet 20 ms long, otherwise AAC-LC, each
/// 1024 samples.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sound<'a> {
    /// One or two.
    pub channels: u8,
    /// Samples to leave out at the start, which the encoder needed to begin.
    pub skip: u16,
    /// The packets, without gaps.
    pub packets: Vec<&'a [u8]>,
}

/// What is known of a movie whose every part has been looked at.
struct Checked {
    /// As it is decoded, before anything is cut off.
    coded: (u32, u32),
    /// For each picture, whether reading can start with it.
    keys: Vec<bool>,
}

impl<'a> Movie<'a> {
    /// The file. Nothing in it depends on when, where or by whom it is made.
    ///
    /// # Errors
    /// The movie is outside the limits or has parts no file of ours has.
    pub fn write(&self) -> Result<Vec<u8>, Error> {
        let checked = self.check()?;
        match &self.video.setup {
            Setup::Av1(header) => webm::write(self, header, &checked),
            _ => mp4::write(self, &checked),
        }
    }

    /// The movie in a file of at most `most` bytes that somebody sent.
    ///
    /// # Errors
    /// Every file [`Self::write`] does not make.
    pub fn read(file: &'a [u8], most: usize) -> Result<Self, Error> {
        if file.len() > most {
            return Err(Error::Limit);
        }
        let movie = if file.starts_with(&webm::MAGIC) {
            webm::read(file)
        } else {
            mp4::read(file)
        }?;
        if movie.write()? == file {
            Ok(movie)
        } else {
            Err(Error::Foreign("layout"))
        }
    }

    /// The size of every picture as it is shown.
    ///
    /// # Errors
    /// The headers are damaged.
    pub fn size(&self) -> Result<(u32, u32), Error> {
        let (coded, cut) = (self.video.setup.shape()?.size, self.video.cut);
        let blocks = matches!(self.video.setup, Setup::Av1(_));
        if cut != (0, 0) && !(blocks && cut.0 < BLOCK.0 && cut.1 < BLOCK.1) {
            return Err(Error::Foreign("cut"));
        }
        coded
            .0
            .checked_sub(cut.0)
            .zip(coded.1.checked_sub(cut.1))
            .ok_or(Error::Foreign("cut"))
    }

    fn check(&self) -> Result<Checked, Error> {
        let size = self.size()?;
        let (long, short) = (size.0.max(size.1), size.0.min(size.1));
        if long > MOST_SIDE || !(LEAST_SIDE..=MOST_SHORT_SIDE).contains(&short) {
            return Err(Error::Limit);
        }
        if (size.0 | size.1) & 1 != 0 {
            return Err(Error::Foreign("odd size"));
        }
        let pictures = &self.video.pictures;
        if !(1..=MOST_MS).contains(&self.ms) || pictures.len() > most_pictures(self.ms) {
            return Err(Error::Limit);
        }
        let mut shown: Vec<u32> = pictures.iter().map(|p| p.ms).collect();
        let in_order = shown.is_sorted();
        shown.sort_unstable();
        // AV1 hides its own order inside a picture's data.
        if shown.first() != Some(&0)
            || shown.last().is_some_and(|&last| last >= self.ms)
            || shown.windows(2).any(|w| w[0] == w[1])
            || (!in_order && matches!(self.video.setup, Setup::Av1(_)))
        {
            return Err(Error::Foreign("times"));
        }
        let keys = pictures
            .iter()
            .map(|p| self.video.setup.check(p.coded))
            .collect::<Result<Vec<_>, _>>()?;
        if keys.first() != Some(&true) {
            return Err(Error::Foreign("start"));
        }
        if let Some(sound) = &self.sound {
            sound.check(self)?;
        }
        Ok(Checked {
            coded: self.video.setup.shape()?.size,
            keys,
        })
    }
}

/// The most pictures in so many milliseconds: as many as thirty in each second
/// make, and two that rounding may add.
pub fn most_pictures(ms: u32) -> usize {
    (ms as usize * 31).div_ceil(1000) + 2
}

impl Sound<'_> {
    fn opus(movie: &Movie<'_>) -> bool {
        matches!(movie.video.setup, Setup::Av1(_))
    }

    /// How many samples a packet holds.
    pub(crate) fn samples(opus: bool) -> u32 {
        if opus { RATE / 50 } else { 1024 }
    }

    fn check(&self, movie: &Movie<'_>) -> Result<(), Error> {
        let opus = Self::opus(movie);
        let each = u64::from(Self::samples(opus));
        let length = self.packets.len() as u64 * each;
        // It may end up to a packet after the last picture, never much later.
        let most = u64::from(movie.ms) * u64::from(RATE / 1000) + u64::from(self.skip) + 2 * each;
        if !matches!(self.channels, 1 | 2) || self.packets.is_empty() || self.skip > 4096 {
            return Err(Error::Foreign("sound"));
        }
        if length > most {
            return Err(Error::Limit);
        }
        let fits = |packet: &&[u8]| {
            if opus {
                // One frame of 20 ms with as many channels as the track.
                let Some(&head) = packet.first() else {
                    return false;
                };
                let twenty = matches!(head >> 3, 1 | 5 | 9 | 13 | 15 | 19 | 23 | 27 | 31);
                twenty && head % 4 == 0 && packet.len() <= 1276
            } else {
                !packet.is_empty() && packet.len() <= 768 * usize::from(self.channels)
            }
        };
        if self.packets.iter().all(fits) {
            Ok(())
        } else {
            Err(Error::Foreign("sound packet"))
        }
    }

    /// When packet `at` is heard, in milliseconds, before anything is skipped.
    fn ms(opus: bool, at: usize) -> u32 {
        let samples = at as u64 * u64::from(Self::samples(opus));
        u32::try_from(samples / u64::from(RATE / 1000)).unwrap_or(u32::MAX)
    }
}

/// A forward-only look at a file's bytes.
struct Cursor<'a> {
    rest: &'a [u8],
}

impl<'a> Cursor<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], Error> {
        let (taken, rest) = self.rest.split_at_checked(len).ok_or(Error::Short)?;
        self.rest = rest;
        Ok(taken)
    }

    fn u32(&mut self) -> Result<u32, Error> {
        let (taken, rest) = self.rest.split_first_chunk().ok_or(Error::Short)?;
        self.rest = rest;
        Ok(u32::from_be_bytes(*taken))
    }
}

#[cfg(test)]
pub(crate) mod tests;
