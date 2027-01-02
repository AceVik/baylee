use super::*;
use crate::{Movie, Setup, Video, file::Picture};

/// A light that wanders over a slope, a little further in every picture.
fn picture(size: Size, at: u32) -> Planes {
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
/// says which it has to have.
#[test]
fn what_the_hardware_makes_is_a_file_of_ours() {
    // Cargo names folders for libraries, and then the system's is not loaded.
    const ALONE: &str = "BAYLEE_VIDEO_ALONE";
    if std::env::var_os("LD_LIBRARY_PATH").is_some() && std::env::var_os(ALONE).is_none() {
        let name = "encode::tests::what_the_hardware_makes_is_a_file_of_ours";
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([name, "--exact", "--nocapture"])
            .env_remove("LD_LIBRARY_PATH")
            .env(ALONE, "1")
            .status();
        assert!(status.unwrap().success());
        return;
    }
    let needed = std::env::var("BAYLEE_VIDEO_HARDWARE").unwrap_or_default();
    for (codec, name) in [
        (Codec::Av1, "av1"),
        (Codec::H265, "h265"),
        (Codec::H264, "h264"),
    ] {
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
    assert_eq!(keys, [0, 833], "{codec:?} {size:?}");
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
}
