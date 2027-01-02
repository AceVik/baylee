use super::*;
use crate::{Codec, Movie};

/// Streams with what encoders rarely use: weights, pictures in both
/// directions, several pieces and, in AV1, pictures that are not shown at once.
/// Each picture stands behind its length. And a call of a Mac.
const TOOLS: [(Codec, &[u8]); 2] = [
    (Codec::Av1, include_bytes!("../../../tests/files/tools.av1")),
    (
        Codec::H265,
        include_bytes!("../../../tests/files/tools.h265"),
    ),
];
const CALL: &[u8] = include_bytes!("../../../tests/files/call.h265");

/// A stream's headers and pictures as a file keeps them. Before each length
/// stand `skip` bytes.
fn read(codec: Codec, mut file: &[u8], skip: usize) -> (Setup, Vec<Vec<u8>>) {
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
pub(in crate::decode) fn tools(codec: Codec) -> (Setup, Vec<(u32, Vec<u8>)>) {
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

fn digest(digest: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(digest, |all, byte| {
        (all ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// The numbers are of the structures as they were when each of their fields,
/// found by the layout of Windows' own header, was what NVIDIA's reader of the
/// same streams says.
#[test]
fn a_card_is_told_what_others_read_as_well() {
    let [(_, av1), (_, h265)] = TOOLS;
    for (codec, file, skip, made, shown, told) in [
        (Codec::Av1, av1, 0, 38, 36, 0x9957_B5E2_E3A9_2D78),
        (Codec::H265, h265, 0, 18, 18, 0xC40E_86ED_C70F_F2A8),
        (Codec::H265, CALL, 4, 46, 46, 0x094C_14B6_2FDE_9A98),
    ] {
        let (setup, pictures) = read(codec, file, skip);
        let mut stream = Stream::new(&setup).unwrap();
        // Whole blocks, and what a player sees.
        let (size, seen) = (stream.size(), setup.shape().unwrap().size);
        assert!(size.0.is_multiple_of(8) && size.1.is_multiple_of(8));
        assert!(size >= seen && seen.0 >= 256 && seen.1 >= 144);
        let (mut works, mut shows, mut all) = (0, 0, 0xCBF2_9CE4_8422_2325);
        for picture in &pictures {
            for job in stream.next(picture).unwrap() {
                match job {
                    Job::Make(work) => {
                        works += 1;
                        all = digest(all, &work.about);
                        all = digest(all, work.weights.as_deref().unwrap_or_default());
                        all = digest(all, &work.pieces);
                    }
                    Job::Show(_) => shows += 1,
                }
            }
        }
        assert_eq!((works, shows), (made, shown), "{codec:?}");
        assert_eq!(all, told, "{codec:?} {all:#x}");
    }
}

/// A place where nothing lies that is still needed, and pieces that are there.
fn fits(codec: Codec, work: &Work) {
    assert!(work.place < PLACES);
    let (size, piece, places) = if codec == Codec::Av1 {
        // RefFrameMapTextureIndex
        (912, 16, 540..548)
    } else {
        // RefPicList
        (232, 10, 124..139)
    };
    assert_eq!(work.about.len(), size);
    for place in &work.about[places] {
        let (place, none) = (place & 127, *place == 255);
        assert!(none || place < PLACES && place != work.place);
    }
    assert!(work.coded.len().is_multiple_of(128) && !work.pieces.is_empty());
    for piece in work.pieces.chunks(piece) {
        let [at, len] = [0, 4].map(|at| {
            u32::from_le_bytes([piece[at], piece[at + 1], piece[at + 2], piece[at + 3]]) as usize
        });
        assert!(at + len <= work.coded.len() && len > 0);
    }
}

/// Whatever somebody sends: every bit of what is read, turned around.
#[test]
fn a_damaged_stream_asks_for_nothing_that_is_not_there() {
    for (codec, file) in TOOLS {
        let (setup, pictures) = read(codec, file, 0);
        let sets = match &setup {
            Setup::Av1(header) => 8 * header.len(),
            Setup::H265(sets) => sets.iter().map(|set| 8 * set.len()).sum(),
            Setup::H264(_) => 0,
        };
        let mut read = 0;
        for bit in 0..sets {
            let mut setup = setup.clone();
            let mut at = bit / 8;
            match &mut setup {
                Setup::Av1(header) => header[at] ^= 1 << (bit % 8),
                Setup::H265(sets) => {
                    let of = sets.iter_mut().find(|set| {
                        let here = at < set.len();
                        at -= if here { 0 } else { set.len() };
                        here
                    });
                    of.unwrap()[at] ^= 1 << (bit % 8);
                }
                Setup::H264(_) => {}
            }
            let Ok(mut stream) = Stream::new(&setup) else {
                continue;
            };
            read += 1;
            for picture in &pictures {
                follow(codec, &mut stream, picture);
            }
        }
        assert!(read > sets / 8, "{codec:?} {read} of {sets}");
        for bad in 0..pictures.len() {
            let wide = pictures[bad].len().min(96);
            for bit in 0..8 * wide {
                let mut stream = Stream::new(&setup).unwrap();
                // What was good before it is there, and what comes after it
                // meets what it left.
                for (at, picture) in pictures.iter().enumerate().take(bad + 3) {
                    if at == bad {
                        let mut picture = picture.clone();
                        picture[bit / 8] ^= 1 << (bit % 8);
                        follow(codec, &mut stream, &picture);
                    } else {
                        follow(codec, &mut stream, picture);
                    }
                }
            }
            let mut stream = Stream::new(&setup).unwrap();
            for len in 0..wide {
                follow(codec, &mut stream, &pictures[bad][..len]);
            }
        }
    }
}

fn follow(codec: Codec, stream: &mut Stream, picture: &[u8]) {
    for job in stream.next(picture).unwrap_or_default() {
        match job {
            Job::Make(work) => fits(codec, &work),
            Job::Show(place) => assert!(place < PLACES),
        }
    }
}

/// After a loss a call goes on from an older picture, and who asks for one
/// that is gone gets nothing.
#[test]
fn what_is_not_there_is_not_shown() {
    let (setup, pictures) = read(Codec::H265, CALL, 4);
    let mut stream = Stream::new(&setup).unwrap();
    assert!(stream.next(&pictures[1]).is_err());
    assert!(stream.next(&pictures[0]).is_ok());
    // The next one goes on from the one that is missing now.
    assert!(stream.next(&pictures[2]).is_err());
    stream.reset();
    assert!(stream.next(&pictures[1]).is_err());
    let (setup, pictures) = read(Codec::Av1, TOOLS[0].1, 0);
    let mut stream = Stream::new(&setup).unwrap();
    assert!(stream.next(&pictures[1]).is_err());
    assert!(stream.next(&pictures[0]).is_ok());
    assert!(stream.next(&pictures[1]).is_ok());
    stream.reset();
    assert!(stream.next(&pictures[1]).is_err());
}

/// The colours are written behind almost everything else, so this also says
/// that all before them was read as it is meant.
#[test]
fn the_headers_say_what_their_colours_mean() {
    let told = |light, matrix, full| Told {
        light,
        matrix,
        full,
    };
    for (file, says) in [
        // What these leave out only the file says.
        (&include_bytes!("../../../tests/files/h264.mp4")[..], None),
        (
            include_bytes!("../../../tests/files/h265.mp4"),
            Some(told(2, 1, false)),
        ),
        (
            include_bytes!("../../../tests/files/av1.webm"),
            Some(told(2, 2, false)),
        ),
    ] {
        let setup = Movie::read(file, 1 << 20).unwrap().video.setup;
        assert_eq!(setup.told(), says, "{:?}", setup.codec());
    }
    let small = [
        0x0A, 0x0E, 0x02, 0x00, 0x00, 0x05, 0x61, 0xE7, 0xF6, 0x63, 0x57, 0xCC, 0x81, 0x01, 0x00,
        0x82,
    ];
    let setup = Setup::find(Codec::Av1, &small).unwrap();
    assert_eq!(setup.told(), Some(told(2, 1, false)));
    // A telephone's with more light than a screen has, and an old camera's.
    let light = [
        0x00, 0x00, 0x00, 0x01, 0x40, 0x01, 0x0C, 0x01, 0xFF, 0xFF, 0x02, 0x20, 0x00, 0x00, 0x03,
        0x00, 0x90, 0x00, 0x00, 0x03, 0x00, 0x00, 0x03, 0x00, 0x3F, 0x95, 0x98, 0x09, 0x00, 0x00,
        0x00, 0x01, 0x42, 0x01, 0x01, 0x02, 0x20, 0x00, 0x00, 0x03, 0x00, 0x90, 0x00, 0x00, 0x03,
        0x00, 0x00, 0x03, 0x00, 0x3F, 0xA0, 0x05, 0x02, 0x01, 0x69, 0x36, 0x59, 0x59, 0xA4, 0x93,
        0x2B, 0xC0, 0x5A, 0x84, 0x89, 0x04, 0x82, 0x00, 0x00, 0x03, 0x00, 0x02, 0x00, 0x00, 0x03,
        0x00, 0x3C, 0x10, 0x00, 0x00, 0x00, 0x01, 0x44, 0x01, 0xC1, 0x72, 0xB4, 0x62, 0x40,
    ];
    let setup = Setup::find(Codec::H265, &light).unwrap();
    assert_eq!(setup.told(), Some(told(18, 9, false)));
    let old = [
        0x00, 0x00, 0x00, 0x01, 0x67, 0x64, 0x00, 0x0D, 0xAC, 0xB2, 0x02, 0x83, 0x3F, 0x3E, 0x02,
        0xDC, 0x08, 0x08, 0x19, 0x00, 0x00, 0x03, 0x00, 0x01, 0x00, 0x00, 0x03, 0x00, 0x3C, 0x0F,
        0x14, 0x2A, 0x48, 0x00, 0x00, 0x00, 0x01, 0x68, 0xEB, 0xC1, 0xB2, 0xC8, 0xB0,
    ];
    let setup = Setup::find(Codec::H264, &old).unwrap();
    assert_eq!(setup.told(), Some(told(2, 6, true)));
}
