//! Streams for the tests, and for whoever measures a machine.

use super::{Job, Stream, av1};
use crate::{Codec, Setup};

/// What encoders rarely use: weights, pictures in both directions, several
/// pieces and, in AV1, pictures that are not shown at once. Each picture
/// stands behind its length.
pub(super) const TOOLS: [(Codec, &[u8]); 2] = [
    (Codec::Av1, include_bytes!("../../../tests/files/tools.av1")),
    (
        Codec::H265,
        include_bytes!("../../../tests/files/tools.h265"),
    ),
];

/// The start of a call as a Mac sends it, without what was lost on the way:
/// three at once, after which it goes on from an older one. Each is a number,
/// a length and a picture. The pattern is that of the encoders' tests.
pub(crate) const CALLS: [(Codec, &[u8]); 2] = [
    (
        Codec::H265,
        include_bytes!("../../../tests/files/call.h265"),
    ),
    (
        Codec::H264,
        include_bytes!("../../../tests/files/call.h264"),
    ),
];

/// A stream's headers and pictures as a file keeps them. Before each length
/// stand `skip` bytes.
pub(super) fn read(codec: Codec, mut file: &[u8], skip: usize) -> (Setup, Vec<Vec<u8>>) {
    let mut all = Vec::new();
    while let Some((len, rest)) = file.get(skip..).and_then(|rest| rest.split_first_chunk()) {
        let (picture, rest) = rest.split_at(u32::from_be_bytes(*len) as usize);
        all.push(picture);
        file = rest;
    }
    let setup = Setup::find(codec, all[0]).unwrap();
    let kept = all.iter().map(|one| setup.picture(one).unwrap().0);
    let kept = kept.collect();
    (setup, kept)
}

/// The same as the pictures of a file, each with when it is shown.
pub(crate) fn tools(codec: Codec) -> (Setup, Vec<(u32, Vec<u8>)>) {
    let (_, file) = TOOLS.into_iter().find(|one| one.0 == codec).unwrap();
    let (setup, pictures) = read(codec, file, 0);
    let mut stream = Stream::new(&setup).unwrap();
    let all = (0..).zip(pictures).map(|(at, picture)| {
        let at = match &stream.next(&picture).unwrap()[0] {
            // CurrPicOrderCntVal
            Job::Make(work) if codec == Codec::H265 => {
                u32::from_le_bytes(work.about[120..124].try_into().unwrap())
            }
            _ => at,
        };
        (at * 33, picture)
    });
    let all = all.collect();
    (setup, all)
}

pub(crate) fn digest(digest: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(digest, |all, byte| {
        (all ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// The number AV1 itself counts quality in, from 0 to 255, of its pictures.
pub(crate) fn qualities(setup: &Setup, pictures: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let Setup::Av1(header) = setup else {
        return Vec::new();
    };
    let Ok(mut stream) = av1::Stream::new(header) else {
        return Vec::new();
    };
    let steps = pictures.iter().map_while(|one| stream.next(&one.1).ok());
    let made = steps.flatten().filter_map(|step| match step {
        av1::Step::Make(picture) => Some(picture.quality.base),
        av1::Step::Show(_) => None,
    });
    made.collect()
}
