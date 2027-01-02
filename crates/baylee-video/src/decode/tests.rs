//! The same test pattern in all three codecs: whoever decodes it has to come
//! to the same pictures, and AV1 is decoded by this crate on every machine.

use super::*;
use crate::{
    Video,
    file::{Picture, tests::with_movie},
};

const SIZE: (u32, u32) = (128, 96);

fn all(reader: &mut Reader<'_>, to: (u32, u32)) -> Vec<(u32, Vec<u8>)> {
    let mut out = vec![0; bytes(to)];
    std::iter::from_fn(|| {
        let ms = reader.next(to, &mut out).unwrap()?;
        Some((ms, out.clone()))
    })
    .collect()
}

/// How far two pictures are apart, in the mean.
pub(crate) fn apart(a: &[u8], b: &[u8]) -> f64 {
    let sum: u64 = a
        .iter()
        .zip(b)
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    sum as f64 / a.len() as f64
}

/// Whether `BAYLEE_VIDEO_DECODERS`, as `media,card` for instance, says that
/// this machine has it.
pub(crate) fn demanded(maker: Maker) -> bool {
    let name = format!("{maker:?}").to_lowercase();
    std::env::var("BAYLEE_VIDEO_DECODERS").is_ok_and(|all| all.split(',').any(|one| one == name))
}

/// Whether this machine has to have it, for pictures of a size that every card
/// takes.
pub(crate) fn must(maker: Maker, codec: Codec) -> bool {
    let able = match format!("{maker:?}").as_str() {
        "Card" => codec != Codec::H264,
        // The others come from a store.
        "Media" => codec == Codec::H264,
        _ => true,
    };
    everywhere(maker, codec) || able && demanded(maker)
}

/// Whether no machine with this system is without this decoder.
pub(crate) fn everywhere(maker: Maker, codec: Codec) -> bool {
    match format!("{maker:?}").as_str() {
        "Apple" => codec != Codec::Av1,
        "System" => true,
        // Editions of Windows without media features have none.
        "Media" => codec == Codec::H264 && demanded(maker),
        "Own" => codec == Codec::Av1,
        _ => false,
    }
}

/// Every codec that can be decoded here, by each maker that can.
fn each(mut then: impl FnMut(Codec, Maker, &mut Reader<'_>)) {
    for codec in [Codec::Av1, Codec::H265, Codec::H264] {
        for maker in Maker::ALL {
            with_movie(codec, false, |movie| {
                match Reader::open_by(&movie, std::slice::from_ref(maker)) {
                    Ok(mut reader) => then(codec, *maker, &mut reader),
                    // Some chips want larger pictures than these.
                    Err(refused) => {
                        assert!(!everywhere(*maker, codec), "{codec:?} {maker:?}: {refused}");
                    }
                }
            });
        }
    }
}

#[test]
fn every_decoder_comes_to_the_same_pictures() {
    if crate::alone("decode::tests::every_decoder_comes_to_the_same_pictures") {
        return;
    }
    let own = with_movie(Codec::Av1, false, |movie| {
        all(&mut Reader::open_by(&movie, &[Maker::Own]).unwrap(), SIZE)
    });
    assert_eq!(own.len(), 24);
    // The pattern moves: a picture in the wrong place would be seen.
    assert!(apart(&own[0].1, &own[1].1) > 1.);
    each(|codec, maker, reader| {
        let pictures = all(reader, SIZE);
        assert_eq!(pictures.len(), 24, "{codec:?} {maker:?}");
        for (at, ((ms, picture), (due, should))) in pictures.iter().zip(&own).enumerate() {
            assert_eq!(ms, due, "{codec:?} {maker:?} {at}");
            let off = apart(picture, should);
            let other = apart(picture, &own[(at + 1) % 24].1);
            assert!(
                off < 9. && off < other,
                "{codec:?} {maker:?} {at}: {off} {other}"
            );
        }
    });
}

#[test]
fn reading_goes_on_from_anywhere() {
    if crate::alone("decode::tests::reading_goes_on_from_anywhere") {
        return;
    }
    each(|codec, maker, reader| {
        let pictures = all(reader, SIZE);
        let mut out = vec![0; bytes(SIZE)];
        // Before the second start, on it, behind it, back to the first, and
        // between two pictures.
        for at in [10, 12, 15, 5, 23, 0, 13] {
            reader.seek(pictures[at].0 + 20).unwrap();
            for (ms, picture) in &pictures[at..(at + 3).min(24)] {
                let told = reader.next(SIZE, &mut out).unwrap();
                assert_eq!(told, Some(*ms), "{codec:?} {maker:?} {at}");
                assert_eq!(&out, picture, "{codec:?} {maker:?} {at} {ms}");
            }
        }
        reader.seek(0).unwrap();
        assert_eq!(reader.next(SIZE, &mut out).unwrap(), Some(0));
        // Somebody is late.
        reader.skip(pictures[9].0);
        assert_eq!(reader.next(SIZE, &mut out).unwrap(), Some(pictures[9].0));
        assert_eq!(out, pictures[9].1);
        assert_eq!(all(reader, (64, 48)).len(), 14);
        assert_eq!(reader.next(SIZE, &mut out).unwrap(), None);
    });
}

#[test]
fn a_damaged_picture_is_an_error_and_not_the_end() {
    if crate::alone("decode::tests::a_damaged_picture_is_an_error_and_not_the_end") {
        return;
    }
    each(|_, _, reader| {
        let movie = reader.movie;
        let mut damaged = movie.clone();
        // All that is left of the third picture is how it starts.
        let coded: Vec<u8> = damaged.video.pictures[2]
            .coded
            .iter()
            .enumerate()
            .map(|(at, byte)| if at < 12 { *byte } else { byte ^ 0x55 })
            .collect();
        damaged.video.pictures[2].coded = &coded;
        let Ok(mut reader) = Reader::open(&damaged) else {
            return;
        };
        let mut out = vec![0; bytes(SIZE)];
        // However many come out, it ends.
        for _ in 0..25 {
            if !matches!(reader.next(SIZE, &mut out), Ok(Some(_))) {
                return;
            }
        }
        panic!("more pictures than there are");
    });
}

/// The start of a call as a Mac sends it, without what was lost on the way:
/// three at once, after which it goes on from an older one. Each is a number,
/// a length and a picture. The pattern is that of the encoders' tests.
const CALLS: [(Codec, &[u8]); 2] = [
    (Codec::H265, include_bytes!("../../tests/files/call.h265")),
    (Codec::H264, include_bytes!("../../tests/files/call.h264")),
];

#[test]
fn every_picture_of_a_call_comes_before_the_next_one() {
    use crate::{Size, encode::tests::picture, view::show};

    if crate::alone("decode::tests::every_picture_of_a_call_comes_before_the_next_one") {
        return;
    }
    let size = Size::new(448, 256).unwrap();
    let to = (size.wide, size.high);
    for (codec, mut call) in CALLS {
        let mut pictures = Vec::new();
        while let Some((head, rest)) = call.split_first_chunk::<8>() {
            let [at, len] = [0, 4].map(|from| {
                u32::from_be_bytes([head[from], head[from + 1], head[from + 2], head[from + 3]])
            });
            let (coded, rest) = rest.split_at(len as usize);
            pictures.push((at, coded));
            call = rest;
        }
        assert!(pictures.len() > 40 && pictures.windows(2).any(|two| two[1].0 > two[0].0 + 2));
        let setup = Setup::find(codec, pictures[0].1).unwrap();
        for maker in Maker::ALL.iter().filter(|maker| maker.mends(codec)) {
            let shape = setup.shape().unwrap();
            let mut decoder = match maker.open(&setup, shape, Use::Live) {
                Ok(decoder) => decoder,
                Err(refused) => {
                    assert!(!must(*maker, codec), "{codec:?} {maker:?}: {refused}");
                    continue;
                }
            };
            let mut seen = vec![0; bytes(to)];
            for (at, coded) in &pictures {
                let name = format!("{codec:?} {maker:?} {at}");
                let kept = setup.picture(coded).unwrap().0;
                decoder.push(&kept, *at).unwrap();
                let came = decoder.take(*at, &mut |surface| {
                    let size = (to.0 as usize, to.1 as usize);
                    show(&Surface { size, ..*surface }, to, &mut seen);
                });
                assert_eq!(came, Ok(true), "{name}");
                let mut source = picture(size, *at);
                let bright = size.area() as usize;
                let samples = source.samples_mut()[..bright].iter();
                let source: Vec<u8> = samples.map(|sample| (sample >> 8) as u8).collect();
                let off = apart(&seen[..bright], &source);
                assert!(off < 4., "{name}: {off}");
            }
        }
    }
}

/// Decoders are exact: what two of them make of one stream is the same, with
/// every tool the encoders here have.
#[test]
fn what_encoders_rarely_use_is_read_alike() {
    if crate::alone("decode::tests::what_encoders_rarely_use_is_read_alike") {
        return;
    }
    for codec in [Codec::Av1, Codec::H265] {
        let (setup, pictures) = headers::tests::tools(codec);
        let ms = 33 * pictures.len() as u32;
        let movie = Movie {
            video: Video {
                setup,
                pictures: pictures
                    .iter()
                    .map(|(ms, coded)| Picture { ms: *ms, coded })
                    .collect(),
                cut: (0, 0),
            },
            sound: None,
            ms,
        };
        let size = movie.size().unwrap();
        let mut first: Option<(Maker, Vec<_>)> = None;
        for maker in Maker::ALL.iter().rev() {
            let Ok(mut reader) = Reader::open_by(&movie, std::slice::from_ref(maker)) else {
                assert!(!must(*maker, codec), "{codec:?} {maker:?}");
                continue;
            };
            let all = all(&mut reader, size);
            assert_eq!(all.len(), pictures.len(), "{codec:?} {maker:?}");
            println!("{codec:?} {maker:?}: {}", all.len());
            if let Some((other, seen)) = &first {
                for (one, two) in all.iter().zip(seen) {
                    let name = format!("{codec:?} {maker:?} {other:?} {}", one.0);
                    assert!(one == two, "{name}: {}", apart(&one.1, &two.1));
                }
            } else {
                first = Some((*maker, all));
            }
        }
    }
}
