//! A single static WebP followed by one optional private RIFF chunk.
//! Locate it without searching compressed bytes or allocating from lengths.

use crate::Bounds;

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

/// Return the exact embedded sequence, if present. An ordinary or malformed
/// carrier leaves the poster in place. The caller still verifies entitlement,
/// content digest, poster geometry and the bounded AVIF sample table.
#[must_use]
pub fn cosmetic_loop(webp: &[u8]) -> Option<&[u8]> {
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
    if still.is_empty() || !tail.starts_with(b"BAV1") {
        return None;
    }
    let (sequence, rest) = chunk(tail)?;
    (rest.is_empty() && sequence.get(4..12)? == b"ftypavis").then_some(sequence)
}

#[cfg(test)]
mod tests {
    use super::*;
    const MOVIE: &[u8] = b"\0\0\0\x10ftypavis\0\0\0\0";

    fn carrier(poster: &[u8], video: &[u8]) -> Vec<u8> {
        let mut bytes = b"RIFF\0\0\0\0WEBP".to_vec();
        for (kind, body) in [(b"VP8 ", poster), (b"BAV1", video)] {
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
