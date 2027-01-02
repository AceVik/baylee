//! Making the stream: by the system's own hardware where there is one.

#[cfg(target_vendor = "apple")]
pub(crate) mod apple;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod microsoft;

#[cfg(target_os = "linux")]
use crate::turn::{NVIDIA, Turn};
use crate::{Codec, Size, frame::Planes};

/// What an encoder is asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    /// The pictures' size. The stream's can be larger where a chip only makes
    /// whole blocks; the picture is its upper left part.
    pub size: Size,
    /// Pictures in a second, as far as is known before.
    pub rate: u32,
    /// What decides how much data it spends.
    pub aim: Aim,
}

/// What decides how much data an encoder spends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    /// A file that looks the same whichever chip made it, from 0 to 100. At 55
    /// hardly anybody tells it from the source (VMAF 94 to 98 in five clips).
    Quality(u8),
    /// A file with so many bits in a second on average. What leaves at once
    /// is made by [`crate::live`].
    Bits(u32),
}

/// What came out for one picture, in the order it is decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packet {
    /// When it is shown.
    pub ms: u32,
    /// The stream's part: OBUs, or units behind start codes, the first with
    /// its headers.
    pub coded: Vec<u8>,
}

/// Why an encoder or a decoder could not be opened or went on no longer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the system refused {what} ({code})")]
pub struct Refused {
    /// What it was asked for.
    pub what: &'static str,
    /// The system's own number.
    pub code: i32,
}

/// One running encoder.
pub trait Encoder {
    /// Hands over the next picture. `key` asks for one that needs no other.
    /// Whatever is ready by then is put behind `out`.
    ///
    /// # Errors
    ///
    /// The system's refusal. The encoder is of no use afterwards.
    fn push(
        &mut self,
        planes: &Planes,
        ms: u32,
        key: bool,
        out: &mut Vec<Packet>,
    ) -> Result<(), Refused>;

    /// Waits for everything that is still on its way.
    ///
    /// # Errors
    ///
    /// The system's refusal.
    fn finish(&mut self, out: &mut Vec<Packet>) -> Result<(), Refused>;
}

#[cfg(target_os = "linux")]
impl<T: Encoder + Send + 'static> Encoder for Turn<T> {
    fn push(
        &mut self,
        planes: &Planes,
        ms: u32,
        key: bool,
        out: &mut Vec<Packet>,
    ) -> Result<(), Refused> {
        (**self).push(planes, ms, key, out)
    }

    fn finish(&mut self, out: &mut Vec<Packet>) -> Result<(), Refused> {
        (**self).finish(out)
    }
}

/// Opens the hardware's encoder for a kind of stream. Windows has one for
/// H.264 on the processor as well.
///
/// # Errors
///
/// [`Refused`] when this machine has none for it, or none for this size.
pub fn open(codec: Codec, config: Config) -> Result<Box<dyn Encoder>, Refused> {
    #[cfg(target_vendor = "apple")]
    return Ok(Box::new(apple::Session::open(codec, config)?));
    #[cfg(target_os = "linux")]
    return match NVIDIA.open(|| linux::Session::open(linux::Maker::Nvidia, codec, config)) {
        Ok(session) => Ok(Box::new(session)),
        Err(_) => Ok(Box::new(linux::Session::open(
            linux::Maker::Vaapi,
            codec,
            config,
        )?)),
    };
    #[cfg(target_os = "windows")]
    return Ok(Box::new(microsoft::Session::open(codec, config)?));
    #[cfg(not(any(target_vendor = "apple", target_os = "linux", target_os = "windows")))]
    {
        let _ = (codec, config);
        Err(Refused {
            what: "any codec",
            code: 0,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests;
