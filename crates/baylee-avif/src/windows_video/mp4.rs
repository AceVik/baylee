//! Build a single, local video stream for Media Foundation. AVIF has a
//! picture handler and can also contain a still, which the MPEG-4 reader
//! may mistake for the animation. Do not pass an input file's references,
//! edit lists, extra streams or metadata to the native container parser.
//! Return only the header. The caller appends the checked samples directly
//! to its in-memory stream in decode order, with no second movie allocation.

use crate::{Bounds, Error, Hevc, Track};

const STEP: u32 = 1_000;
const IDENTITY: [u32; 9] = [1 << 16, 0, 0, 0, 1 << 16, 0, 0, 0, 1 << 30];

pub(super) fn av1(bytes: &[u8], track: &Track, av1c: &[u8]) -> Result<Vec<u8>, Error> {
    // Main profile, 8-bit, 4:2:0. The sequence header is already present
    // in the first sync sample of an AVIF sequence.
    if !(4..=65_536).contains(&av1c.len())
        || av1c[0] != 0x81
        || av1c[1] >> 5 != 0
        || av1c[2] & 0x7c != 0x0c
    {
        return Err(Error::Unsupported("MP4 AV1 configuration"));
    }
    header(bytes, track, *b"av01", *b"av1C", av1c, None)
}

pub(super) fn hevc(bytes: &[u8], movie: &Hevc) -> Result<Vec<u8>, Error> {
    // Rebuild hvcC with only the checked VPS, SPS and PPS. In particular,
    // discard the optional encoder information SEI.
    let mut config = movie.configuration.to_vec();
    config.push(3);
    for (kind, set) in [32, 33, 34].into_iter().zip(&movie.parameter_sets) {
        if !(4..=4096).contains(&set.len()) || set[..2] != [kind << 1, 1] {
            return Err(Error::Unsupported("MP4 HEVC parameters"));
        }
        config.extend_from_slice(&[0x80 | kind, 0, 1]);
        config.extend_from_slice(&(set.len() as u16).to_be_bytes());
        config.extend_from_slice(set);
    }
    header(
        bytes,
        &movie.track,
        *b"hvc1",
        *b"hvcC",
        &config,
        Some(&movie.presentation),
    )
}

/// A checked constant-rate timeline. Rescale one frame to STEP units so
/// even a high-resolution source clock fits the 32-bit movie tables.
struct Movie<'a> {
    track: &'a Track,
    count: u32,
    scale: u32,
    payload: u32,
    delay: u32,
    order: &'a [usize],
}

impl<'a> Movie<'a> {
    fn checked(bytes: &[u8], track: &'a Track, order: Option<&'a [usize]>) -> Result<Self, Error> {
        let limits = Bounds::SHIPPED_LOOP;
        if bytes.len() > limits.max_bytes
            || !limits.contains_frame(track.width, track.height)
            || (track.width | track.height) & 1 != 0
            || !(2..=limits.max_samples as usize).contains(&track.samples.len())
        {
            return Err(Error::OutOfBounds("MP4 stream size"));
        }
        let count = track.samples.len() as u32;
        let step = track.samples[0].duration_ticks;
        let scale = track.timescale.get();
        if step == 0
            || !scale.is_multiple_of(step)
            || scale / step > 60
            || step.checked_mul(u64::from(count)) != Some(track.total_ticks)
            || u64::from(count) * 1000 > u64::from(limits.max_duration_ms) * (scale / step)
        {
            return Err(Error::OutOfBounds("MP4 frame rate or duration"));
        }
        let mut end = 0;
        let mut payload = 0;
        for (i, sample) in track.samples.iter().enumerate() {
            if sample.duration_ticks != step || sample.start_ticks != step * i as u64 {
                return Err(Error::Unsupported("variable MP4 timing"));
            }
            if sample.len == 0
                || sample.offset < end
                || sample.len > bytes.len().saturating_sub(sample.offset)
            {
                return Err(Error::Truncated("invalid or overlapping MP4 samples"));
            }
            end = sample.offset + sample.len;
            payload += sample.len as u32;
        }

        // A non-negative ctts v0 offset gives each frame its display time.
        // One rate-1 edit shifts the start back to zero for B-frame streams.
        let mut delay = 0;
        if let Some(order) = order {
            if order.len() != count as usize || order[0] != 0 {
                return Err(Error::Unsupported("incomplete MP4 display order"));
            }
            let mut seen = vec![false; order.len()];
            for (decode, &display) in order.iter().enumerate() {
                if display >= seen.len() || seen[display] || display.abs_diff(decode) >= 16 {
                    return Err(Error::Unsupported("invalid MP4 reorder window"));
                }
                seen[display] = true;
                delay = delay.max(decode.saturating_sub(display) as u32);
            }
        }
        Ok(Self {
            track,
            count,
            scale: (scale / step) as u32 * STEP,
            payload,
            delay,
            order: order.unwrap_or_default(),
        })
    }

    fn duration(&self) -> u32 {
        self.count * STEP
    }
}

#[derive(Default)]
struct Header(Vec<u8>);

impl Header {
    fn words(&mut self, values: &[u32]) {
        for value in values {
            self.0.extend_from_slice(&value.to_be_bytes());
        }
    }

    fn atom(&mut self, kind: [u8; 4], write: impl FnOnce(&mut Self)) {
        let start = self.0.len();
        self.words(&[0]);
        self.0.extend_from_slice(&kind);
        write(self);
        // All boxes together hold < 1 KiB of fixed fields, at most
        // 12 bytes per sample (≤ 2400 samples) and the bounded codec config.
        let size = (self.0.len() - start) as u32;
        self.0[start..start + 4].copy_from_slice(&size.to_be_bytes());
    }

    fn fields(&mut self, kind: [u8; 4], words: &[u32]) {
        self.atom(kind, |out| out.words(words));
    }

    fn movie_header(&mut self, m: &Movie<'_>) {
        self.atom(*b"mvhd", |out| {
            out.words(&[0, 0, 0, m.scale, m.duration(), 1 << 16, 1 << 24, 0, 0]);
            out.words(&IDENTITY);
            out.words(&[0, 0, 0, 0, 0, 0, 2]);
        });
    }

    fn track_header(&mut self, m: &Movie<'_>) {
        self.atom(*b"tkhd", |out| {
            out.words(&[3, 0, 0, 1, 0, m.duration(), 0, 0, 0, 0]);
            out.words(&IDENTITY);
            out.words(&[m.track.width << 16, m.track.height << 16]);
        });
        if m.delay != 0 {
            self.atom(*b"edts", |out| {
                out.fields(*b"elst", &[0, 1, m.duration(), m.delay * STEP, 1 << 16]);
            });
        }
    }

    fn description(&mut self, track: &Track, codec: [u8; 4], record: [u8; 4], config: &[u8]) {
        self.atom(*b"stsd", |out| {
            out.words(&[0, 1]);
            out.atom(codec, |out| {
                // VisualSampleEntry: local data reference 1, 72 dpi, one
                // picture per sample, empty compressor name, 24-bit colour.
                out.words(&[0, 1, 0, 0, 0, 0, (track.width << 16) | track.height]);
                out.words(&[72 << 16, 72 << 16, 0]);
                out.0.extend_from_slice(&[0, 1]);
                out.0.extend_from_slice(&[0; 32]);
                out.words(&[0x0018_ffff]);
                out.atom(record, |out| out.0.extend_from_slice(config));
                out.atom(*b"colr", |out| {
                    out.0.extend_from_slice(b"nclx\0\x01\0\x01\0\x01\0");
                });
            });
        });
    }

    fn samples(&mut self, m: &Movie<'_>) {
        self.fields(*b"stts", &[0, 1, m.count, STEP]);
        self.fields(*b"stss", &[0, 1, 1]);
        if m.delay != 0 {
            self.atom(*b"ctts", |out| {
                out.words(&[0, m.count]);
                for (i, &display) in m.order.iter().enumerate() {
                    out.words(&[1, (m.delay + display as u32 - i as u32) * STEP]);
                }
            });
        }
        self.fields(*b"stsc", &[0, 1, 1, m.count, 1]);
        self.atom(*b"stsz", |out| {
            out.words(&[0, 0, m.count]);
            for sample in &m.track.samples {
                out.words(&[sample.len as u32]);
            }
        });
        // The last field of moov is the one chunk offset. Only the mdat
        // header follows, so the first sample starts 8 bytes after stco.
        let data = self.0.len() as u32 + 20 + 8;
        self.fields(*b"stco", &[0, 1, data]);
    }
}

fn header(
    bytes: &[u8],
    track: &Track,
    codec: [u8; 4],
    record: [u8; 4],
    config: &[u8],
    order: Option<&[usize]>,
) -> Result<Vec<u8>, Error> {
    let m = Movie::checked(bytes, track, order)?;
    let mut out = Header::default();
    out.atom(*b"ftyp", |out| {
        out.0.extend_from_slice(b"isom\0\0\x02\0isomiso6mp42");
        out.0.extend_from_slice(&codec);
    });
    out.atom(*b"moov", |out| {
        out.movie_header(&m);
        out.atom(*b"trak", |out| {
            out.track_header(&m);
            out.atom(*b"mdia", |out| {
                out.fields(*b"mdhd", &[0, 0, 0, m.scale, m.duration(), 0x55c4_0000]);
                out.atom(*b"hdlr", |out| {
                    out.0.extend_from_slice(&[0; 8]);
                    out.0.extend_from_slice(b"vide");
                    out.0.extend_from_slice(&[0; 13]);
                });
                out.atom(*b"minf", |out| {
                    out.fields(*b"vmhd", &[1, 0, 0]);
                    out.atom(*b"dinf", |out| {
                        out.atom(*b"dref", |out| {
                            out.words(&[0, 1]);
                            out.fields(*b"url ", &[1]); // self-contained
                        });
                    });
                    out.atom(*b"stbl", |out| {
                        out.description(track, codec, record, config);
                        out.samples(&m);
                    });
                });
            });
        });
    });
    out.words(&[m.payload + 8]);
    out.0.extend_from_slice(b"mdat");
    Ok(out.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Sequence, boxes::children};

    const AVIF: &[u8] = include_bytes!("../../tests/fixtures/opaque.avif");
    const CONFIG: &[u8] = &[0x81, 0, 0x0c, 0];
    const HEVC: &[u8] = include_bytes!("../../tests/fixtures/reordered.mp4");
    const LIMITS: Bounds = Bounds::SHIPPED_LOOP;

    fn append(header: &mut Vec<u8>, bytes: &[u8], track: &Track) {
        for sample in &track.samples {
            header.extend_from_slice(&bytes[sample.offset..sample.offset + sample.len]);
        }
        let atoms = children(header).unwrap();
        assert_eq!(atoms.len(), 3);
        assert_eq!(&atoms[0].kind, b"ftyp");
        assert_eq!(&atoms[1].kind, b"moov");
        assert_eq!(&atoms[2].kind, b"mdat");
    }

    #[test]
    fn avif_loses_its_still_and_keeps_only_the_video_samples() {
        let source = Sequence::read(AVIF, &LIMITS).unwrap().colour;
        let mut bytes = av1(AVIF, &source, CONFIG).unwrap();
        let start = bytes.len();
        append(&mut bytes, AVIF, &source);
        // Reuse the AVIF parser for the regenerated video sample tables.
        // Only this test copy has a picture brand.
        assert_eq!(&bytes[8..12], b"isom");
        bytes[8..12].copy_from_slice(b"avis");
        let output = Sequence::read(&bytes, &LIMITS).unwrap().colour;
        assert_eq!(output.samples[0].offset, start);
        assert_eq!(source.samples.len(), output.samples.len());
        assert_eq!(source.duration_ns(), output.duration_ns());
        for (src, dst) in source.samples.iter().zip(output.samples) {
            assert_eq!(src.len, dst.len);
            assert_eq!(
                &AVIF[src.offset..src.offset + src.len],
                &bytes[dst.offset..dst.offset + dst.len]
            );
        }
    }

    #[test]
    fn reorder_and_configuration_survive_the_single_track_remux() {
        let source = Hevc::read(HEVC, &LIMITS).unwrap();
        let mut bytes = hevc(HEVC, &source).unwrap();
        append(&mut bytes, HEVC, &source.track);
        let output = Hevc::read(&bytes, &LIMITS).unwrap();
        assert_eq!(output.configuration, source.configuration);
        assert_eq!(output.parameter_sets, source.parameter_sets);
        assert_eq!(output.presentation, [0, 4, 2, 1, 3, 7, 6, 5]);
        assert_eq!(source.track.duration_ns(), output.track.duration_ns());
    }

    #[test]
    fn reject_ambiguous_offsets_timing_configurations_and_orders() {
        let mut track = Sequence::read(AVIF, &LIMITS).unwrap().colour;
        assert!(av1(AVIF, &track, &CONFIG[..3]).is_err());
        assert!(av1(AVIF, &track, &[0x81, 0, 0x4c, 0]).is_err());
        let first = track.samples[0];
        track.samples[0].duration_ticks = u64::MAX;
        assert!(av1(AVIF, &track, CONFIG).is_err());
        track.samples[0] = first;
        track.samples[1].offset = first.offset;
        assert!(av1(AVIF, &track, CONFIG).is_err());
        track.samples[1].offset = usize::MAX;
        assert!(av1(AVIF, &track, CONFIG).is_err());
        let mut movie = Hevc::read(HEVC, &LIMITS).unwrap();
        movie.presentation[1] = 0;
        assert!(hevc(HEVC, &movie).is_err());
        movie.presentation[1] = usize::MAX;
        assert!(hevc(HEVC, &movie).is_err());
    }
}
