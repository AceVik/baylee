//! A film as a decoder wants it that is told a codec's name and handed one
//! packet at a time (a browser's `VideoDecoder`): the name of
//! ISO/IEC 14496-15 Annex E and the AV1 ISOBMFF binding §5, the decoder
//! configuration, and when each packet's picture is due.

use crate::boxes::{children, needed};
use crate::{Backend, Bounds, Error, Hevc, Sequence, Track};

/// One film's description and packets. The packets stay in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packets {
    /// The codec's name, `hvc1.1.6.L153.B0` or `av01.0.13M.08`.
    pub codec: String,
    /// The decoder configuration record; empty when the packets carry it.
    pub description: Vec<u8>,
    /// Size, clock and packets, in decode order.
    pub track: Track,
    /// When each packet's picture is due within one pass, in the track's
    /// ticks. Decode order is not display order.
    pub due: Vec<u64>,
}

impl Packets {
    /// Reads `bytes` as the film `backend` plays.
    ///
    /// # Errors
    ///
    /// Whatever [`Hevc::read`] and [`Sequence::read`] refuse, an AV1 stream
    /// that is not 8-bit 4:2:0, and a film with an alpha track of its own.
    pub fn read(bytes: &[u8], backend: Backend, bounds: &Bounds) -> Result<Self, Error> {
        if backend == Backend::HardwareHevc {
            let film = Hevc::read(bytes, bounds)?;
            let due = film
                .presentation
                .iter()
                .map(|&shown| film.track.samples.get(shown).map(|s| s.start_ticks))
                .collect::<Option<_>>()
                .ok_or(Error::OutOfBounds("HEVC display order"))?;
            return Ok(Self {
                codec: hevc_name(&film.configuration),
                description: hevc_record(&film)?,
                track: film.track,
                due,
            });
        }
        let film = Sequence::read(bytes, bounds)?;
        if film.alpha.is_some() {
            return Err(Error::Unsupported("a film with alpha"));
        }
        Ok(Self {
            codec: av1_name(av1_record(bytes)?)?,
            description: Vec::new(),
            due: film.colour.samples.iter().map(|s| s.start_ticks).collect(),
            track: film.colour,
        })
    }

    /// The bytes of packet `index` in the film it was read from.
    #[must_use]
    pub fn packet<'a>(&self, bytes: &'a [u8], index: usize) -> Option<&'a [u8]> {
        let sample = self.track.samples.get(index)?;
        bytes.get(sample.offset..)?.get(..sample.len)
    }
}

/// `hvc1.` profile, compatibility flags from the lowest bit up, tier and
/// level, and the constraint bytes without the zeros at their end.
fn hevc_name(record: &[u8; 22]) -> String {
    use std::fmt::Write as _;
    let space = ["", "A", "B", "C"][usize::from(record[1] >> 6)];
    let tier = if record[1] & 0x20 == 0 { 'L' } else { 'H' };
    let flags = u32::from_be_bytes([record[2], record[3], record[4], record[5]]).reverse_bits();
    let mut name = format!(
        "hvc1.{space}{}.{flags:X}.{tier}{}",
        record[1] & 0x1f,
        record[12]
    );
    let constraints = &record[6..12];
    let used = constraints
        .iter()
        .rposition(|&b| b != 0)
        .map_or(0, |i| i + 1);
    for byte in &constraints[..used] {
        let _ = write!(name, ".{byte:X}");
    }
    name
}

/// `HEVCDecoderConfigurationRecord` again, from its checked parts.
fn hevc_record(film: &Hevc) -> Result<Vec<u8>, Error> {
    let mut record = film.configuration.to_vec();
    record.push(3);
    // VPS, SPS and PPS; each complete, one of it.
    for (kind, set) in [32u8, 33, 34].into_iter().zip(&film.parameter_sets) {
        let len = u16::try_from(set.len()).map_err(|_| Error::OutOfBounds("parameter set"))?;
        record.extend([0x80 | kind, 0, 1]);
        record.extend(len.to_be_bytes());
        record.extend(set);
    }
    Ok(record)
}

/// The `av1C` box of the only track [`Sequence::read`] took.
fn av1_record(bytes: &[u8]) -> Result<&[u8], Error> {
    let mut body = bytes;
    for kind in [b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stsd"] {
        body = needed(&children(body)?, kind, "missing AV1 table")?.body;
    }
    let entries = body.get(8..).ok_or(Error::Truncated("AV1 description"))?;
    let entry = needed(&children(entries)?, b"av01", "missing AV1 entry")?;
    let fields = entry.body.get(78..).ok_or(Error::Truncated("AV1 entry"))?;
    Ok(needed(&children(fields)?, b"av1C", "missing decoder configuration")?.body)
}

/// `av01.` profile, level with its tier, and bit depth.
fn av1_name(record: &[u8]) -> Result<String, Error> {
    let &[marker, level, format, _, ..] = record else {
        return Err(Error::Truncated("AV1 configuration"));
    };
    // Main profile, 8 bits, chroma halved both ways: what every loop is.
    if marker != 0x81 || level >> 5 != 0 || format & 0x7c != 0x0c {
        return Err(Error::Unsupported("AV1 profile"));
    }
    let tier = if format & 0x80 == 0 { 'M' } else { 'H' };
    Ok(format!("av01.0.{:02}{tier}.08", level & 0x1f))
}

#[cfg(test)]
mod tests {
    use super::*;

    const AVIF: &[u8] = include_bytes!("../tests/fixtures/opaque.avif");
    const PROBE: &[u8] = include_bytes!("../tests/fixtures/probe.mp4");
    const REORDERED: &[u8] = include_bytes!("../tests/fixtures/reordered.mp4");

    /// The names are the ones browsers know, worked out from the record.
    #[test]
    fn a_film_is_named_as_a_browser_knows_it() {
        let mut record = [0u8; 22];
        record[1] = 1;
        record[2] = 0x60;
        record[6] = 0xb0;
        record[12] = 153;
        assert_eq!(hevc_name(&record), "hvc1.1.6.L153.B0");
        record[1] = 0x21;
        record[8] = 0x0a;
        assert_eq!(hevc_name(&record), "hvc1.1.6.H153.B0.0.A");
        assert_eq!(av1_name(&[0x81, 13, 0x0c, 0]).unwrap(), "av01.0.13M.08");
        assert_eq!(av1_name(&[0x81, 9, 0x8c, 0]).unwrap(), "av01.0.09H.08");
        for refused in [
            [0x80, 13, 0x0c, 0],
            [0x81, 0x2d, 0x0c, 0],
            [0x81, 13, 0x4c, 0],
        ] {
            assert!(av1_name(&refused).is_err());
        }
        assert!(av1_name(&[0x81, 13]).is_err());
    }

    /// The record handed on is the one in the file, and names the sets.
    #[test]
    fn the_record_is_put_together_as_it_was() {
        let film = Packets::read(PROBE, Backend::HardwareHevc, &Bounds::SHIPPED_LOOP).unwrap();
        let at = PROBE.windows(4).position(|w| w == b"hvcC").unwrap();
        let len = u32::from_be_bytes(PROBE[at - 4..at].try_into().unwrap()) as usize;
        let written = &PROBE[at + 4..at - 4 + len];
        assert_eq!(film.description[..23], written[..23]);
        for (kind, set) in [32u8, 33, 34].into_iter().zip(
            Hevc::read(PROBE, &Bounds::SHIPPED_LOOP)
                .unwrap()
                .parameter_sets,
        ) {
            let place = film.description.windows(set.len()).position(|w| w == set);
            let place = place.expect("the set is in the record");
            assert_eq!(film.description[place - 5] & 0x3f, kind);
        }
    }

    /// Every packet lies in the file, the first picture is due at once, and
    /// a reordered film keeps its display times.
    #[test]
    fn packets_come_in_decode_order_with_their_display_times() {
        for (bytes, backend) in [
            (AVIF, Backend::HardwareAv1),
            (PROBE, Backend::HardwareHevc),
            (REORDERED, Backend::HardwareHevc),
        ] {
            let film = Packets::read(bytes, backend, &Bounds::SHIPPED_LOOP).unwrap();
            assert_eq!(film.due.len(), film.track.samples.len());
            assert_eq!(film.due[0], 0);
            for index in 0..film.due.len() {
                assert!(!film.packet(bytes, index).unwrap().is_empty());
            }
            assert!(film.packet(bytes, film.due.len()).is_none());
            let mut shown = film.due.clone();
            shown.sort_unstable();
            let starts: Vec<u64> = film.track.samples.iter().map(|s| s.start_ticks).collect();
            assert_eq!(shown, starts);
        }
        let film = Packets::read(REORDERED, Backend::HardwareHevc, &Bounds::SHIPPED_LOOP).unwrap();
        assert!(
            !film.due.is_sorted(),
            "the fixture holds reordered pictures"
        );
    }
}
