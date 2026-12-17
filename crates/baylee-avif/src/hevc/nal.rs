//! Bound the format before creating a decoder. Only the three checked
//! parameter sets reach it, and samples cannot change those parameters.

use crate::boxes::Cursor;
use crate::{Bounds, Error, Track};

pub(super) fn parameters(
    body: &[u8],
    track: &Track,
    bounds: &Bounds,
) -> Result<[Vec<u8>; 3], Error> {
    let mut at = Cursor::new(body);
    let config = at.take(23, "HEVC configuration")?;
    // ISO/IEC 14496-15 HEVCDecoderConfigurationRecord. Main profile,
    // 4:2:0, no extra depth, four-byte NAL lengths, one temporal layer.
    if config[0] != 1
        || config[1] & 0xdf != 1
        || config[6] & 0xc0 != 0x80
        || config[13..22] != [0xf0, 0, 0xfc, 0xfd, 0xf8, 0xf8, 0, 0, 0xf]
        || !matches!(config[22], 3 | 4)
    {
        return Err(Error::Unsupported("HEVC configuration"));
    }
    let mut sets = [Vec::new(), Vec::new(), Vec::new()];
    for i in 0..config[22] {
        let kind = if i == 3 { 39 } else { 32 + i };
        let tag = at.take(1, "HEVC array type")?[0];
        if tag & 0x7f != kind || at.u16("array count")? != 1 {
            return Err(Error::Unsupported("HEVC parameter array"));
        }
        let length = usize::from(at.u16("NAL size")?);
        let unit = at.take(length, "HEVC parameter set")?;
        if !(4..=4096).contains(&length) || unit[..2] != [kind << 1, 1] {
            return Err(Error::Unsupported("HEVC parameter NAL"));
        }
        if i < 3 {
            sets[usize::from(i)] = unit.to_vec();
        }
        // Optional encoder SEI is ignored, never passed to the decoder.
    }
    if !at.rest().is_empty() {
        return Err(Error::Unsupported("trailing HEVC configuration"));
    }
    let (vps, sps, pps) = (&sets[0], &sets[1], &sets[2]);
    let mut video = Bits::from_nal(vps)?;
    // ID 0, single base layer, no sublayers.
    if video.take(32)? != 0x0c01_ffff {
        return Err(Error::Unsupported("HEVC layers"));
    }
    video.profile(config)?;
    video.ordering()?;
    if pps.len() < 5 || pps[2] & 0xf0 != 0xc0 || contains_start_code(pps) {
        return Err(Error::Unsupported("HEVC picture parameters"));
    }
    sequence(sps, config, track, bounds)?;
    Ok(sets)
}

/// One first slice per access unit, no in-band parameters or side data.
/// The first is IDR. All following pictures are `TRAIL_N` or `TRAIL_R`.
pub(super) fn picture(unit: &[u8], first: bool) -> Result<(), Error> {
    let mut at = Cursor::new(unit);
    let length = at.u32("access unit size")? as usize;
    let nal = at.rest();
    if length != nal.len()
        || length < 4
        || nal[1] != 1
        || contains_start_code(nal)
        || !(if first {
            matches!(nal[0], 38 | 40) && nal[2] & 0xa0 == 0xa0
        } else {
            matches!(nal[0], 0 | 2) && nal[2] & 0xc0 == 0xc0
        })
    {
        return Err(Error::Unsupported(
            "expected one HEVC slice referencing PPS zero",
        ));
    }
    Ok(())
}

/// Some hardware APIs take Annex B. A start code inside a length-prefixed
/// slice would split it into more units after conversion, including possible
/// new parameter sets. VPS and SPS already check emulation prevention.
pub(super) fn contains_start_code(nal: &[u8]) -> bool {
    let mut end = 2;
    while end < nal.len() {
        let last = nal[end];
        if last == 1 && nal[end - 2] == 0 && nal[end - 1] == 0 {
            return true;
        }
        // A nonzero byte cannot be either zero of the next candidate.
        // This walk happens once per loop opening, never per replay.
        end += if last == 0 { 1 } else { 3 };
    }
    false
}

fn sequence(sps: &[u8], config: &[u8], track: &Track, bounds: &Bounds) -> Result<(), Error> {
    let mut bits = Bits::from_nal(sps)?;
    if bits.take(8)? != 1 {
        return Err(Error::Unsupported("HEVC layer or VPS reference"));
    }
    bits.profile(config)?;
    if bits.ue()? != 0 || bits.ue()? != 1 {
        return Err(Error::Unsupported("HEVC SPS id or chroma format"));
    }
    let width = bits.ue()?;
    let height = bits.ue()?;
    // 4:2:0 crop units are two luma samples. x265 pads the right and
    // bottom to a coding block. Do not accept a small crop of a giant frame.
    let mut right = 0;
    let mut bottom = 0;
    if bits.take(1)? != 0 {
        if bits.ue()? != 0 {
            return Err(Error::Unsupported("HEVC left crop"));
        }
        right = bits.ue()?;
        if bits.ue()? != 0 {
            return Err(Error::Unsupported("HEVC top crop"));
        }
        bottom = bits.ue()?;
    }
    if right > 7
        || bottom > 7
        || width != track.width + 2 * right
        || height != track.height + 2 * bottom
        || !bounds.contains_frame(width, height)
        || bits.ue()? != 0
        || bits.ue()? != 0
        || bits.ue()? > 12
    {
        return Err(Error::OutOfBounds("HEVC coded geometry, bit depth or POC"));
    }
    bits.ordering()?;
    // Coding and transform block sizes, then transform hierarchy depth.
    for _ in 0..6 {
        if bits.ue()? > 5 {
            return Err(Error::Unsupported("HEVC block sizes"));
        }
    }
    if bits.take(1)? != 0 {
        return Err(Error::Unsupported("HEVC scaling lists"));
    }
    bits.take(2)?; // AMP and SAO
    if bits.take(1)? != 0 || bits.ue()? != 0 || bits.take(1)? != 0 {
        return Err(Error::Unsupported("HEVC PCM or SPS reference sets"));
    }
    bits.take(2)?; // Temporal prediction and intra smoothing.
    bits.vui(track)
}

struct Bits {
    data: Vec<u8>,
    bit: usize,
}

impl Bits {
    /// H.265 §7.3.1.1. Remove emulation prevention only on the small,
    /// bounded parameter sets. Slices stay untouched in the input file.
    fn from_nal(unit: &[u8]) -> Result<Self, Error> {
        let mut data = Vec::with_capacity(unit.len());
        let mut zeros = 0;
        for (index, &byte) in unit.iter().enumerate().skip(2) {
            if zeros == 2 && byte <= 3 {
                if byte != 3 || unit.get(index + 1).is_none_or(|&b| b > 3) {
                    return Err(Error::Unsupported("HEVC emulation prevention"));
                }
                zeros = 0;
                continue;
            }
            zeros = if byte == 0 { zeros + 1 } else { 0 };
            data.push(byte);
        }
        Ok(Self { data, bit: 0 })
    }

    fn take(&mut self, n: usize) -> Result<u32, Error> {
        let mut value = 0;
        for _ in 0..n {
            let byte = self
                .data
                .get(self.bit / 8)
                .ok_or(Error::Truncated("HEVC parameters"))?;
            value = (value << 1) | u32::from((byte >> (7 - self.bit % 8)) & 1);
            self.bit += 1;
        }
        Ok(value)
    }

    /// The largest unsigned Exp-Golomb field we need fits in 16 bits.
    fn ue(&mut self) -> Result<u32, Error> {
        let mut zeros = 0;
        while self.take(1)? == 0 {
            zeros += 1;
            if zeros > 15 {
                return Err(Error::OutOfBounds("HEVC parameter code"));
            }
        }
        Ok((1 << zeros) - 1 + self.take(zeros)?)
    }

    fn profile(&mut self, config: &[u8]) -> Result<(), Error> {
        for &byte in &config[1..13] {
            if self.take(8)? != u32::from(byte) {
                return Err(Error::Unsupported("inconsistent HEVC profile"));
            }
        }
        Ok(())
    }

    fn ordering(&mut self) -> Result<(), Error> {
        self.take(1)?; // One layer, so always exactly one set of values.
        let buffering = self.ue()?;
        if buffering >= 16 || self.ue()? > buffering {
            return Err(Error::OutOfBounds("HEVC decoder buffer"));
        }
        self.ue()?; // max_latency_increase_plus1
        Ok(())
    }

    fn vui(&mut self, track: &Track) -> Result<(), Error> {
        if self.take(1)? != 1 || (self.take(1)? != 0 && self.take(8)? != 1) {
            return Err(Error::Unsupported("HEVC VUI or aspect ratio"));
        }
        if self.take(1)? != 0 {
            self.take(1)?; // overscan_appropriate_flag
        }
        // video_signal_type present, TV range, explicitly BT.709 for
        // primaries, transfer and matrix.
        if self.take(6)? & 0b10_0011 != 0b10_0001 || self.take(24)? != 0x01_01_01 {
            return Err(Error::Unsupported("expected HEVC limited BT.709"));
        }
        if self.take(1)? != 0 && (self.ue()? > 5 || self.ue()? > 5) {
            return Err(Error::Unsupported("HEVC chroma location"));
        }
        if self.take(5)? != 1 {
            return Err(Error::Unsupported("HEVC interlacing, window or timing"));
        }
        let tick = u64::from(self.take(32)?);
        let scale = u64::from(self.take(32)?);
        if tick == 0 || track.timescale.get() * tick != track.samples[0].duration_ticks * scale {
            return Err(Error::Unsupported("HEVC clock disagreement"));
        }
        Ok(())
    }
}
