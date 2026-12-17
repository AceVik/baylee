//! Platform boundaries. A successfully opened session is provisional until
//! its first decoded frame. There is no software preference in these APIs.

use super::Output;
use crate::{Error, Hevc, Track};

#[cfg(target_os = "android")]
use crate::android_video as platform;
#[cfg(target_os = "linux")]
use crate::linux_video as platform;
#[cfg(target_os = "windows")]
use crate::windows_video as platform;

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(super) struct Decoder {
    session: crate::apple::Decoder,
    samples: Vec<crate::Sample>,
    presentation: Vec<usize>,
    submitted: usize,
    shown: usize,
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
impl Decoder {
    pub(super) fn av1(_: &[u8], track: &Track, config: &[u8]) -> Result<Self, Error> {
        Ok(Self {
            session: crate::apple::Decoder::av1(config, track.width, track.height)?,
            samples: track.samples.clone(),
            presentation: (0..track.samples.len()).collect(),
            submitted: 0,
            shown: 0,
        })
    }

    pub(super) fn hevc(_: &[u8], hevc: &Hevc) -> Result<Self, Error> {
        let track = &hevc.track;
        Ok(Self {
            session: crate::apple::Decoder::hevc(&hevc.parameter_sets, track.width, track.height)?,
            samples: track.samples.clone(),
            presentation: hevc.presentation.clone(),
            submitted: 0,
            shown: 0,
        })
    }

    pub(super) fn render(&mut self, bytes: &[u8], output: &mut Output<'_>) -> Result<(), Error> {
        // VideoToolbox is synchronous here, so samples arrive in decode
        // order. Keep the bounded set of future reference surfaces on the
        // device and copy only the picture that should actually be shown.
        loop {
            let ready = match output {
                Output::Tight(out) => self.session.take(self.shown, out)?,
                Output::Aligned(out) => self.session.take_aligned(self.shown, out)?,
                Output::Discard => self.session.discard(self.shown)?,
            };
            if ready {
                self.shown += 1;
                if self.shown == self.samples.len() {
                    self.submitted = 0;
                    self.shown = 0;
                }
                return Ok(());
            }
            let sample = self
                .samples
                .get(self.submitted)
                .ok_or(Error::Decode("missing presentation frame"))?;
            let packet = bytes
                .get(sample.offset..)
                .and_then(|b| b.get(..sample.len))
                .ok_or(Error::Truncated("hardware sample"))?;
            self.session
                .decode(packet, self.presentation[self.submitted])?;
            self.submitted += 1;
        }
    }
}

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "android"))]
pub(super) struct Decoder(platform::Decoder);

#[cfg(any(target_os = "windows", target_os = "linux", target_os = "android"))]
impl Decoder {
    pub(super) fn av1(bytes: &[u8], track: &Track, config: &[u8]) -> Result<Self, Error> {
        platform::Decoder::av1(bytes, track, config).map(Self)
    }

    pub(super) fn hevc(bytes: &[u8], hevc: &Hevc) -> Result<Self, Error> {
        platform::Decoder::hevc(bytes, hevc).map(Self)
    }

    pub(super) fn render(&mut self, _: &[u8], output: &mut Output<'_>) -> Result<(), Error> {
        match output {
            Output::Tight(out) => self.0.advance(out),
            Output::Aligned(out) => self.0.advance_aligned(out),
            Output::Discard => self.0.discard(),
        }
    }
}

#[cfg(not(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "ios"
)))]
pub(super) enum Decoder {}

#[cfg(not(any(
    target_os = "windows",
    target_os = "linux",
    target_os = "android",
    target_os = "macos",
    target_os = "ios"
)))]
impl Decoder {
    pub(super) fn av1(_: &[u8], _: &Track, _: &[u8]) -> Result<Self, Error> {
        Err(Error::Unsupported("no hardware decoder"))
    }

    pub(super) fn hevc(_: &[u8], _: &Hevc) -> Result<Self, Error> {
        Err(Error::Unsupported("no hardware decoder"))
    }

    pub(super) fn render(&mut self, _: &[u8], _: &mut Output<'_>) -> Result<(), Error> {
        match *self {}
    }
}
