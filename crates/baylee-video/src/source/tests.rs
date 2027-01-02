use super::*;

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
