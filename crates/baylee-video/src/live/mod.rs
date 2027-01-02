//! The pictures of a call, sent and received.
//!
//! One picture goes in and its packet comes out before the next one is there.
//! Nothing is looked at ahead, nothing is put in another order, and every
//! picture gets about the same share of the line, so that none of them takes
//! longer on it than two pictures last. Whoever receives them reads each at
//! once, in the locked process, and shows it when its time has come.
//!
//! | What | Where |
//! | --- | --- |
//! | What a camera gives becomes packets, always the newest and in any size | [`send`] |
//! | What a camera means by its numbers | [`colours`] |
//! | What each picture needs of earlier ones, and what the other side has | [`mark`] |
//! | The hardware of NVIDIA | `nvidia` |
//! | That of AMD and Intel | `vulkan` |
//! | That of Apple | `apple` |
//! | What came is read, or asked for again | `read` |
//! | When each picture is to be seen | [`clock`] |
//! | All of that from the client, which reads nothing itself | [`Scene`](crate::apart::Scene) |
//!
//! # How long it takes
//!
//! Milliseconds for half of the pictures, and for all but one in a hundred,
//! at 30 a second. An RTX 40, a Radeon 700M and an M1 Max.
//!
//! | To code one | NVIDIA | AMD | Apple |
//! | --- | --- | --- | --- |
//! | 720p AV1 | 1.2, 1.3 | 2.7, 2.8 | – |
//! | 720p H.265 | 1.5, 1.7 | 1.5, 1.5 | 9.8, 21 |
//! | 720p H.264 | 1.3, 2.2 | 1.7, 1.8 | 9.0, 11 |
//! | 1080p AV1 | 2.4, 3.3 | 5.4, 5.6 | – |
//! | 1080p H.265 | 3.1, 4.4 | 2.6, 3.2 | 7.1, 8.4 |
//! | 1080p H.264 | 2.7, 3.1 | 3.3, 3.6 | 6.5, 7.0 |
//! | 2160p AV1 | 6.0, 6.8 | 20, 24 | – |
//! | 2160p H.265 | 7.5, 8.0 | 10, 12 | 22, 32 |
//! | 2160p H.264 | 9.9, 10 | 12, 12 | 20, 26 |
//!
//! | From a packet to its pixels | NVIDIA | AMD | Apple |
//! | --- | --- | --- | --- |
//! | 720p AV1 | 1.7, 4.1 | 3.6, 4.5 | – |
//! | 720p H.265 | 1.8, 4.6 | 5.8, 7.5 | 2.8, 11 |
//! | 720p H.264 | 1.2, 1.3 | 3.0, 3.9 | 1.5, 20 |
//! | 1080p AV1 | 3.0, 8.4 | 6.5, 7.9 | – |
//! | 1080p H.265 | 2.9, 6.0 | 5.8, 7.7 | 3.9, 20 |
//! | 1080p H.264 | 2.2, 3.6 | 4.7, 5.5 | 1.9, 7.9 |
//! | 2160p AV1 | 9.7, 14 | 19, 22 | – |
//! | 2160p H.265 | 8.1, 22 | 18, 24 | 9.1, 18 |
//! | 2160p H.264 | 7.4, 15 | 13, 15 | 4.3, 19 |
//!
//! # What the hardware does not say
//!
//! - NVIDIA's library has one thread for all sessions of a process, and it
//!   belongs to the first of them. If that one closes before the others, the
//!   process ends: see `crate::turn`.
//! - VA-API reads H.264 wrong after a gap that a later picture steps over, and
//!   says nothing. Such a call gets a whole picture instead.
//! - `VideoToolbox` leaves pictures out to make up for one that was too large,
//!   even for the first one that is only there to warm it up.
//! - `libavcodec` does not follow an AV1 stream on a card into another size. A
//!   new decoder on the same card does, in the time of one picture.

#[cfg(target_vendor = "apple")]
mod apple;
// Seconds of a call, far below where a number of this kind rounds.
#[allow(clippy::cast_precision_loss)]
pub mod clock;
pub mod colours;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod library;
pub mod mark;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod nvidia;
pub(crate) mod read;
pub mod send;
mod thin;
#[cfg(any(target_os = "linux", target_os = "windows"))]
mod vulkan;

#[cfg(any(target_os = "linux", target_os = "windows"))]
use crate::turn::{NVIDIA, Turn};
use crate::{Codec, Size, encode::Refused};

/// What an encoder is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim {
    /// The pictures' size.
    pub size: Size,
    /// Pictures in a second.
    pub rate: u32,
    /// Bits in a second.
    pub bits: u32,
}

/// How one picture should be made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct How {
    /// What it is told apart from.
    pub from: From,
    /// Where it is kept, for a later one that is made from it.
    pub keep: Option<u8>,
    /// No later one will be made from it.
    pub loose: bool,
    /// The newest one that is kept and that the other side is known to have,
    /// for an encoder that wants to hear of it.
    pub known: Option<u8>,
}

/// How it was made in the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Made {
    /// It stands for itself, even if something else was asked for.
    pub key: bool,
    /// Where it is kept.
    pub kept: Option<u8>,
    /// No later one will be made from it.
    pub loose: bool,
}

/// What a picture is made from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum From {
    /// Nothing: it stands for itself.
    #[default]
    Nothing,
    /// The last one that was not loose.
    Last,
    /// The one that is kept there.
    Kept(u8),
}

/// One running encoder.
pub trait Coder: Send {
    /// Codes a picture of the size asked for, its light and then its colours
    /// in pairs, and waits for what comes out: OBUs, or units behind start
    /// codes, with the headers before a picture that stands for itself. An
    /// encoder that leaves a picture out to keep to its aim puts nothing in
    /// `out`; then the next one is made as this one should have been.
    ///
    /// # Errors
    /// The system's refusal. The encoder is of no use afterwards.
    fn code(&mut self, nv12: &[u8], how: How, out: &mut Vec<u8>) -> Result<Made, Refused>;

    /// From the next picture on. Another size begins with one that stands for
    /// itself, whatever is asked for.
    ///
    /// # Errors
    /// The system's refusal, for instance of a size. Another encoder has to
    /// be opened; this one goes on as before.
    fn aim(&mut self, aim: Aim) -> Result<(), Refused>;

    /// How many pictures it can keep.
    fn keeps(&self) -> u8;

    /// Whether [`Self::aim`] goes over to this size within a picture's time.
    /// Otherwise a second encoder is better opened beside this one.
    fn swift(&self, size: Size) -> bool {
        let _ = size;
        false
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl<T: Coder + 'static> Coder for Turn<T> {
    fn code(&mut self, nv12: &[u8], how: How, out: &mut Vec<u8>) -> Result<Made, Refused> {
        (**self).code(nv12, how, out)
    }

    fn aim(&mut self, aim: Aim) -> Result<(), Refused> {
        (**self).aim(aim)
    }

    fn keeps(&self) -> u8 {
        (**self).keeps()
    }

    fn swift(&self, size: Size) -> bool {
        (**self).swift(size)
    }
}

/// Opens the hardware's encoder for a kind of stream.
///
/// # Errors
/// [`Refused`] when this machine has none for it, or none for this size.
pub fn open(codec: Codec, aim: Aim) -> Result<Box<dyn Coder>, Refused> {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    return match NVIDIA.open(|| nvidia::Session::open(codec, aim)) {
        Ok(session) => Ok(Box::new(session)),
        Err(_) => Ok(Box::new(vulkan::Session::open(codec, aim)?)),
    };
    #[cfg(target_vendor = "apple")]
    return Ok(Box::new(apple::Session::open(codec, aim)?));
    // PLATFORM-TODO(android): its encoders are reached through MediaCodec, which is not built yet. Until then a phone sends no picture. `Scene::reads` says what it sees.
    #[cfg(not(any(target_vendor = "apple", target_os = "linux", target_os = "windows")))]
    {
        let _ = (codec, aim);
        Err(Refused {
            what: "any codec",
            code: 0,
        })
    }
}

#[cfg(test)]
mod tests;
