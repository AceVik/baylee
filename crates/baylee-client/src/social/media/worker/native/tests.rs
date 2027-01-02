use super::{
    Reel,
    apart::{self, Apart, Order},
    source, whole,
};
use crate::social::media::pictures::{Cut, small, within};
use baylee_client_core::social::media::{
    Description, Kind, MAX_MOVING_SIDE, MAX_MS, MAX_SIDE, MIN_FRAME_MS, Media, Sealed, api, most,
};
use image::{
    Delay, Frame, ImageEncoder, Rgba, RgbaImage,
    codecs::{gif::GifEncoder, jpeg::JpegEncoder, png::PngEncoder},
};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

const LIMIT: usize = most(Kind::Picture) as usize;

fn scene(width: u32, height: u32, at: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        let soft = (x * 200 / width) as u8;
        if ((x + 4 * at) / 20 + y / 20).is_multiple_of(4) {
            Rgba([220, 60, 30, 255])
        } else {
            Rgba([soft, 90, 200 - soft, 255])
        }
    })
}

fn png(image: &RgbaImage) -> Arc<Vec<u8>> {
    let mut out = Vec::new();
    PngEncoder::new(&mut out)
        .write_image(
            image,
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .unwrap();
    Arc::new(out)
}

fn gif(width: u32, height: u32, frames: u32, ms: u32) -> Arc<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = GifEncoder::new_with_speed(&mut out, 10);
    for at in 0..frames {
        let delay = Delay::from_numer_denom_ms(ms, 1);
        encoder
            .encode_frame(Frame::from_parts(scene(width, height, at), 0, 0, delay))
            .unwrap();
    }
    drop(encoder);
    Arc::new(out)
}

fn all((w, h): (u32, u32)) -> Cut {
    Cut {
        x: 0,
        y: 0,
        w,
        h,
        turns: 0,
    }
}

fn made(file: &Arc<Vec<u8>>, cut: Cut) -> Option<apart::Made> {
    apart::made(file.clone(), cut, LIMIT, &|_| (), || false)
}

/// As it lies with Central: the message's part and the sealed bytes.
fn sent(made: &apart::Made) -> (Media, Arc<Vec<u8>>) {
    let about = Description {
        what: Kind::Picture,
        width: made.size.0,
        height: made.size.1,
        ms: made.ms,
        frames: u32::try_from(made.frames).unwrap(),
        preview: made.preview.clone(),
    };
    assert!(about.valid());
    let sealed = Sealed::new(about, &made.bytes).unwrap();
    let media = sealed
        .stored(api::Stored {
            id: uuid::Uuid::now_v7().into_bytes(),
            expires: 1,
        })
        .unwrap();
    (media, Arc::new(sealed.bytes))
}

fn off(a: &RgbaImage, b: &RgbaImage) -> u64 {
    assert_eq!(a.dimensions(), b.dimensions());
    let sum: u64 = a
        .iter()
        .zip(b.iter())
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    sum / a.len() as u64
}

#[test]
fn the_message_and_the_codec_agree_on_what_may_be_sent() {
    use baylee_avif::picture;
    assert_eq!(
        (MAX_SIDE, MAX_MOVING_SIDE, MAX_MS, MIN_FRAME_MS),
        (
            picture::MAX_SIDE,
            picture::MAX_MOVING_SIDE,
            picture::MAX_MS,
            picture::MIN_FRAME_MS
        )
    );
}

#[test]
fn what_the_codec_makes_of_a_video_may_be_sent() {
    use baylee_client_core::social::media::{MAX_VIDEO, MAX_VIDEO_MS, MIN_VIDEO_SIDE};
    use baylee_video::file;
    assert_eq!(
        (MAX_VIDEO, MIN_VIDEO_SIDE),
        ((file::MOST_SIDE, file::MOST_SHORT_SIDE), file::LEAST_SIDE)
    );
    const { assert!(MAX_VIDEO_MS <= file::MOST_MS) };
    for ms in [1, 40, 999, 1000, 1001, 31_415, MAX_VIDEO_MS] {
        let about = |frames: usize| Description {
            what: Kind::Video,
            width: MAX_VIDEO.0,
            height: MAX_VIDEO.1,
            ms,
            frames: frames as u32,
            preview: vec![0; baylee_video::apart::PREVIEW],
        };
        let most = file::most_pictures(ms);
        assert!(about(most).valid() && !about(most + 1).valid(), "{ms}");
    }
}

#[test]
fn a_picture_goes_out_and_comes_back() {
    let image = scene(300, 200, 0);
    let file = png(&image);
    let (first, moves) = apart::first(Order::Open, file.clone(), || false).unwrap();
    assert!(!moves && first == image);
    let made = made(&file, all((300, 200))).unwrap();
    assert_eq!((made.size, made.frames, made.ms), ((300, 200), 1, 0));
    let (media, cipher) = sent(&made);
    assert!(off(&whole(&media, &cipher).unwrap(), &image) < 4);
    // And small for the line.
    let plain = media.open(cipher.as_slice()).unwrap();
    let order = Order::show(&media.description, 90);
    let (tile, _) = apart::first(order, plain, || false).unwrap();
    assert_eq!(tile.dimensions(), (90, 60));
}

#[test]
fn what_is_cut_away_or_hidden_does_not_go_out() {
    let mut image = scene(200, 120, 0);
    for (x, y, p) in image.enumerate_pixels_mut() {
        if x < 100 {
            *p = Rgba([0, 255, 0, 255]);
        } else if y >= 60 {
            *p = Rgba([0, 255, 0, 0]);
        }
    }
    let cut = Cut {
        x: 100,
        y: 0,
        w: 100,
        h: 120,
        turns: 1,
    };
    let made = made(&png(&image), cut).unwrap();
    assert_eq!(made.size, (120, 100));
    let (media, cipher) = sent(&made);
    let back = whole(&media, &cipher).unwrap();
    assert!(off(&back, &cut.apply(&image)) < 90);
    assert!(
        back.pixels()
            .all(|p| !(p[1] > 200 && p[0] < 60 && p[2] < 60))
    );
}

#[test]
fn a_gif_goes_out_as_a_film_and_plays() {
    let file = gif(160, 90, 12, 50);
    let (first, moves) = apart::first(Order::Open, file.clone(), || false).unwrap();
    assert!(moves);
    assert_eq!(first.dimensions(), (160, 90));
    let made = made(&file, all((160, 90))).unwrap();
    assert_eq!((made.size, made.frames, made.ms), ((160, 90), 12, 600));
    assert!(made.bytes.len() < file.len());
    let (media, cipher) = sent(&made);
    let mut reel = Reel::received(media, cipher, u32::MAX).unwrap();
    // Two passes, in time but without waiting for it.
    let mut now = Duration::ZERO;
    let since = Instant::now();
    for at in 0..24 {
        let (size, rgba) = loop {
            assert!(since.elapsed() < Duration::from_secs(20));
            if let Some(shown) = reel.next(now) {
                break shown;
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        let back = RgbaImage::from_raw(size.0, size.1, rgba).unwrap();
        assert!(off(&back, &scene(160, 90, at % 12)) < 12, "{at}");
        // Its time is not over yet.
        assert!(reel.next(now + Duration::from_millis(49)).is_none());
        now += Duration::from_millis(50);
    }
}

#[test]
fn a_film_that_was_held_up_goes_on_and_does_not_race() {
    let mut reel = Reel::chosen(gif(40, 30, 6, 100)).unwrap();
    let since = Instant::now();
    while reel.next(Duration::ZERO).is_none() {
        assert!(since.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(1));
    }
    std::thread::sleep(Duration::from_millis(100));
    let late = Duration::from_secs(30);
    assert!(reel.next(late).is_some());
    assert!(reel.next(late + Duration::from_millis(99)).is_none());
}

#[test]
fn a_gif_of_one_frame_is_a_still_and_no_time_means_a_tenth_of_a_second() {
    let (_, moves) = apart::first(Order::Open, gif(30, 20, 1, 50), || false).unwrap();
    assert!(!moves);
    let file = gif(30, 20, 3, 0);
    let source::Source::Moving(film) = source::open(&file).unwrap() else {
        panic!("it moves");
    };
    let times: Vec<_> = film.frames().map(|f| f.unwrap().1).collect();
    assert_eq!(times, [100; 3]);
}

#[test]
fn only_the_first_minute_of_a_long_film_goes_out() {
    let file = gif(16, 16, 80, 1000);
    let source::Source::Moving(film) = source::open(&file).unwrap() else {
        panic!("it moves");
    };
    assert_eq!(film.frames().count(), 60);
}

#[test]
fn exif_is_applied_and_only_pixels_survive() {
    let mut original = Vec::new();
    let mut encoder = JpegEncoder::new(&mut original);
    let mut metadata =
        b"II\x2a\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0".to_vec();
    let markers = [
        "name=sample.jpg",
        "location=fixture",
        "camera=Test",
        "time=00:00:00",
    ];
    metadata.extend(markers.join("\0").bytes());
    encoder.set_exif_metadata(metadata).unwrap();
    encoder.encode_image(&image::RgbImage::new(32, 16)).unwrap();
    let file = Arc::new(original);
    let (upright, _) = apart::first(Order::Open, file.clone(), || false).unwrap();
    assert_eq!(upright.dimensions(), (16, 32));
    let made = made(&file, all((16, 32))).unwrap();
    for marker in markers {
        let carries = |bytes: &[u8]| bytes.windows(marker.len()).any(|s| s == marker.as_bytes());
        assert!(carries(&file) && !carries(&made.bytes));
    }
}

#[test]
fn large_ones_are_brought_to_the_size_that_may_be_sent() {
    let (first, _) = apart::first(Order::Open, png(&RgbaImage::new(5000, 20)), || false).unwrap();
    assert_eq!(first.dimensions(), (4096, 16));
    assert_eq!(within((4000, 3000), 560), (560, 420));
    assert_eq!(within((9000, 1), 4096), (4096, 1));
    assert_eq!(within((90, 40), 560), (90, 40));
    assert_eq!((small((1279, 719)), small((640, 2))), (639, 640));
}

#[test]
fn a_file_that_lies_or_breaks_off_is_refused() {
    let image = png(&scene(64, 64, 0));
    let open = |bytes: &[u8]| apart::first(Order::Open, Arc::new(bytes.to_vec()), || false);
    assert!(open(&image).is_some());
    assert!(open(&image[..image.len() / 2]).is_none());
    assert!(open(b"no picture at all").is_none());
    let mut jpeg = Vec::new();
    JpegEncoder::new(&mut jpeg)
        .encode_image(&image::RgbImage::new(16, 16))
        .unwrap();
    let start = jpeg.windows(2).position(|s| s == [255, 192]).unwrap();
    jpeg[start + 5..start + 9].copy_from_slice(&[0x40, 0, 0x40, 0]);
    assert!(open(&jpeg).is_none());
    // A received one is only ever ours, of the size the message says.
    let made = made(&image, all((64, 64))).unwrap();
    let (media, _) = sent(&made);
    let mut about = media.description.clone();
    let show = |about: &Description, bytes: &[u8]| {
        apart::first(Order::show(about, 64), Arc::new(bytes.to_vec()), || false)
    };
    assert!(show(&about, &made.bytes).is_some());
    assert!(show(&about, &image).is_none());
    about.width += 1;
    assert!(show(&about, &made.bytes).is_none());
    // And a frame that is cut out beyond the picture is no frame.
    assert!(apart::made(image, all((65, 64)), LIMIT, &|_| (), || false).is_none());
}

#[test]
fn nobody_waits_for_work_that_was_called_off() {
    let stop = Arc::new(AtomicBool::new(false));
    let asked = stop.clone();
    let apart = Apart::start(Order::Open, png(&scene(64, 64, 0)), move || {
        asked.load(Ordering::Relaxed)
    });
    stop.store(true, Ordering::Relaxed);
    let since = Instant::now();
    drop(apart);
    assert!(since.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_reported_picture_is_shown_as_a_jpeg_and_a_film_as_a_sheet_of_it() {
    let read = |jpeg: &[u8]| {
        image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg)
            .unwrap()
            .to_rgba8()
    };
    let still = scene(300, 200, 0);
    let made_still = made(&png(&still), all((300, 200))).unwrap();
    let (media, cipher) = sent(&made_still);
    let plain = media.open(cipher.as_slice()).unwrap();
    let jpeg = apart::shown(&media.description, plain, || false).unwrap();
    assert!(off(&read(&jpeg), &still) < 6);

    let film = made(&gif(96, 54, 40, 50), all((96, 54))).unwrap();
    let (media, cipher) = sent(&film);
    let plain = media.open(cipher.as_slice()).unwrap();
    let sheet = read(&apart::shown(&media.description, plain, || false).unwrap());
    assert_eq!(sheet.dimensions(), (4 * 96, 4 * 54));
    for (place, at) in [(0, 0), (1, 2), (15, 39)] {
        let (x, y) = (place % 4 * 96, place / 4 * 54);
        let cell = image::imageops::crop_imm(&sheet, x, y, 96, 54).to_image();
        assert!(off(&cell, &scene(96, 54, at)) < 16, "{place}");
    }
}
