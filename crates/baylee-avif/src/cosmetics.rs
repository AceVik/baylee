//! A static WebP poster followed by the animation selected for this device.
//! Locate the chunks without searching compressed bytes or trusting lengths.

use crate::{Bounds, Error, Hevc, Sequence};

fn size(bytes: &[u8]) -> Option<usize> {
    u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?)
        .try_into()
        .ok()
}

fn chunk(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let len = size(bytes.get(4..)?)?;
    let data = bytes.get(8..)?;
    let (body, rest) = data.split_at_checked(len)?;
    Some((
        body,
        if len % 2 == 0 {
            rest
        } else {
            rest.strip_prefix(&[0])?
        },
    ))
}

/// The media payload of one poster. A downloaded rendition carries a
/// single video. Local pairs retain support for hardware comparisons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CosmeticTracks<'a> {
    /// An AVIF sequence that can also play on software.
    Avif {
        /// The exact AVIF file without RIFF padding.
        avif: &'a [u8],
        /// Only present on a paired carrier.
        hevc: Option<&'a [u8]>,
    },
    /// A single HEVC MP4. This rendition requires a hardware decoder.
    Hevc(&'a [u8]),
}

/// Return the embedded AVIF if present. A still or HEVC-only rendition
/// never reaches the AV1 software decoder via this helper.
#[must_use]
pub fn cosmetic_loop(webp: &[u8]) -> Option<&[u8]> {
    match cosmetic_tracks(webp)? {
        CosmeticTracks::Avif { avif, .. } => Some(avif),
        CosmeticTracks::Hevc(_) => None,
    }
}

/// Return the exact embedded files, without RIFF padding. The caller still
/// verifies entitlement, content digest, poster geometry and sample tables.
#[must_use]
pub fn cosmetic_tracks(webp: &[u8]) -> Option<CosmeticTracks<'_>> {
    if webp.len() > Bounds::COSMETIC.max_bytes {
        return None;
    }
    let file = webp.strip_prefix(b"RIFF")?;
    let body = file.get(4..)?;
    if size(file)? != body.len() {
        return None;
    }
    let poster = body.strip_prefix(b"WEBP")?;
    if !poster.starts_with(b"VP8 ") && !poster.starts_with(b"VP8L") {
        return None;
    }
    let (still, tail) = chunk(poster)?;
    if still.is_empty() {
        return None;
    }
    let (sequence, rest) = chunk(tail)?;
    if tail.starts_with(b"BHVC") {
        return (rest.is_empty() && sequence.get(4..12)? == b"ftypisom")
            .then_some(CosmeticTracks::Hevc(sequence));
    }
    if !tail.starts_with(b"BAV1") || sequence.get(4..12)? != b"ftypavis" {
        return None;
    }
    let hevc = if rest.is_empty() {
        None
    } else {
        let (hevc, end) = chunk(rest)?;
        if !rest.starts_with(b"BHVC") || !end.is_empty() || hevc.is_empty() {
            return None;
        }
        Some(hevc)
    };
    Some(CosmeticTracks::Avif {
        avif: sequence,
        hevc,
    })
}

pub(crate) fn source(bytes: &[u8]) -> Result<CosmeticTracks<'_>, Error> {
    if bytes.len() > Bounds::COSMETIC.max_bytes {
        return Err(Error::TooLarge(bytes.len()));
    }
    if bytes.starts_with(b"RIFF") {
        cosmetic_tracks(bytes).ok_or(Error::Unsupported("missing cosmetic animation"))
    } else {
        Ok(CosmeticTracks::Avif {
            avif: bytes,
            hevc: None,
        })
    }
}

impl Hevc {
    // The checked HEVC subset has exactly one duration for every picture,
    // including reordered B pictures. Presentation slots use that same clock.
    pub(crate) fn into_sequence(self) -> Sequence {
        Sequence {
            colour: self.track,
            alpha: None,
            repeats: true,
        }
    }
}

/// Inspect the clock and layout of a WebP animation or a bare AVIF without
/// opening a decoder. Sample offsets refer to the embedded movie.
///
/// # Errors
///
/// The selected movie must have a valid table within [`Bounds::COSMETIC`].
pub fn cosmetic_sequence(bytes: &[u8]) -> Result<Sequence, Error> {
    match source(bytes)? {
        CosmeticTracks::Avif { avif, .. } => Sequence::read(avif, &Bounds::COSMETIC),
        CosmeticTracks::Hevc(movie) => {
            Hevc::read(movie, &Bounds::COSMETIC).map(Hevc::into_sequence)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const MOVIE: &[u8] = b"\0\0\0\x10ftypavis\0\0\0\0";

    fn carrier(poster: &[u8], video: &[u8]) -> Vec<u8> {
        envelope(poster, *b"BAV1", video)
    }

    fn envelope(poster: &[u8], codec: [u8; 4], video: &[u8]) -> Vec<u8> {
        let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
        for (kind, body) in [(b"VP8 ", poster), (&codec, video)] {
            bytes.extend_from_slice(kind);
            bytes.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
            bytes.extend_from_slice(body);
            if body.len() % 2 != 0 {
                bytes.push(0);
            }
        }
        let length = u32::try_from(bytes.len() - 8).unwrap();
        bytes[4..8].copy_from_slice(&length.to_le_bytes());
        bytes
    }

    #[test]
    fn either_rendition_alone_supplies_the_clock_without_decoding() {
        let avif = include_bytes!("../tests/fixtures/opaque.avif");
        let webp = carrier(b"xyz", avif);
        assert_eq!(
            cosmetic_sequence(&webp).unwrap(),
            cosmetic_sequence(avif).unwrap()
        );
        let hevc = include_bytes!("../tests/fixtures/reordered.mp4");
        let webp = envelope(b"xyz", *b"BHVC", hevc);
        assert_eq!(cosmetic_tracks(&webp), Some(CosmeticTracks::Hevc(hevc)));
        assert!(cosmetic_loop(&webp).is_none());
        let sequence = cosmetic_sequence(&webp).unwrap();
        assert!(sequence.repeats);
        assert!(sequence.alpha.is_none());
        let track = sequence.colour;
        assert_eq!(
            (track.width, track.height, track.samples.len()),
            (74, 66, 8)
        );
        assert_eq!(track.duration_ns(), 266_666_666);
        assert_eq!(track.sample_at_ns(266_666_667, true), (1, 0));
    }

    #[test]
    fn a_single_hevc_download_refuses_malformed_or_ambiguous_envelopes() {
        let hevc = include_bytes!("../tests/fixtures/reordered.mp4");
        let mut file = envelope(b"abcd", *b"BHVC", hevc);
        for n in 0..file.len() {
            assert!(cosmetic_sequence(&file[..n]).is_err());
        }
        assert!(cosmetic_sequence(&envelope(b"abcd", *b"BHVC", &hevc[..32])).is_err());
        assert!(cosmetic_tracks(&envelope(b"abcd", *b"BHVC", MOVIE)).is_none());
        assert!(cosmetic_tracks(&carrier(b"abcd", hevc)).is_none());
        assert!(cosmetic_sequence(hevc).is_err());
        for second in [file[24..].to_vec(), carrier(b"abcd", MOVIE)[24..].to_vec()] {
            let original = file.len();
            file.extend_from_slice(&second);
            let size = u32::try_from(file.len() - 8).unwrap();
            file[4..8].copy_from_slice(&size.to_le_bytes());
            assert!(cosmetic_tracks(&file).is_none());
            file.truncate(original);
        }
    }

    #[test]
    fn padding_is_outside_the_movie_and_the_poster_is_opaque() {
        for poster in [&b"BAV1"[..], b"abc"] {
            let video = [MOVIE, b"x"].concat();
            let mut file = carrier(poster, &video);
            assert_eq!(cosmetic_loop(&file), Some(video.as_slice()));
            file[15] = b'L';
            assert_eq!(cosmetic_loop(&file), Some(video.as_slice()));
            *file.last_mut().unwrap() = 1;
            assert_eq!(cosmetic_loop(&file), None);
        }
    }

    #[test]
    fn alternatives_are_optional_single_and_strictly_framed() {
        let mut file = carrier(b"abcd", MOVIE);
        assert_eq!(
            cosmetic_tracks(&file),
            Some(CosmeticTracks::Avif {
                avif: MOVIE,
                hevc: None
            })
        );
        let add = |file: &mut Vec<u8>| {
            file.extend_from_slice(b"BHVC\x03\0\0\0abc\0");
            let size = u32::try_from(file.len() - 8).unwrap();
            file[4..8].copy_from_slice(&size.to_le_bytes());
        };
        add(&mut file);
        assert_eq!(
            cosmetic_tracks(&file),
            Some(CosmeticTracks::Avif {
                avif: MOVIE,
                hevc: Some(b"abc")
            })
        );
        assert_eq!(cosmetic_loop(&file), Some(MOVIE));
        for i in [file.len() - 12, file.len() - 8, file.len() - 1] {
            file[i] ^= 0xff;
            assert!(cosmetic_tracks(&file).is_none());
            file[i] ^= 0xff;
        }
        add(&mut file);
        assert!(cosmetic_tracks(&file).is_none());
    }

    #[test]
    fn truncated_or_ambiguous_envelopes_never_play() {
        let file = carrier(b"abcd", MOVIE);
        for n in 0..file.len() {
            assert_eq!(cosmetic_loop(&file[..n]), None);
        }
        for start in [0, 4, 8, 12, 16, 24, 28, 36, 40] {
            let mut broken = file.clone();
            broken[start..start + 4].fill(0xff);
            assert_eq!(cosmetic_loop(&broken), None);
        }
        let mut duplicated = file.clone();
        duplicated.extend_from_slice(&file[24..]);
        let length = u32::try_from(duplicated.len() - 8).unwrap();
        duplicated[4..8].copy_from_slice(&length.to_le_bytes());
        assert_eq!(cosmetic_loop(&duplicated), None);
        assert!(cosmetic_loop(&carrier(b"abcd", &[])).is_none());
        assert!(cosmetic_loop(&carrier(&[], MOVIE)).is_none());
    }
}
