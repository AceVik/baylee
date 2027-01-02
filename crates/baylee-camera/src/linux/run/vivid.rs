//! Against a real driver: `vivid`, the kernel's own camera without a camera,
//! which draws pictures of known colours. Only run by hand, on a machine that
//! has it:
//!
//! ```text
//! sudo modprobe vivid n_devs=2 multiplanar=1,2
//! sudo chmod a+rw /dev/video*
//! cargo test -p baylee-camera -- --ignored --test-threads=1 vivid
//! sudo modprobe -r vivid
//! ```

use super::*;
use crate::{
    Count, Picture, Refused, Stream, Wish, closed,
    linux::{list, v4l2::Call},
    shelf::Shelf,
    worker::Source as _,
};

const LONG: Duration = Duration::from_secs(5);

/// The names of both cameras: one that lays its planes behind one another,
/// and one that lays them apart.
fn cameras() -> Vec<String> {
    let ids: Vec<_> = list()
        .into_iter()
        .filter(|camera| camera.name == "vivid")
        .map(|camera| camera.id)
        .collect();
    assert_eq!(ids.len(), 2, "no vivid here: see the top of this file");
    ids
}

/// `v4l2_queryctrl`.
#[repr(C)]
struct Question {
    id: u32,
    kind: u32,
    name: [u8; 32],
    numbers: [i32; 4],
    flags: u32,
    reserved: [u32; 2],
}

const QUERYCTRL: Call<Question> = Call::new(3, 36);

/// Changes a setting of the driver by its name.
fn tell(node: &Node, name: &str, value: i32) {
    const NEXT: u32 = 0x8000_0000;
    let mut question = Question {
        id: NEXT,
        kind: 0,
        name: [0; 32],
        numbers: [0; 4],
        flags: 0,
        reserved: [0; 2],
    };
    while call(&node.file, &QUERYCTRL, &mut question).is_ok() {
        let called = question.name.split(|&byte| byte == 0).next();
        if called == Some(name.as_bytes()) {
            set(&node.file, question.id, value).unwrap();
            return;
        }
        question.id |= NEXT;
    }
    panic!("vivid has no {name}");
}

const PATTERN: &str = "Test Pattern";
/// Eight bars beside one another, and eight on top of one another.
const BARS: [(i32, u8); 2] = [(0, 191), (3, 255)];

/// Brightness, blue and red difference of a colour, as BT.601 says.
fn colour([red, green, blue]: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = [red, green, blue].map(|part| f32::from(part) / 255.);
    let y = 0.299 * r + 0.587 * g + 0.114 * b;
    [
        16. + 219. * y,
        128. + 224. * (b - y) / 1.772,
        128. + 224. * (r - y) / 1.402,
    ]
}

/// Every pixel but those where two colours meet. The driver reckons in whole
/// numbers, which puts some of its colours one and a half beside the truth.
fn check(picture: &Picture, bars: (i32, u8), what: &str) {
    let on = bars.1;
    let expected = [
        [on, on, on],
        [on, on, 0],
        [0, on, on],
        [0, on, 0],
        [on, 0, on],
        [on, 0, 0],
        [0, 0, on],
        [0, 0, 0],
    ]
    .map(colour);
    let (wide, high) = (picture.wide as usize, picture.high as usize);
    let across = bars.0 == 0;
    // Which bar, unless it is within two pixels of the next.
    let bar = |x: usize, y: usize| {
        let (at, of) = if across { (x, wide) } else { (y, high) };
        let bar = |at: usize| at * 8 / of;
        let (before, after) = (bar(at.saturating_sub(3)), bar((at + 3).min(of - 1)));
        (before == after).then_some(before)
    };
    let (bright, colour) = (picture.bright(), picture.colour());
    let mut seen = 0;
    for y in 0..high {
        for x in 0..wide {
            let Some(bar) = bar(x, y) else { continue };
            let [light, blue, red] = expected[bar];
            let near = |is: u8, should: f32, of: &str| {
                assert!(
                    (f32::from(is) - should).abs() <= 2.,
                    "{what}: {of} at {x} {y} is {is}, not {should}"
                );
            };
            near(bright.bytes[y * bright.stride + x], light, "brightness");
            let pair = y / 2 * colour.stride + (x & !1);
            near(colour.bytes[pair], blue, "blue");
            near(colour.bytes[pair + 1], red, "red");
            seen += 1;
        }
    }
    assert!(seen > wide * high * 3 / 4);
}

fn quiet(node: &Node, bars: (i32, u8)) {
    // Its running numbers in the corner.
    tell(node, "OSD Text Mode", 2);
    tell(node, PATTERN, bars.0);
}

#[test]
#[ignore = "needs the kernel's vivid driver"]
fn vivid_every_format_has_the_right_colours() {
    let mut seen = vec![];
    for id in cameras() {
        for bars in BARS {
            let node = find(&id).unwrap();
            quiet(&node, bars);
            let modes = node.modes();
            drop(node);
            for native in modes.iter().filter(|native| native.mode.pace > 14.) {
                let node = find(&id).unwrap();
                let wish = Wish::default();
                let mut desk = Desk::new(Shelf::new());
                let run = Run::start(&node, *native).unwrap();
                desk.runs(run.mode, wish);
                // SAFETY: as in `open`.
                let wake = unsafe { File::from_raw_fd(libc::eventfd(0, libc::EFD_CLOEXEC)) };
                let mut source = Source {
                    run: Some(run),
                    turned: node.turned(),
                    node,
                    wake: Arc::new(wake),
                    wish,
                    slow: None,
                    heard: Instant::now(),
                    tries: 0,
                };
                let what = format!(
                    "{:?} {:?}",
                    native.code.to_le_bytes().map(char::from),
                    native
                );
                let picture = loop {
                    source.next(&mut desk).unwrap();
                    if let Some(picture) = desk.shelf.take() {
                        break picture;
                    }
                    assert_eq!(desk.shelf.count().spoilt, 0, "{what}");
                };
                assert_eq!(
                    (picture.wide, picture.high),
                    (native.mode.wide, native.mode.high)
                );
                assert!(picture.at.elapsed() < Duration::from_millis(200), "{what}");
                check(&picture, bars, &what);
                seen.push(native.code);
            }
        }
    }
    seen.sort_unstable();
    seen.dedup();
    // All but the two that are JPEGs.
    assert_eq!(seen.len(), node::CODES.len() - 2, "{seen:x?}");
}

#[test]
#[ignore = "needs the kernel's vivid driver"]
fn vivid_runs_evenly_and_changes_its_size() {
    for id in cameras() {
        quiet(&find(&id).unwrap(), BARS[0]);
        let stream = crate::open(&id, Wish::default()).unwrap();
        let mut last: Option<Instant> = None;
        let mut sizes = vec![];
        for side in [2160, 720, 360, 180, 1080] {
            stream.wish(Wish { side, pace: 30 });
            let started = Instant::now();
            let mut pictures = 0;
            while pictures < 20 {
                let picture = stream.next(LONG).expect("a picture");
                assert!(last.is_none_or(|last| picture.at > last));
                last = Some(picture.at);
                if picture.high > side {
                    // Of the mode before.
                    assert!(started.elapsed() < Duration::from_secs(1));
                    continue;
                }
                pictures += 1;
                if pictures == 20 {
                    check(&picture, BARS[0], "after a change");
                    sizes.push((picture.wide, picture.high));
                    assert!(stream.mode().pace > 24., "{:?}", stream.mode());
                }
            }
        }
        println!("{sizes:?} {:?}", stream.count());
        assert_eq!(sizes[2].1, 360);
        assert_eq!(sizes[3].1, 180);
        assert!(sizes[4].1 > 360);
        let Count { spoilt, .. } = stream.count();
        assert_eq!(spoilt, 0);
    }
}

#[test]
#[ignore = "needs the kernel's vivid driver"]
fn vivid_says_who_uses_it_and_when_it_is_gone() {
    for id in cameras() {
        // Somebody else, as far as the kernel knows.
        let other = find(&id).unwrap();
        let run = Run::start(&other, other.modes()[0]).unwrap();
        assert_eq!(crate::open(&id, Wish::default()).err(), Some(Refused::Busy));
        run.stop(&other);

        let stream = crate::open(&id, Wish::default()).unwrap();
        assert!(stream.next(LONG).is_some());
        tell(&other, "Inject V4L2_BUF_FLAG_ERROR", 1);
        while stream.count().spoilt == 0 {
            assert!(stream.next(LONG).is_some());
        }
        // Its plug is pulled.
        tell(&other, "Disconnect", 1);
        let pulled = Instant::now();
        while stream.ended().is_none() && pulled.elapsed() < LONG {
            stream.next(Duration::from_millis(100));
        }
        assert_eq!(stream.ended(), Some(Refused::Lost));
        drop((stream, other));
        assert!(closed(LONG));
        // And put in again, which it takes for done when nobody has it open.
        assert!(crate::open(&id, Wish::default()).is_ok());
        assert!(closed(LONG));
    }
    assert_eq!(
        crate::open("no such camera", Wish::default()).err(),
        Some(Refused::Missing)
    );
}

#[test]
#[ignore = "needs the kernel's vivid driver"]
fn vivid_opens_and_closes_without_leaving_anything() {
    let files = || std::fs::read_dir("/proc/self/fd").unwrap().count();
    let maps = || {
        std::fs::read_to_string("/proc/self/maps")
            .unwrap()
            .matches("/dev/video")
            .count()
    };
    let [id, _] = cameras().try_into().unwrap();
    let before = files();
    for _ in 0..50 {
        let stream: Stream = crate::open(&id, Wish::default()).unwrap();
        assert!(maps() > 0);
        drop(stream);
    }
    assert!(closed(LONG));
    assert_eq!((files(), maps()), (before, 0));
}
