use super::*;
use crate::decode::{Maker, tests::demanded};

fn look(wide: u32, high: u32, rate: f32) -> Look {
    Look {
        size: (wide, high),
        ms: 1000,
        rate,
        channels: 2,
    }
}

#[test]
fn a_form_is_kept_and_nothing_grows() {
    let fits = |wide, high, short| look(wide, high, 30.).fit(short).map(|s| (s.wide, s.high));
    assert_eq!(fits(3840, 2160, 2160), Some((3840, 2160)));
    assert_eq!(fits(2160, 3840, 1080), Some((1080, 1920)));
    assert_eq!(fits(7680, 4320, 4000), Some((3840, 2160)));
    assert_eq!(fits(4096, 1716, 2160), Some((3840, 1608)));
    assert_eq!(fits(1279, 719, 2160), Some((1280, 720)));
    assert_eq!(fits(640, 480, 1080), Some((640, 480)));
    assert_eq!(fits(8000, 20, 1080), None);
    assert_eq!(fits(0, 1080, 1080), None);
}

#[test]
fn quick_videos_lose_every_second_picture() {
    for (rate, left) in [
        (24., 24.),
        (29.97, 29.97),
        (30.2, 30.2),
        (50., 25.),
        (59.94, 29.97),
        (120., 30.),
    ] {
        assert!((look(2, 2, rate).rate() - left).abs() < 0.01, "{rate}");
    }
}

#[test]
fn only_files_with_pictures_inside_are_opened() {
    assert_eq!(Kind::find(b"\0\0\0\x20ftypqt  "), Some(Kind::Mp4));
    assert_eq!(Kind::find(b"\x1A\x45\xDF\xA3\x01"), Some(Kind::Matroska));
    assert_eq!(Kind::find(b"RIFF\0\0\0\0AVI LIST"), Some(Kind::Avi));
    for none in [
        &b"#EXTM3U\nhttp://"[..],
        b"ffconcat version 1.0",
        b"RIFF\0\0\0\0WAVEfmt ",
        b"",
        b"abc",
    ] {
        assert_eq!(Kind::find(none), None);
    }
}

/// As a phone writes it: it lies on its side, two pictures are decoded before
/// the first is shown, and the sound begins with a packet that nobody is to
/// hear. In its corners are red, green, blue and white.
#[test]
fn a_chosen_file_stands_upright_and_keeps_its_time() {
    if crate::alone("source::tests::a_chosen_file_stands_upright_and_keeps_its_time") {
        return;
    }
    let Some(clip) = clip("chosen.mp4") else {
        return;
    };
    let look = clip.look();
    assert_eq!((look.size, look.channels), ((720, 1280), 2));
    assert!((look.rate - 30.).abs() < 0.1 && look.ms.abs_diff(1200) < 50);
    for from in [0, 500] {
        let part = Part {
            size: look.fit(360).unwrap(),
            from,
            ms: 600,
        };
        let mut source = clip.read(part).unwrap();
        let mut planes = Planes::new(part.size);
        let (wide, high) = (360, 640);
        let mut times = Vec::new();
        while let Some(ms) = source.picture(&mut planes).unwrap() {
            times.push(ms);
            let samples = planes.samples_mut();
            // Turned to the right, what was below on the left is above.
            for (at, colour) in [
                (high / 4 * wide + wide / 4, [127, 960, 471]),
                (high / 4 * wide + wide * 3 / 4, [250, 409, 960]),
                (high * 3 / 4 * wide + wide / 4, [940, 512, 512]),
                (high * 3 / 4 * wide + wide * 3 / 4, [378, 338, 305]),
            ] {
                let (x, y) = (at % wide, at / wide);
                let pair = wide * high + y / 2 * wide + x / 2 * 2;
                let is = [samples[at], samples[pair], samples[pair + 1]].map(|s| s >> 6);
                let near = is.iter().zip(colour).all(|(is, of)| is.abs_diff(of) < 12);
                assert!(near, "{from} {at}: {is:?} {colour:?}");
            }
        }
        assert_eq!(times.len(), 18, "{times:?}");
        let even = (0..)
            .zip(&times)
            .all(|(at, ms)| ms.abs_diff(at * 100 / 3) <= 1);
        assert!(even, "{times:?}");
        let mut heard = Vec::new();
        while source.sound(&mut heard).unwrap() {}
        assert!(heard.len().abs_diff(600 * 48 * 2) < 480, "{}", heard.len());
        // A tone lasts a tenth of a second, and comes again from 250 ms to
        // 900 ms.
        let due = if from == 0 {
            &[0, 100, 250][..]
        } else {
            &[500, 900]
        };
        turns(&heard, 2, from, due);
    }
}

/// Somebody cut off its first second without coding it again, so that all of
/// it is still there. Each picture is a little brighter than the last.
#[test]
fn what_was_cut_off_is_neither_seen_nor_heard() {
    if crate::alone("source::tests::what_was_cut_off_is_neither_seen_nor_heard") {
        return;
    }
    let Some(clip) = clip("cut.mp4") else {
        return;
    };
    let look = clip.look();
    assert_eq!((look.size, look.channels), ((320, 192), 1));
    assert!(look.ms.abs_diff(800) < 30, "{}", look.ms);
    for from in [0, 300] {
        let (size, ms) = (look.fit(360).unwrap(), 500);
        let mut source = clip.read(Part { size, from, ms }).unwrap();
        let mut planes = Planes::new(size);
        for at in 0..15 {
            let told = source.picture(&mut planes).unwrap();
            assert!(told.is_some_and(|ms| ms.abs_diff(at * 100 / 3) <= 1));
            let light = u32::from(planes.samples_mut()[320 * 96 + 160] >> 6);
            let due = 4 * (40 + 3 * (30 + from * 3 / 100 + at));
            assert!(light.abs_diff(due) < 6, "{from} {at}: {light} {due}");
        }
        assert_eq!(source.picture(&mut planes).unwrap(), None);
        let mut heard = Vec::new();
        while source.sound(&mut heard).unwrap() {}
        let due = if from == 0 { &[100][..] } else { &[300, 500] };
        turns(&heard, 1, from, due);
    }
}

fn clip(name: &str) -> Option<Clip> {
    let files = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/files");
    match Clip::open(&files.join(name)) {
        Ok(clip) => Some(clip),
        // Linux may have no libraries for it, and Windows no media features.
        Err(refused) => {
            let named = |maker: &&Maker| ["System", "Media"].contains(&&*format!("{maker:?}"));
            let system = Maker::ALL.iter().find(named);
            let demanded = system.is_some_and(|maker| demanded(*maker));
            assert!(!cfg!(target_os = "macos") && !demanded, "{refused}");
            println!("{name}: {refused}");
            None
        }
    }
}

/// Whether a tone begins and ends when it is due. One that is there at once
/// began then.
fn turns(heard: &[f32], channels: usize, from: u32, due: &[u32]) {
    let loud = |part: &[f32]| part.iter().any(|sample| sample.abs() > 0.1);
    let mut was = false;
    let mut turns = Vec::new();
    for (at, part) in (0..).zip(heard.chunks(5 * 48 * channels)) {
        if loud(part) != was {
            was = !was;
            turns.push(from + at * 5);
        }
    }
    let near = turns
        .iter()
        .zip(due)
        .all(|(is, due)| is.abs_diff(*due) < 10);
    assert!(near && turns.len() == due.len(), "{turns:?} {due:?}");
}
