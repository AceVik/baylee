//! The streams in `samples/` are 24 pictures of a test pattern, 128 by 96,
//! from libsvtav1, x265 and x264 with a key picture every twelve and, for the
//! last two, pictures decoded out of order.

use super::*;
use crate::stream::{Codec, obu};

const AV1: &[u8] = include_bytes!("samples/b.obu");
const H265: &[u8] = include_bytes!("samples/b.h265");
const H264: &[u8] = include_bytes!("samples/b.h264");

/// The stream cut before each mark that starts a picture.
fn cut<'a>(stream: &'a [u8], mark: &[u8]) -> Vec<&'a [u8]> {
    let mut starts: Vec<usize> = stream
        .windows(mark.len())
        .enumerate()
        .filter_map(|(at, w)| (w == mark).then_some(at))
        .collect();
    starts.push(stream.len());
    starts.windows(2).map(|w| &stream[w[0]..w[1]]).collect()
}

/// The same for OBUs, where only reading them all finds the marks.
fn units(stream: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new();
    let mut rest = stream;
    loop {
        let at = stream.len() - rest.len();
        match obu(&mut rest).unwrap() {
            Some((2, _)) => starts.push(at),
            Some(_) => (),
            None => {
                starts.push(at);
                return starts.windows(2).map(|w| &stream[w[0]..w[1]]).collect();
            }
        }
    }
}

/// The pictures of a stream as a file keeps them, and its headers.
fn kept(codec: Codec) -> (Setup, Vec<Vec<u8>>) {
    let coded = match codec {
        Codec::Av1 => units(AV1),
        Codec::H265 => cut(H265, &[0, 0, 1, 0x46, 1]),
        Codec::H264 => cut(H264, &[0, 0, 1, 9]),
    };
    let setup = Setup::find(codec, coded[0]).unwrap();
    let pictures = coded
        .iter()
        .map(|picture| setup.picture(picture).unwrap().0)
        .collect();
    (setup, pictures)
}

/// When each picture of a stream is shown, in the order they are decoded.
fn times(codec: Codec) -> Vec<u32> {
    let order: Vec<u32> = match codec {
        Codec::Av1 => (0..24).collect(),
        Codec::H265 => vec![
            0, 3, 2, 1, 7, 5, 4, 6, 11, 9, 8, 10, 12, 16, 14, 13, 15, 20, 18, 17, 19, 23, 22, 21,
        ],
        Codec::H264 => vec![
            0, 4, 2, 1, 3, 5, 9, 7, 6, 8, 11, 10, 12, 16, 14, 13, 15, 20, 18, 17, 19, 23, 21, 22,
        ],
    };
    order.iter().map(|at| at * 1000 / 30).collect()
}

pub(crate) fn with_movie<T>(codec: Codec, sound: bool, then: impl FnOnce(Movie<'_>) -> T) -> T {
    let (setup, pictures) = kept(codec);
    let packet: Vec<u8> = std::iter::once(0xF8)
        .chain((0..60).map(|i| i * 3))
        .collect();
    let packets = if codec == Codec::Av1 { 40 } else { 38 };
    let shown = times(codec);
    then(Movie {
        video: Video {
            setup,
            pictures: shown
                .into_iter()
                .zip(&pictures)
                .map(|(ms, coded)| Picture { ms, coded })
                .collect(),
            cut: (0, 0),
        },
        sound: sound.then(|| Sound {
            channels: 1,
            skip: if codec == Codec::Av1 { 312 } else { 1024 },
            packets: vec![&packet; packets],
        }),
        ms: 800,
    })
}

/// One of them without sound, as a file on the disk.
pub(crate) fn written(codec: Codec) -> std::path::PathBuf {
    let name = format!("baylee-video-{}-{codec:?}.mp4", std::process::id());
    let path = std::env::temp_dir().join(name);
    with_movie(codec, false, |movie| {
        std::fs::write(&path, movie.write().unwrap()).unwrap();
    });
    path
}

const EVERY: [Codec; 3] = [Codec::Av1, Codec::H265, Codec::H264];

#[test]
fn a_file_comes_back_as_it_was_written() {
    for codec in EVERY {
        for sound in [true, false] {
            with_movie(codec, sound, |movie| {
                let file = movie.write().unwrap();
                // Not `assert_eq`: a movie in words is long.
                assert!(
                    Movie::read(&file, file.len()).unwrap() == movie,
                    "{codec:?}"
                );
                assert_eq!(movie.size(), Ok((128, 96)));
                assert!(Movie::read(&file, file.len() - 1).is_err_and(|e| e == Error::Limit));
                if let Some(out) = std::env::var_os("BAYLEE_VIDEO_OUT") {
                    let name = format!("{codec:?}-{sound}.bin");
                    std::fs::write(std::path::Path::new(&out).join(name), &file).unwrap();
                }
            });
        }
    }
}

#[test]
fn a_changed_or_shorter_file_is_refused() {
    for codec in EVERY {
        with_movie(codec, true, |movie| {
            let file = movie.write().unwrap();
            assert!(Movie::read(&file, file.len()).is_ok());
            for len in 0..file.len() {
                assert!(
                    Movie::read(&file[..len], file.len()).is_err(),
                    "{codec:?} {len}"
                );
            }
            let mut longer = file.clone();
            longer.push(0);
            assert!(Movie::read(&longer, longer.len()).is_err());
            // Everywhere but in the codecs' own data, which the decoder judges.
            let coded: usize = movie.video.pictures.iter().map(|p| p.coded.len()).sum();
            let heard: usize = movie
                .sound
                .iter()
                .flat_map(|s| &s.packets)
                .map(|p| p.len())
                .sum();
            let mut taken = 0;
            for at in 0..file.len() {
                let mut other = file.clone();
                other[at] ^= 1 << (at % 8);
                if let Ok(read) = Movie::read(&other, other.len()) {
                    assert!(read.write().unwrap() == other);
                    taken += 1;
                }
            }
            assert!(taken <= coded + heard + 200, "{codec:?}: {taken}");
        });
    }
}

#[test]
fn what_an_encoder_adds_is_left_out() {
    let (setup, pictures) = kept(Codec::H265);
    // A remark of the encoder's, behind the first picture.
    let mut first = cut(H265, &[0, 0, 1, 0x46, 1])[0].to_vec();
    first.extend([0, 0, 1, 0x4E, 1, 5, 3, b'm', b'e', b'!', 0x80]);
    let (again, key) = setup.picture(&first).unwrap();
    assert!(key && again == pictures[0]);

    let (setup, pictures) = kept(Codec::Av1);
    let mut first = units(AV1)[0].to_vec();
    first.extend([5 << 3 | 2, 3, 4, 5, 6]);
    assert_eq!(setup.picture(&first).unwrap(), (pictures[0].clone(), true));
    first.extend([8 << 3 | 2, 1, 1]);
    assert!(setup.picture(&first).is_err());
    assert!(setup.check(&first).is_err());
}

/// A decoder would keep the second, which has no time of its own.
#[test]
fn what_is_shown_at_one_time_is_one_picture() {
    for codec in [Codec::Av1, Codec::H265, Codec::H264] {
        let (setup, pictures) = kept(codec);
        for picture in &pictures {
            assert!(setup.check(picture).is_ok());
        }
        // Both are pictures that need others, so it is not a key beside one.
        let two = [&pictures[1][..], &pictures[2]].concat();
        let refused = Err(Error::Foreign("two pictures in one"));
        assert_eq!(setup.check(&two), refused, "{codec:?}");
        if codec == Codec::Av1 {
            assert_eq!(setup.picture(&two).map(|_| true), refused);
        }
    }
}

#[test]
fn a_movie_outside_the_limits_is_not_written() {
    let refused = |codec, change: fn(&mut Movie<'_>)| {
        with_movie(codec, true, |mut movie| {
            change(&mut movie);
            assert!(movie.write().is_err());
        });
    };
    for codec in EVERY {
        refused(codec, |m| m.ms = MOST_MS + 1);
        refused(codec, |m| m.ms = 400);
        refused(codec, |m| m.video.pictures.clear());
        refused(codec, |m| {
            m.video.pictures.remove(0);
        });
        refused(codec, |m| m.video.pictures[3].ms = 0);
        refused(codec, |m| m.sound.as_mut().unwrap().channels = 3);
        refused(codec, |m| m.sound.as_mut().unwrap().packets.clear());
        refused(codec, |m| {
            let sound = m.sound.as_mut().unwrap();
            sound.packets = vec![sound.packets[0]; 50];
        });
        refused(codec, |m| {
            let pictures = m.video.pictures.clone();
            for turn in 1..4 {
                m.video.pictures.extend(pictures.iter().map(|p| Picture {
                    ms: p.ms + turn * 7,
                    ..*p
                }));
            }
        });
    }
    // AV1's pictures come in the order they are shown.
    refused(Codec::Av1, |m| m.video.pictures.swap(1, 2));
}

#[test]
fn only_av1_has_something_cut_off_and_less_than_a_block() {
    for codec in EVERY {
        with_movie(codec, false, |mut movie| {
            for cut in [(2, 0), (0, 14), (62, 14)] {
                movie.video.cut = cut;
                if codec == Codec::Av1 {
                    let file = movie.write().unwrap();
                    let same = Movie::read(&file, file.len()).unwrap() == movie;
                    assert!(same, "{cut:?}");
                    assert_eq!(movie.size(), Ok((128 - cut.0, 96 - cut.1)));
                } else {
                    assert_eq!(movie.write(), Err(Error::Foreign("cut")));
                }
            }
            for cut in [(64, 0), (0, 16), (200, 0)] {
                movie.video.cut = cut;
                assert_eq!(movie.write(), Err(Error::Foreign("cut")));
            }
        });
    }
}
