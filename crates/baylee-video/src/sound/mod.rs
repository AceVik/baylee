//! Making the sound's packets: Opus for the files with AV1, AAC for the
//! others, both at a rate where nobody tells them from the source.

#[cfg(target_vendor = "apple")]
mod apple;
// PLATFORM(browser): a page reads no videos yet and stays small without it.
#[cfg(not(target_arch = "wasm32"))]
pub mod hear;
#[cfg(target_os = "linux")]
mod linux;

use crate::{Codec, Sound, encode::Refused};

/// Coded sound with everything a file needs to hold it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track {
    channels: u8,
    skip: u16,
    packets: Vec<Vec<u8>>,
}

impl Track {
    /// As a file takes it.
    pub fn sound(&self) -> Sound<'_> {
        Sound {
            channels: self.channels,
            skip: self.skip,
            packets: self.packets.iter().map(Vec::as_slice).collect(),
        }
    }

    /// Its bytes.
    pub fn len(&self) -> usize {
        self.packets.iter().map(Vec::len).sum()
    }

    /// Whether there is none.
    pub fn is_empty(&self) -> bool {
        self.packets.is_empty()
    }
}

/// Codes a whole sound of one or two channels, 48,000 samples a second each,
/// channel beside channel, for a file with pictures of this kind.
///
/// # Errors
///
/// [`Refused`] when there is nothing to hear or the system has no encoder.
pub fn encode(codec: Codec, channels: u8, samples: &[f32]) -> Result<Track, Refused> {
    let whole = usize::from(channels);
    if !matches!(channels, 1 | 2) || samples.is_empty() || !samples.len().is_multiple_of(whole) {
        return Err(missing("sound"));
    }
    if codec == Codec::Av1 {
        return opus(channels, samples).ok_or(missing("Opus"));
    }
    #[cfg(target_vendor = "apple")]
    return apple::aac(channels, samples);
    #[cfg(target_os = "linux")]
    return linux::aac(channels, samples);
    #[cfg(not(any(target_vendor = "apple", target_os = "linux")))]
    Err(missing("AAC"))
}

const fn missing(what: &'static str) -> Refused {
    Refused { what, code: 0 }
}

/// Bits in a second on average: measured as good as the source for both.
pub(crate) const fn bits(channels: u8) -> u32 {
    match channels {
        0 => 0,
        1 => 96_000,
        _ => 160_000,
    }
}

// PLATFORM(browser): a page makes no videos yet and stays small without it.
#[cfg(target_arch = "wasm32")]
fn opus(_: u8, _: &[f32]) -> Option<Track> {
    None
}

// PLATFORM(browser): as above, the other half.
#[cfg(not(target_arch = "wasm32"))]
fn opus(channels: u8, samples: &[f32]) -> Option<Track> {
    use opurs::{Application, Bitrate, Channels, Complexity, Encoder, RateControl, SampleRate};

    let count = usize::from(channels);
    let layout = if count == 1 {
        Channels::Mono
    } else {
        Channels::Stereo
    };
    let mut encoder = Encoder::new(SampleRate::Hz48000, layout, Application::Audio).ok()?;
    encoder.set_bitrate(Bitrate::try_from(bits(channels)).ok()?);
    encoder.set_rate_control(RateControl::Vbr);
    encoder.set_complexity(Complexity::try_from(10).ok()?);
    let skip = encoder.lookahead();
    let each = Sound::samples(true) as usize * count;
    let mut frame = vec![0.; each];
    let mut buffer = [0; 1276];
    let mut packets = Vec::new();
    // What the encoder holds back at the end comes out with silence.
    for at in (0..samples.len() + skip * count).step_by(each) {
        let here = samples.get(at..).unwrap_or_default();
        let here = &here[..here.len().min(each)];
        frame[..here.len()].copy_from_slice(here);
        frame[here.len()..].fill(0.);
        let len = encoder.encode_float(&frame, &mut buffer).ok()?;
        packets.push(buffer[..len].to_vec());
    }
    Some(Track {
        channels,
        skip: u16::try_from(skip).unwrap_or(0),
        packets,
    })
}

#[cfg(test)]
mod tests;
