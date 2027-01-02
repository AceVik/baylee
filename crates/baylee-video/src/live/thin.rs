//! Takes out of a coded picture what says nothing.
//!
//! An encoder that is to spend the same each second fills up a picture that
//! needs less, AMD's to several times its weight. Nobody misses that, and
//! whoever sends the picture would count it or even send it.
#![forbid(unsafe_code)]

use crate::{Codec, stream};

/// Leaves only what the other side needs. What is not understood stays.
pub fn thin(codec: Codec, coded: &mut Vec<u8>) {
    let (mut from, mut to) = (0, 0);
    while from < coded.len() {
        let (len, idle) = match codec {
            Codec::Av1 => piece(&coded[from..]),
            _ => unit(codec, &coded[from..]),
        };
        if !idle {
            coded.copy_within(from..from + len, to);
            to += len;
        }
        from += len;
    }
    coded.truncate(to);
}

/// How long the next OBU is, and whether it only fills up or divides.
fn piece(rest: &[u8]) -> (usize, bool) {
    let mut after = rest;
    match stream::obu(&mut after) {
        Ok(Some((kind, _))) => {
            let idle = matches!(kind, stream::DELIMITER | stream::PADDING);
            (rest.len() - after.len(), idle)
        }
        _ => (rest.len(), false),
    }
}

/// The same of the next unit with its start code. The zeros before the code
/// after it belong to that one.
fn unit(codec: Codec, rest: &[u8]) -> (usize, bool) {
    let Some(start) = stream::find_code(rest).map(|at| at + 3) else {
        return (rest.len(), false);
    };
    let body = &rest[start..];
    let len = stream::find_code(body).map_or(body.len(), |end| {
        let zeros = body[..end].iter().rev().take_while(|byte| **byte == 0);
        end - zeros.count()
    });
    let idle = body[..len].first().is_some_and(|first| match codec {
        Codec::H264 => matches!(first & 31, 9 | 12),
        _ => matches!(first >> 1 & 63, 35 | 38),
    });
    (start + len, idle)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parts of a picture, each with whether the other side needs it.
    fn thinned(codec: Codec, parts: &[(&[u8], bool)]) {
        let all: Vec<u8> = parts.iter().flat_map(|(part, _)| part.to_vec()).collect();
        let needed = parts.iter().filter(|(_, needed)| *needed);
        let needed: Vec<u8> = needed.flat_map(|(part, _)| part.to_vec()).collect();
        let mut coded = all;
        thin(codec, &mut coded);
        assert_eq!(coded, needed, "{codec:?}");
        thin(codec, &mut coded);
        assert_eq!(coded, needed, "{codec:?}: twice");
    }

    #[test]
    fn what_fills_up_av1_is_taken_out() {
        // A beginning, headers, a picture, and padding that weighs more.
        let long = [&[15 << 3 | 2, 0xac, 2][..], &[0; 300]].concat();
        let picture: &[u8] = &[6 << 3 | 2, 5, 0x10, 0x7a, 0x0a, 0, 1];
        thinned(
            Codec::Av1,
            &[
                (&[2 << 3 | 2, 0], false),
                (&[1 << 3 | 2, 2, 7, 8], true),
                (picture, true),
                (&long, false),
                (&[5 << 3 | 2, 1, 9], true),
                (&[15 << 3 | 2, 0], false),
            ],
        );
        // What breaks off stays as it is from there on.
        thinned(Codec::Av1, &[(picture, true), (&[15 << 3 | 2, 9, 1], true)]);
    }

    #[test]
    fn what_fills_up_h264_and_h265_is_taken_out() {
        for (codec, [mark, set, slice, filler]) in [
            (Codec::H264, [[9, 0x10], [0x67, 1], [0x65, 3], [12, 0xff]]),
            (Codec::H265, [[70, 1], [66, 1], [38, 1], [76, 1]]),
        ] {
            let of = |code: &[u8], head: [u8; 2], body: &[u8]| [code, &head, body].concat();
            let (long, short) = (&[0, 0, 0, 1][..], &[0, 0, 1][..]);
            let fills = of(short, filler, &[[0xff; 400].as_slice(), &[0x80]].concat());
            thinned(
                codec,
                &[
                    (&of(long, mark, &[0x80]), false),
                    (&of(long, set, &[4, 5]), true),
                    // A filler's name inside of another unit is not one.
                    (&of(short, slice, &[filler[0], 0, 0, 3, 1, 9]), true),
                    (&fills, false),
                    (&of(long, slice, &[6, 7, 8]), true),
                    (&fills, false),
                ],
            );
            thinned(codec, &[(&[filler[0], 0xff, 0xff], true)]);
        }
    }
}
