use super::encode::{Frames, Work, moving, still};
use super::file::{Chroma, Picture, Plan, Samples};
use super::{Film, allowed, real, undither};
use crate::Error;
use std::time::Duration;

const WORK: Work<'_> = Work {
    threads: 2,
    // Too little for anything but the quickest look.
    time: Duration::ZERO,
    limit: 1 << 20,
    told: &|_| true,
};

/// Something with edges, soft places and strong colours, a little further on
/// in each frame.
fn scene(width: u32, height: u32, at: u32) -> Vec<u8> {
    let mut out = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let (u, v) = (x + 3 * at, y + at);
            let soft = (u * 255 / (width + 90)) as u8;
            out.extend_from_slice(&if (u / 16 + v / 16) % 5 == 0 {
                [230, 30, 40, 255]
            } else {
                [soft, 255 - soft, (v * 2 % 256) as u8, 255]
            });
        }
    }
    out
}

fn film<'a>(width: u32, height: u32, frames: u32, ms: u32) -> impl Fn() -> Frames<'a> + Sync {
    move || Box::new((0..frames).map(move |at| Some((scene(width, height, at), ms))))
}

/// All frames, straight RGBA.
fn seen(bytes: &[u8], picture: Picture) -> Vec<Vec<u8>> {
    let count = picture.plan.times.len();
    let mut film = Film::open(bytes.to_vec(), picture, 1).unwrap();
    (0..count)
        .map(|at| {
            let mut out = Vec::new();
            assert_eq!(film.next(&mut out).unwrap(), at);
            out
        })
        .collect()
}

/// The mean difference of a channel.
fn off(a: &[u8], b: &[u8]) -> f64 {
    assert_eq!(a.len(), b.len());
    let sum: usize = a
        .iter()
        .zip(b)
        .map(|(a, b)| usize::from(a.abs_diff(*b)))
        .sum();
    real(sum) / real(a.len())
}

#[test]
fn stills_of_every_shape_come_back_as_they_went() {
    for (width, height) in [
        (1, 1),
        (2, 3),
        (17, 9),
        (64, 64),
        (65, 130),
        (301, 200),
        (900, 70),
    ] {
        let rgba = scene(width, height, 0);
        let made = still(rgba.clone(), width, height, &WORK).unwrap().unwrap();
        let picture = Picture::ours(&made.bytes, (width, height), 1, 0).unwrap();
        assert_eq!(picture.plan, made.plan);
        assert!(!picture.alpha());
        let back = &seen(&made.bytes, picture)[0];
        assert!(
            off(&rgba, back) < 4.,
            "{width}x{height}: {}",
            off(&rgba, back)
        );
    }
}

#[test]
fn colour_drawn_finely_keeps_a_sample_for_each_pixel() {
    let lines: Vec<u8> = (0..128 * 96u32)
        .flat_map(|at| {
            if at % 2 == 0 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            }
        })
        .collect();
    let made = still(lines.clone(), 128, 96, &WORK).unwrap().unwrap();
    assert_eq!(made.plan.chroma, Chroma::Full);
    let picture = Picture::ours(&made.bytes, (128, 96), 1, 0).unwrap();
    assert!(off(&lines, &seen(&made.bytes, picture)[0]) < 6.);
}

#[test]
fn opacity_survives_and_what_is_hidden_does_not() {
    let mut rgba = scene(96, 64, 0);
    for (at, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let x = at % 96;
        if x >= 48 {
            // A colour nobody can see, and nothing like its surroundings.
            *pixel = [0, 255, 0, 0];
        } else if x >= 32 {
            pixel[3] = 128;
        }
    }
    let made = still(rgba.clone(), 96, 64, &WORK).unwrap().unwrap();
    let picture = Picture::ours(&made.bytes, (96, 64), 1, 0).unwrap();
    assert!(picture.alpha());
    let back = &seen(&made.bytes, picture)[0];
    let all = |x: usize| (0..64).map(move |y| (y * 96 + x) * 4);
    for at in all(10).chain(all(25)) {
        assert!(back[at + 3] > 250);
    }
    for at in all(40) {
        assert!(back[at + 3].abs_diff(128) < 8);
    }
    for at in all(60).chain(all(95)) {
        assert!(back[at + 3] < 5);
        assert!(
            back[at..at + 3] != [0, 255, 0],
            "the hidden colour came along"
        );
    }
}

#[test]
fn a_film_keeps_its_frames_its_times_and_its_turns() {
    let made = moving(film(97, 65, 9, 50), 97, 65, 3, &WORK)
        .unwrap()
        .unwrap();
    assert_eq!(made.plan.times, [50; 9]);
    let picture = Picture::ours(&made.bytes, (97, 65), 9, 450).unwrap();
    assert_eq!(picture.plan, made.plan);
    assert_eq!(picture.plan.plays, 3);
    for (at, back) in seen(&made.bytes, picture).iter().enumerate() {
        let meant = scene(97, 65, at as u32);
        assert!(off(&meant, back) < 9., "{at}: {}", off(&meant, back));
    }
}

#[test]
fn a_film_starts_over_after_its_last_frame() {
    let made = moving(film(64, 64, 3, 40), 64, 64, 0, &WORK)
        .unwrap()
        .unwrap();
    let picture = Picture::ours(&made.bytes, (64, 64), 3, 120).unwrap();
    assert_eq!(picture.plan.plays, 0);
    let mut film = Film::open(made.bytes, picture, 1).unwrap();
    let mut first = Vec::new();
    let mut out = Vec::new();
    film.next(&mut first).unwrap();
    for at in [1, 2, 0] {
        assert_eq!(film.next(&mut out).unwrap(), at);
    }
    assert_eq!(out, first);
}

#[test]
fn long_films_are_coded_in_stretches_and_play_through() {
    let made = moving(film(64, 48, 130, 40), 64, 48, 0, &WORK)
        .unwrap()
        .unwrap();
    let picture = Picture::ours(&made.bytes, (64, 48), 130, 5200).unwrap();
    for (at, back) in seen(&made.bytes, picture).iter().enumerate() {
        let meant = scene(64, 48, at as u32);
        assert!(off(&meant, back) < 9., "{at}: {}", off(&meant, back));
    }
}

#[test]
fn a_film_that_can_be_seen_through_says_where() {
    let frames = || -> Frames<'static> {
        Box::new((0..4u32).map(|at| {
            let mut rgba = scene(64, 64, at);
            for pixel in &mut rgba.as_chunks_mut::<4>().0[..at as usize * 64 * 8] {
                pixel[3] = 0;
            }
            Some((rgba, 100))
        }))
    };
    let made = moving(frames, 64, 64, 0, &WORK).unwrap().unwrap();
    let picture = Picture::ours(&made.bytes, (64, 64), 4, 400).unwrap();
    assert!(picture.alpha());
    for (at, back) in seen(&made.bytes, picture).iter().enumerate() {
        let edge = at * 64 * 8;
        let level = |row: usize| back[(row * 64 + 30) * 4 + 3];
        assert!(level(63) > 250);
        if edge > 0 {
            assert!(level(0) < 5, "{at}");
        }
    }
}

#[test]
fn a_source_may_run_faster_than_thirty_frames_in_a_second() {
    // A hundred in a second, and the time stays the same.
    let made = moving(film(32, 32, 40, 10), 32, 32, 0, &WORK)
        .unwrap()
        .unwrap();
    assert_eq!(made.plan.ms(), 400);
    // What is left over at the end goes to the last one.
    assert_eq!(made.plan.times, [[30; 12].as_slice(), &[40]].concat());
}

#[test]
fn a_source_that_breaks_off_or_runs_on_makes_no_picture() {
    let broken = || -> Frames<'static> {
        Box::new((0..3u32).map(|at| (at < 2).then(|| (scene(32, 32, at), 40))))
    };
    assert!(moving(broken, 32, 32, 0, &WORK).is_err());
    assert!(moving(film(32, 32, 7, 10_000), 32, 32, 0, &WORK).is_err());
    assert!(moving(film(32, 32, 1, 40), 32, 32, 0, &WORK).is_err());
    assert!(moving(film(16, 32, 4, 40), 32, 32, 0, &WORK).is_err());
}

#[test]
fn a_film_says_how_far_it_is_and_stops_when_nobody_wants_it() {
    let heard = std::sync::Mutex::new(Vec::new());
    let told = |share| {
        heard.lock().unwrap().push(share);
        true
    };
    moving(
        film(32, 32, 8, 40),
        32,
        32,
        0,
        &Work {
            told: &told,
            ..WORK
        },
    )
    .unwrap();
    assert_eq!(*heard.lock().unwrap(), [12, 25, 37, 50, 62, 75, 87, 100]);
    let tired = |share| share < 30;
    assert!(
        moving(
            film(32, 32, 8, 40),
            32,
            32,
            0,
            &Work {
                told: &tired,
                ..WORK
            }
        )
        .is_err()
    );
}

#[test]
fn a_limit_is_kept_or_the_picture_refused() {
    let noise: Vec<u8> = (0..256 * 256u32)
        .flat_map(|at| {
            let n = at
                .wrapping_mul(2_654_435_761)
                .rotate_left(11)
                .wrapping_mul(2_246_822_519);
            [(n >> 24) as u8, (n >> 16) as u8, (n >> 8) as u8, 255]
        })
        .collect();
    let free = still(noise.clone(), 256, 256, &WORK).unwrap().unwrap();
    let limit = free.bytes.len() / 2;
    let tight = still(noise.clone(), 256, 256, &Work { limit, ..WORK })
        .unwrap()
        .unwrap();
    assert!(tight.bytes.len() <= limit);
    assert!(tight.steps.1 > free.steps.1);
    assert!(
        still(noise, 256, 256, &Work { limit: 900, ..WORK })
            .unwrap()
            .is_none()
    );
}

#[test]
fn sizes_that_may_not_be_sent_are_refused() {
    assert!(allowed(4096, 4096, 1, 0) && !allowed(4097, 10, 1, 0) && !allowed(0, 10, 1, 0));
    assert!(!allowed(10, 10, 1, 40) && !allowed(10, 10, 0, 0));
    assert!(allowed(1280, 720, 2, 60) && !allowed(1281, 720, 2, 60));
    assert!(!allowed(10, 10, 2, 59) && !allowed(10, 10, 2001, 60_000));
    assert!(!allowed(10, 10, 5, 60_001));
    assert!(still(vec![0; 16], 3, 2, &WORK).is_err());
}

/// Every single byte of the header is fixed by the frames, and every byte of
/// the samples is either coded or refused: nothing gets a reader to panic.
#[test]
fn no_changed_byte_gets_past_the_header_or_harms_the_decoder() {
    for made in [
        still(scene(40, 24, 0), 40, 24, &WORK).unwrap().unwrap(),
        moving(film(40, 24, 3, 40), 40, 24, 2, &WORK)
            .unwrap()
            .unwrap(),
    ] {
        let frames = made.plan.times.len();
        let ms = made.plan.ms();
        let ours = |bytes: &[u8]| Picture::ours(bytes, (40, 24), frames, ms);
        ours(&made.bytes).unwrap();
        let data = made.bytes.windows(4).position(|w| w == b"mdat").unwrap() + 4;
        for at in 0..made.bytes.len() {
            for flip in [1, 0x80, 0xff] {
                let mut bytes = made.bytes.clone();
                bytes[at] ^= flip;
                let Ok(picture) = ours(&bytes) else { continue };
                // The number of plays is the only thing a header may say
                // freely, and it is part of the plan.
                assert!(at >= data || picture.plan != made.plan, "byte {at} passed");
                let mut film = Film::open(bytes, picture, 1).unwrap();
                let mut out = Vec::new();
                for _ in 0..frames {
                    if film.next(&mut out).is_err() {
                        break;
                    }
                }
            }
        }
        for cut in 0..made.bytes.len() {
            assert!(ours(&made.bytes[..cut]).is_err());
        }
        let mut longer = made.bytes.clone();
        longer.push(0);
        assert!(ours(&longer).is_err());
        for (size, frames, ms) in [
            ((41, 24), frames, ms),
            ((40, 24), frames + 1, ms),
            ((40, 24), frames, ms + 1),
        ] {
            assert!(Picture::ours(&made.bytes, size, frames, ms).is_err());
        }
    }
}

#[test]
fn a_second_sequence_of_another_size_is_refused_by_the_decoder() {
    let small = moving(film(32, 32, 2, 40), 32, 32, 0, &WORK)
        .unwrap()
        .unwrap();
    let large = moving(film(64, 64, 2, 40), 64, 64, 0, &WORK)
        .unwrap()
        .unwrap();
    let samples = |bytes: &[u8]| {
        let picture = Picture::read(bytes).unwrap();
        let mut out = Samples::default();
        for sample in &picture.colour.samples {
            out.push(&bytes[sample.offset..][..sample.len]).unwrap();
        }
        out
    };
    let mut mixed = samples(&small.bytes);
    mixed.extend(&samples(&large.bytes));
    let plan = Plan {
        times: vec![40; 4],
        ..small.plan
    };
    let bytes = plan.write(&mixed, None).unwrap();
    let picture = Picture::ours(&bytes, (32, 32), 4, 160).unwrap();
    let mut film = Film::open(bytes, picture, 1).unwrap();
    let mut out = Vec::new();
    film.next(&mut out).unwrap();
    film.next(&mut out).unwrap();
    assert!(matches!(
        film.next(&mut out),
        Err(Error::Decode(_) | Error::Unsupported(_))
    ));
}

#[test]
fn dither_goes_and_edges_stay() {
    // Two greys taking turns on the left, black against white on the right.
    let mut rgba: Vec<u8> = (0..64 * 32u32)
        .flat_map(|at| {
            let (x, y) = (at % 64, at / 64);
            let level = match x {
                0..32 => 120 + 8 * ((x + y) % 2) as u8,
                32..48 => 0,
                _ => 255,
            };
            [level, level, level, 255]
        })
        .collect();
    undither(&mut rgba, 64, 32);
    let at = |x: usize, y: usize| rgba[(y * 64 + x) * 4];
    assert!(at(10, 10).abs_diff(at(11, 10)) <= 4);
    assert!(at(47, 10) < 4 && at(48, 10) > 251);
}
