//! Linux uses the distribution's optional libavcodec with a CUDA or VA-API
//! device. Only hardware surfaces qualify. The software player remains the
//! fallback even on machines without any media libraries installed.

mod abi;
mod session;

use crate::{AlignedPlanes, Bounds, Error, Frame, Hevc, Track, nv12::Destination};
use session::{AccessUnit, Session};
use std::ffi::CStr;

type Result<T> = std::result::Result<T, Error>;

enum Codec<'a> {
    Av1(&'a [u8]),
    Hevc(&'a Hevc),
}

impl Codec<'_> {
    fn name(&self) -> &'static CStr {
        match self {
            Self::Av1(_) => c"av1",
            Self::Hevc(_) => c"hevc",
        }
    }
}

/// One bounded access unit per sample. No demuxer, plugin discovery, file
/// names, URLs or libavformat. Each decoder keeps its own reference-counted
/// packet pool, so a loop needs no new input allocations or packet copies.
struct Packets<T = AccessUnit> {
    units: Vec<T>,
    width: u32,
    height: u32,
}

impl<T> Packets<T> {
    fn new(
        bytes: &[u8],
        track: &Track,
        codec: &Codec<'_>,
        own: impl Fn(&[u8]) -> Result<T>,
    ) -> Result<Self> {
        let bounds = Bounds::SHIPPED_LOOP;
        if !bounds.contains_frame(track.width, track.height)
            || !track.width.is_multiple_of(2)
            || !track.height.is_multiple_of(2)
            || track.samples.is_empty()
            || track.samples.len() > bounds.max_samples as usize
        {
            return Err(Error::OutOfBounds("hardware track"));
        }
        let mut units = Vec::with_capacity(track.samples.len());
        let mut remaining = bounds.max_bytes;
        let mut scratch = Vec::new();
        for sample in &track.samples {
            let data = bytes
                .get(sample.offset..)
                .and_then(|tail| tail.get(..sample.len))
                .filter(|data| !data.is_empty() && data.len() <= remaining)
                .ok_or(Error::OutOfBounds("hardware sample"))?;
            scratch.clear();
            let unit = match codec {
                Codec::Hevc(video) => {
                    if units.is_empty() {
                        for header in &video.parameter_sets {
                            scratch.extend_from_slice(&[0, 0, 0, 1]);
                            scratch.extend_from_slice(header);
                        }
                    }
                    annex_b(data, &mut scratch)?;
                    scratch.as_slice()
                }
                // AVIF stores low-overhead AV1 OBUs. An optional sequence
                // header in av1C must precede the first temporal unit.
                Codec::Av1(obus) if units.is_empty() && !obus.is_empty() => {
                    scratch.extend_from_slice(obus);
                    scratch.extend_from_slice(data);
                    scratch.as_slice()
                }
                Codec::Av1(_) => data,
            };
            remaining = remaining
                .checked_sub(unit.len())
                .ok_or(Error::OutOfBounds("hardware stream"))?;
            units.push(own(unit)?);
        }
        Ok(Self {
            units,
            width: track.width,
            height: track.height,
        })
    }
}

fn annex_b(mut input: &[u8], out: &mut Vec<u8>) -> Result<()> {
    while !input.is_empty() {
        let (prefix, rest) = input
            .split_first_chunk::<4>()
            .ok_or(Error::Truncated("HEVC NAL size"))?;
        let len = u32::from_be_bytes(*prefix) as usize;
        let (nal, tail) = rest
            .split_at_checked(len)
            .filter(|(nal, _)| nal.len() >= 2)
            .ok_or(Error::Truncated("HEVC NAL"))?;
        out.extend_from_slice(&[0, 0, 0, 1]);
        out.extend_from_slice(nal);
        input = tail;
    }
    Ok(())
}

/// The libavcodec send/receive interface returns presentation order even
/// for B pictures. Drain delayed frames before flushing at the loop point.
#[derive(Default)]
struct Cursor {
    sent: usize,
    shown: usize,
    draining: bool,
}

impl Cursor {
    fn next(&mut self, stream: &Packets, session: &mut Session) -> Result<()> {
        let count = stream.units.len();
        if self.shown == count {
            if self.sent != count {
                return Err(Error::Decode("excess hardware pictures"));
            }
            if !self.draining {
                session.send(None)?;
            }
            session.rewind()?;
            *self = Self::default();
        }
        while !session.receive()? {
            // Bound lookahead, and refuse a decoder asking for more input
            // after receiving the drain signal.
            if self.draining || self.sent.saturating_sub(self.shown) >= 32 {
                return Err(Error::Decode("hardware reorder limit"));
            }
            if let Some(unit) = stream.units.get(self.sent) {
                session.send(Some(unit))?;
                self.sent += 1;
            } else {
                session.send(None)?;
                self.draining = true;
            }
        }
        self.shown += 1;
        Ok(())
    }
}

pub(super) struct Decoder {
    stream: Packets,
    session: Session,
    cursor: Cursor,
    first_ready: bool,
}

impl Decoder {
    pub(super) fn av1(bytes: &[u8], track: &Track, config: &[u8]) -> Result<Self> {
        let obus = config
            .get(4..)
            .ok_or(Error::Truncated("AV1 configuration"))?;
        Self::open(bytes, track, &Codec::Av1(obus))
    }

    pub(super) fn hevc(bytes: &[u8], hevc: &Hevc) -> Result<Self> {
        Self::open(bytes, &hevc.track, &Codec::Hevc(hevc))
    }

    fn open(bytes: &[u8], track: &Track, codec: &Codec<'_>) -> Result<Self> {
        let mut devices = session::devices().peekable();
        if devices.peek().is_none() {
            return Err(Error::Decode("no Linux video device"));
        }
        let api = abi::system().ok_or(Error::Decode("no compatible system codecs"))?;
        let stream = Packets::new(bytes, track, codec, |unit| AccessUnit::new(api, unit))?;
        for (device, node) in devices {
            let Ok(mut session) =
                Session::open(api, codec.name(), device, node, stream.width, stream.height)
            else {
                continue;
            };
            // Creating a CUDA/VA device alone says nothing about the exact
            // codec, resolution or the ability to transfer a decoded frame.
            let mut cursor = Cursor::default();
            if cursor.next(&stream, &mut session).is_ok() && session.download().is_ok() {
                return Ok(Self {
                    stream,
                    session,
                    cursor,
                    first_ready: true,
                });
            }
        }
        Err(Error::Decode("no usable hardware video device"))
    }

    fn take(&mut self, out: Option<Destination<'_>>) -> Result<()> {
        if !std::mem::take(&mut self.first_ready) {
            self.cursor.next(&self.stream, &mut self.session)?;
            if out.is_some() {
                self.session.download()?;
            }
        }
        if let Some(destination) = out {
            self.session.copy(destination)?;
        }
        Ok(())
    }

    pub(super) fn advance(&mut self, output: &mut Frame) -> Result<()> {
        self.take(Some(Destination::frame(
            output,
            self.stream.width,
            self.stream.height,
        )))
    }

    pub(super) fn advance_aligned(&mut self, output: &mut AlignedPlanes) -> Result<()> {
        self.take(Some(Destination::aligned(
            output,
            self.stream.width,
            self.stream.height,
        )))
    }

    pub(super) fn discard(&mut self) -> Result<()> {
        self.take(None)
    }
}

#[cfg(test)]
mod tests;
