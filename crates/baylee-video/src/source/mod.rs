//! Reading the video somebody wants to send, by the system's own players.
//!
//! What comes out is upright, in BT.709, as large and as quick as asked, its
//! sound at 48,000 samples a second. Runs in the helper process only: the
//! file may come from anywhere.

use std::{
    fs::File,
    io::{self, Read},
    path::Path,
};

#[cfg(target_vendor = "apple")]
mod apple;
#[cfg(any(target_os = "windows", test))]
mod edits;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod microsoft;
// Numbers of a picture, far below where a number of this kind rounds.
#[cfg(any(target_os = "windows", test))]
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
#[allow(clippy::cast_precision_loss)]
mod upright;

#[cfg(target_vendor = "apple")]
use apple as system;
#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "windows")]
use microsoft as system;

// One of those above goes before what comes from here.
#[allow(unused_imports, clippy::wildcard_imports)]
use others::*;

use crate::{
    Planes, Size,
    encode::Refused,
    file::{MOST_SHORT_SIDE, MOST_SIDE},
};

/// What a file says about itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// How wide and high it is shown, turned as the camera was held.
    pub size: (u32, u32),
    /// How long it is, in milliseconds.
    pub ms: u32,
    /// Pictures in a second, on average.
    pub rate: f32,
    /// Channels of its sound: none, one or two.
    pub channels: u8,
}

impl Look {
    /// The largest size of its form that a message can have with a shorter
    /// side of at most `short` pixels. Never larger than it is itself.
    ///
    /// None for forms no message has: a line, or nothing at all.
    pub fn fit(&self, short: u32) -> Option<Size> {
        let (wide, high) = (u64::from(self.size.0), u64::from(self.size.1));
        let (small, large) = (wide.min(high), wide.max(high));
        if small == 0 {
            return None;
        }
        let short = u64::from(short.min(MOST_SHORT_SIDE));
        // The side that is too large by more decides for both.
        let (to, of) = [(short, small), (u64::from(MOST_SIDE), large), (1, 1)]
            .into_iter()
            .min_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)))?;
        let side = |side: u64| u32::try_from((side * to + of) / (2 * of) * 2).unwrap_or(0);
        Size::new(side(wide), side(high)).ok()
    }

    /// How many pictures a second a message of it has: its own number up to
    /// 30, above that every second or third.
    pub fn rate(&self) -> f32 {
        // A little more than 30 is 30: cameras are never exact.
        self.rate / (self.rate / 31.).ceil().max(1.)
    }
}

/// Which part is read, and how.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// Pictures are made this large.
    pub size: Size,
    /// From where, in milliseconds.
    pub from: u32,
    /// For how long.
    pub ms: u32,
}

/// A part of a file, piece by piece.
pub trait Source: Send {
    /// The next picture and when it is shown, counted from the part's start,
    /// or none after the last.
    ///
    /// # Errors
    ///
    /// The system could not read on.
    fn picture(&mut self, into: &mut Planes) -> Result<Option<u32>, Refused>;

    /// Puts a little more sound at the end of `into`: 48,000 samples a second,
    /// channel beside channel. False when there is no more.
    ///
    /// # Errors
    ///
    /// The system could not read on.
    fn sound(&mut self, into: &mut Vec<f32>) -> Result<bool, Refused>;
}

/// Samples of one channel in so many milliseconds.
#[allow(dead_code)] // Not every system is asked yet.
const fn samples(ms: u32) -> usize {
    ms as usize * (crate::file::RATE as usize / 1000)
}

/// The file somebody chose, by the name this process knows it by.
pub(crate) fn open(path: &Path) -> io::Result<File> {
    #[cfg(windows)]
    if let Some(file) = crate::apart::handed(path) {
        return file;
    }
    File::open(path)
}

/// What a file is, as far as its first bytes say. Lists of other files and
/// addresses, which the systems' players would follow, are none of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// MP4, MOV, 3GP: what phones and cameras write.
    Mp4,
    /// `WebM` and Matroska: browsers and screen recorders.
    Matroska,
    /// The old one.
    Avi,
}

impl Kind {
    /// By a file's first bytes.
    pub fn find(start: &[u8]) -> Option<Self> {
        match start {
            [0x1A, 0x45, 0xDF, 0xA3, ..] => Some(Self::Matroska),
            [
                b'R',
                b'I',
                b'F',
                b'F',
                _,
                _,
                _,
                _,
                b'A',
                b'V',
                b'I',
                b' ',
                ..,
            ] => Some(Self::Avi),
            [_, _, _, _, name @ ..] => [b"ftyp", b"moov", b"mdat", b"wide", b"free", b"skip"]
                .iter()
                .any(|n| name.starts_with(*n))
                .then_some(Self::Mp4),
            _ => None,
        }
    }

    fn of(path: &Path) -> Result<Self, Refused> {
        let mut start = [0; 16];
        let read = open(path).and_then(|mut file| file.read(&mut start));
        let read = read.map_err(|e| Refused {
            what: "the file",
            code: e.raw_os_error().unwrap_or(0),
        })?;
        Self::find(&start[..read]).ok_or(Refused {
            what: "this kind of file",
            code: 0,
        })
    }
}

/// A file that can be read, by as many at once as like.
pub struct Clip {
    opened: system::Opened,
}

impl Clip {
    /// Looks into the file at `path`.
    ///
    /// # Errors
    ///
    /// [`Refused`] when the system cannot read it or there is no picture in it.
    pub fn open(path: &Path) -> Result<Self, Refused> {
        let kind = Kind::of(path)?;
        system::Opened::new(path, kind).map(|opened| Self { opened })
    }

    /// What it says about itself.
    pub const fn look(&self) -> Look {
        self.opened.look
    }

    /// Starts to read a part of it.
    ///
    /// # Errors
    ///
    /// [`Refused`] when the system cannot read it after all.
    pub fn read(&self, part: Part) -> Result<Box<dyn Source + '_>, Refused> {
        self.opened.read(part)
    }
}

/// For systems whose own players are not asked yet.
#[allow(dead_code, clippy::unused_self)]
mod others {
    pub(super) mod system {
        use super::super::{Kind, Look, Part, Path, Refused, Source};

        pub(in crate::source) struct Opened {
            pub look: Look,
        }

        impl Opened {
            pub(in crate::source) fn new(_: &Path, kind: Kind) -> Result<Self, Refused> {
                Err(Refused {
                    what: "any file",
                    code: kind as i32,
                })
            }

            pub(in crate::source) fn read(&self, _: Part) -> Result<Box<dyn Source + '_>, Refused> {
                Err(Refused {
                    what: "any file",
                    code: 0,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests;
