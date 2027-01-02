use super::*;
use crate::{
    Movie, Setup, Video,
    decode::{
        Maker, Reader,
        tests::{apart, everywhere},
    },
    file::Picture,
};

/// A light that wanders over a slope, a little further in every picture.
pub(crate) fn picture(size: Size, at: u32) -> Planes {
    let mut planes = Planes::new(size);
    let wide = size.wide as usize;
    let bright = size.area() as usize;
    for (i, sample) in planes.samples_mut()[..bright].iter_mut().enumerate() {
        let (x, y) = ((i % wide) as u32, (i / wide) as u32);
        let near = x.abs_diff(at * 7 % size.wide) < 20 && y.abs_diff(size.high / 2) < 20;
        let light = if near { 900 } else { 100 + (x + y) % 500 };
        *sample = (light as u16) << 6;
    }
    planes
}

/// What a machine's encoder makes becomes a file of ours and comes back.
///
/// A machine without one proves nothing. `BAYLEE_VIDEO_HARDWARE=av1,h265`
/// says which it has to have, and `BAYLEE_VIDEO_DECODERS=nvidia,vaapi` who has
/// to read what came out.
#[test]
fn what_the_hardware_makes_is_a_file_of_ours() {
    if crate::alone("encode::tests::what_the_hardware_makes_is_a_file_of_ours") {
        return;
    }
    made_and_seen(&[
        (Codec::Av1, "av1"),
        (Codec::H265, "h265"),
        (Codec::H264, "h264"),
    ]);
}

/// The process that reads files has given away its rights before it asks the
/// graphics card, which is no reason to do without it.
#[test]
fn what_is_locked_in_still_has_the_hardware() {
    if crate::alone("encode::tests::what_is_locked_in_still_has_the_hardware") {
        return;
    }
    let locked = crate::apart::locked();
    assert!(locked || !cfg!(any(target_os = "macos", target_os = "linux")));
    made_and_seen(&[(Codec::H265, "h265")]);
}

fn made_and_seen(codecs: &[(Codec, &str)]) {
    let needed = std::env::var("BAYLEE_VIDEO_HARDWARE").unwrap_or_default();
    for &(codec, name) in codecs {
        let config = Config {
            size: Size::new(1280, 720).unwrap(),
            rate: 30,
            aim: Aim::Quality(55),
        };
        let opened = open(codec, config);
        assert!(
            opened.is_ok() || !needed.split(',').any(|n| n == name),
            "{name}: {:?}",
            opened.err()
        );
    }
    for codec in [Codec::Av1, Codec::H265, Codec::H264] {
        // The second has sides that no chip's blocks fit.
        for (wide, high) in [(1280, 720), (602, 1074)] {
            for aim in [Aim::Quality(55), Aim::Bits(2_000_000)] {
                made(codec, Size::new(wide, high).unwrap(), aim);
            }
        }
    }
}

fn made(codec: Codec, size: Size, aim: Aim) {
    let config = Config {
        size,
        rate: 30,
        aim,
    };
    let Ok(mut encoder) = open(codec, config) else {
        return;
    };
    let mut packets = Vec::new();
    for at in 0..40 {
        // A key where one is asked for, and the first is always one.
        let key = at == 0 || at == 25;
        encoder
            .push(&picture(size, at), at * 1000 / 30, key, &mut packets)
            .unwrap();
    }
    encoder.finish(&mut packets).unwrap();
    assert_eq!(packets.len(), 40, "{codec:?} {size:?}");
    let setup = Setup::find(codec, &packets[0].coded).unwrap();
    let kept: Vec<_> = packets
        .iter()
        .map(|p| (p.ms, setup.picture(&p.coded).unwrap()))
        .collect();
    let keys: Vec<u32> = kept.iter().filter(|k| k.1.1).map(|k| k.0).collect();
    // A chip that is busy elsewhere may begin anew in between.
    assert!(
        keys[0] == 0 && keys.contains(&833),
        "{codec:?} {size:?}: {keys:?}"
    );
    let coded = setup.shape().unwrap().size;
    let movie = Movie {
        video: Video {
            setup,
            pictures: kept
                .iter()
                .map(|(ms, (coded, _))| Picture { ms: *ms, coded })
                .collect(),
            cut: (coded.0 - size.wide, coded.1 - size.high),
        },
        sound: None,
        ms: 1334,
    };
    let file = movie.write().unwrap();
    let read = Movie::read(&file, file.len()).unwrap();
    assert!(read == movie, "{codec:?} {size:?}");
    assert_eq!(read.size(), Ok((size.wide, size.high)));
    for maker in Maker::ALL {
        seen(&read, *maker, codec, size);
    }
}

/// Whoever reads the file sees what went in, each picture when it was shown.
fn seen(movie: &Movie<'_>, maker: Maker, codec: Codec, size: Size) {
    let name = format!("{codec:?} {size:?} {maker:?}");
    let mut reader = match Reader::open_by(movie, std::slice::from_ref(&maker)) {
        Ok(reader) => reader,
        Err(refused) => {
            let demanded = std::env::var("BAYLEE_VIDEO_DECODERS").unwrap_or_default();
            let maker_name = format!("{maker:?}").to_lowercase();
            let due = everywhere(maker, codec) || demanded.split(',').any(|n| n == maker_name);
            assert!(!due, "{name}: {refused}");
            return;
        }
    };
    let bright = size.area() as usize;
    let source = |at: u32| -> Vec<u8> {
        let mut planes = picture(size, at);
        let samples = planes.samples_mut()[..bright].iter();
        samples.map(|sample| (sample >> 8) as u8).collect()
    };
    let to = (size.wide, size.high);
    let mut out = vec![0; crate::view::bytes(to)];
    for at in 0..40 {
        let told = reader.next(to, &mut out).unwrap();
        assert_eq!(told, Some(at * 1000 / 30), "{name}");
        // The light alone is 1,600 of them, and where it was is no light.
        if at % 13 == 0 {
            let (off, other) = (
                apart(&out[..bright], &source(at)),
                apart(&out[..bright], &source(at + 1)),
            );
            assert!(off < 2. && off < other, "{name} {at}: {off} {other}");
            let grey = out[bright..].iter().filter(|c| c.abs_diff(128) > 2).count();
            assert!(grey < bright / 100, "{name} {at}: {grey} not grey");
        }
    }
    assert_eq!(reader.next(to, &mut out).unwrap(), None, "{name}");
    // The second start, and what comes right before it.
    for at in [25, 24, 39] {
        reader.seek(at * 1000 / 30).unwrap();
        let told = reader.next(to, &mut out).unwrap();
        assert_eq!(told, Some(at * 1000 / 30), "{name}");
        let off = apart(&out[..bright], &source(at));
        assert!(off < 2., "{name} {at}: {off}");
    }
}
