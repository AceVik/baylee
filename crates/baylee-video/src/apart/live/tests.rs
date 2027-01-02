//! A call in one process: the pictures of a file, each marked as a sender
//! does it.

use super::*;
use crate::{file::tests::with_movie, live::mark::Mark};

/// The test pattern in AV1, 24 pictures of which two can be begun with.
fn pictures() -> Vec<(Vec<u8>, bool)> {
    with_movie(Codec::Av1, false, |movie| {
        let pictures = movie.video.pictures.iter();
        let each = |coded: &[u8]| (coded.to_vec(), movie.video.setup.check(coded).unwrap());
        pictures.map(|picture| each(picture.coded)).collect()
    })
}

fn marked(coded: &[u8], number: u16, back: u16) -> Vec<u8> {
    let mut coded = coded.to_vec();
    let mark = Mark {
        number,
        back,
        loose: false,
    };
    mark.write(Codec::Av1, &mut coded);
    coded
}

const TRIP: Duration = Duration::from_millis(50);
const LATER: Duration = Duration::from_secs(60);

fn scene() -> Scene {
    Scene::start((64, 64), Place::Thread).unwrap()
}

/// Waits until all that was pushed was looked at.
fn settled(scene: &Scene) {
    let begun = Instant::now();
    while !scene.shelf().way.is_empty() || scene.shelf().at.is_some() {
        assert!(!scene.broken() && begun.elapsed().as_secs() < 30);
        thread::sleep(Duration::from_millis(1));
    }
}

/// Everything that came, as if its time had come.
fn shown(scene: &Scene) -> Vec<Picture> {
    settled(scene);
    let mut all = Vec::new();
    while let Some((_, picture)) = scene.shelf().pictures.pop_front() {
        all.push(picture);
    }
    all
}

#[test]
fn a_call_goes_on_from_the_next_whole_picture() {
    if crate::alone("apart::live::tests::a_call_goes_on_from_the_next_whole_picture") {
        return;
    }
    let scene = scene();
    let all = pictures();
    let starts: Vec<usize> = (0..all.len()).filter(|at| all[*at].1).collect();
    assert_eq!(starts.len(), 2);
    let second = starts[1];
    assert!(second > 8);
    let push = |at: usize| {
        let back = u16::from(!all[at].1);
        let coded = marked(&all[at].0, at as u16, back);
        scene.push(Codec::Av1, at as u64 * 3000, &coded);
    };
    for at in 0..5 {
        push(at);
        settled(&scene);
        assert_eq!(scene.seen(), at as u16 + 1);
    }
    let seen = shown(&scene);
    assert_eq!(seen.len(), 5);
    assert_eq!(seen[0].size, (64, 48));
    let times: Vec<u32> = seen.iter().map(|picture| picture.ms).collect();
    assert_eq!(times, [0, 33, 66, 100, 133]);
    assert!(seen.windows(2).all(|two| two[0].nv12 != two[1].nv12));
    assert!(scene.pace() > 0);
    // The sixth is lost, and nothing that needs it is shown.
    let now = Instant::now();
    assert!(!scene.asks(now, TRIP));
    for at in 6..second {
        push(at);
    }
    assert!(shown(&scene).is_empty());
    assert_eq!(scene.seen(), 5);
    // Asked for once, and again when nothing came of it.
    assert!(scene.asks(now, TRIP) && !scene.asks(now + TRIP, TRIP));
    assert!(scene.asks(now + TRIP * 4, TRIP));
    scene.room((32, 32));
    for at in second..all.len() {
        push(at);
        settled(&scene);
    }
    assert!(!scene.asks(now + LATER, TRIP));
    let seen = shown(&scene);
    assert_eq!(seen.len(), (all.len() - second).min(MOST_SHELF));
    assert_eq!(seen.last().unwrap().size, (32, 24));
    // Another camera counts anew.
    for at in 0..3 {
        push(at);
        settled(&scene);
    }
    assert_eq!(scene.seen(), 3);
    assert!(!scene.broken());
}

#[test]
fn what_is_no_picture_is_left_out_and_the_call_goes_on() {
    if crate::alone("apart::live::tests::what_is_no_picture_is_left_out_and_the_call_goes_on") {
        return;
    }
    let scene = scene();
    let all = pictures();
    let whole = marked(&all[0].0, 9, 0);
    let mut damaged = whole.clone();
    for byte in &mut damaged[20..60] {
        *byte ^= 0x5a;
    }
    let junk: [(Codec, &[u8]); 6] = [
        (Codec::Av1, &[7; 300]),
        (Codec::H264, &whole),
        (Codec::H265, &[0, 0, 0, 1, 64, 128, 128, 128, 128]),
        (Codec::Av1, &whole[whole.len() - 7..]),
        (Codec::Av1, &marked(&all[1].0, 8, 1)),
        (Codec::Av1, &damaged),
    ];
    for (codec, coded) in junk {
        // Of a codec nobody here reads a call sends nothing.
        if !crate::decode::reads(codec) {
            continue;
        }
        scene.push(codec, 90, coded);
        settled(&scene);
        // A damaged one may be read: nobody can tell then.
        assert!(
            coded == damaged.as_slice() || scene.shelf().lost,
            "{codec:?}"
        );
    }
    scene.push(Codec::Av1, 90, &[]);
    scene.push(Codec::Av1, 90, &vec![1; MOST_CODED + 1]);
    assert!(scene.shelf().way.is_empty() && scene.asks(Instant::now(), TRIP));
    let _ = shown(&scene);
    for (at, (coded, starts)) in all.iter().enumerate().take(4) {
        let coded = marked(coded, 40 + at as u16, u16::from(!starts));
        // Not before some others have passed: see `live::read`.
        for _ in 0..8 * usize::from(at == 0) {
            scene.push(Codec::Av1, 90, &[7; 30]);
        }
        scene.push(Codec::Av1, 90 * (at as u64 + 2), &coded);
        settled(&scene);
    }
    assert_eq!(shown(&scene).len(), 4);
    assert!(!scene.broken());
}

#[test]
fn what_the_other_process_says_has_to_fit() {
    let mut shelf = Shelf::default();
    let came = |name, fate| Came {
        name,
        fate,
        seen: 1,
        took: 2000,
    };
    assert!(
        shelf.hear(came(0, Fate::Read)).is_none(),
        "nothing was sent"
    );
    let picture = Picture {
        ms: 0,
        size: (2, 2),
        nv12: vec![0; 6],
    };
    for name in [1, 2] {
        shelf.way.push_back(Sent {
            name,
            at: 9000,
            bytes: 0,
            since: Instant::now(),
        });
    }
    assert!(shelf.hear(came(1, Fate::Read)).is_some());
    assert!(shelf.put(Instant::now(), picture.clone()).is_some());
    // Each is shown once.
    assert!(shelf.put(Instant::now(), picture).is_none());
    assert!(shelf.hear(came(3, Fate::Read)).is_none(), "another one");
    for bytes in [
        &[16, 0, 0, 0, 1, 0, 0, 0, 0][..],
        &[16, 0, 0, 0, 1, 255, 0, 0, 0],
        &[77; 9],
    ] {
        assert!(Said::read(&mut &bytes[..]).is_none());
    }
}

/// A phone that was locked, or another camera, begins to count anew, often at
/// less. What is seen goes on as evenly as before, and none is left out.
#[test]
fn a_clock_that_jumps_holds_nothing_up() {
    let every = Duration::from_millis(100);
    // It is looked at so often.
    let step = every / 10;
    let most = every + step;
    for anew in [0, 90_000 * 3600 * 9, 90_000 * 3700, u64::MAX - 9000 * 60] {
        let mut shelf = Shelf::default();
        // Each waits for its time, as long as the voice does.
        shelf.clock.least(every * 2);
        let mut now = Instant::now();
        let (mut last, mut seen) = (now, Vec::new());
        for number in 0..100_u64 {
            let begins = if number < 50 { 90_000 * 3600 } else { anew };
            shelf.at = Some(begins.wrapping_add(number * 9000));
            let picture = Picture {
                ms: 0,
                size: (2, 2),
                nv12: vec![number as u8; 6],
            };
            shelf.put(now, picture).unwrap();
            // Nothing is late because of it, and it would be if none followed.
            if let Some(shown) = shelf.shown.filter(|_| number > 20) {
                let late = |now| shelf.clock.late(now, shown);
                assert!(late(now) <= every * 2, "{anew} {number}");
                assert!(late(now + every * 10) > every * 10, "{anew} {number}");
            }
            for _ in 0..10 {
                if let Some(picture) = shelf.take(now) {
                    assert!(
                        number < 20 || now - last <= most,
                        "{anew} {number}: {:?}",
                        now - last
                    );
                    last = now;
                    seen.push((u32::from(picture.nv12[0]), picture.ms));
                }
                now += step;
            }
            assert!(
                number < 20 || now - last <= most,
                "{anew} {number}: {:?}",
                now - last
            );
        }
        // The last ones still wait, and the time goes on as well.
        let all: Vec<_> = (0..seen.len() as u32).map(|at| (at, at * 100)).collect();
        assert!(seen.len() > 96 && seen == all, "{anew}: {seen:?}");
    }
}

/// The other process says what became of pictures, and shows those that were
/// asked for. What is anything else is not even read.
#[test]
fn only_what_was_asked_for_is_read() {
    /// Zeros without an end behind something, and how many bytes were taken.
    struct Much(Vec<u8>, Arc<Mutex<usize>>);

    impl Read for Much {
        fn read(&mut self, to: &mut [u8]) -> std::io::Result<usize> {
            to.fill(0);
            let said = self.0.len().min(to.len());
            to[..said].copy_from_slice(&self.0[..said]);
            self.0.drain(..said);
            *self.1.lock().unwrap() += to.len();
            Ok(to.len())
        }
    }

    let about = |size: (u32, u32)| [0, 0, size.0, size.1].map(u32::to_be_bytes).concat();
    let taken = |shelf: &Mutex<Shelf>, kind: u8, len: usize, body: Vec<u8>| {
        let count = Arc::new(Mutex::new(0));
        let mut said = vec![kind];
        said.extend((len as u32).to_be_bytes());
        said.extend(body);
        let came = Box::new(Much(said, count.clone()));
        assert!(super::read(shelf, came, None).is_none());
        *count.lock().unwrap()
    };
    let shelf = Mutex::new(Shelf::default());
    lock(&shelf).room((640, 360));
    for (kind, len) in [
        (super::super::FACTS, 17),
        (super::super::HEARD, 50 << 20),
        (super::super::MADE, 60 << 20),
        (super::super::SHARE, 1),
    ] {
        assert!(taken(&shelf, kind, len, Vec::new()) <= 5, "{kind}");
    }
    let tile = [1, 64, 64].map(u32::to_be_bytes).concat();
    assert!(taken(&shelf, super::super::TILE, 12 + 64 * 64 * 4, tile) <= 5);
    for size in [(3840, 2160), (642, 360), (640, 362)] {
        let len = 16 + view::bytes(size);
        assert!(taken(&shelf, PICTURE, len, about(size)) <= 21, "{size:?}");
    }
    // One that may still be on its way is read after the room got smaller.
    lock(&shelf).room((64, 64));
    let len = 16 + view::bytes((640, 360));
    assert_eq!(taken(&shelf, PICTURE, len, about((640, 360))), 5 + len);
}

/// What was asked for is as large as what may come of it.
#[test]
fn a_picture_that_fits_is_never_larger_than_it_may_be() {
    for room in [(1, 1), (7, 5), (63, 48), (641, 361), (1000, 999)] {
        let mut shelf = Shelf::default();
        shelf.room(room);
        for size in [(2, 2), (640, 384), (333, 999), (3840, 2160)] {
            let to = within(size, room);
            assert!(to.0 <= shelf.most.0 && to.1 <= shelf.most.1, "{to:?}");
        }
    }
}

/// Whoever cannot read what comes does not ask the other side for more of it
/// as long as the call lasts.
#[test]
fn what_nobody_can_read_is_not_asked_for_for_ever() {
    if crate::alone("apart::live::tests::what_nobody_can_read_is_not_asked_for_for_ever") {
        return;
    }
    let mut scene = scene();
    let all = pictures();
    // It asks, and gets what it cannot read, for an hour.
    let whole = marked(&[1, 2, 3, 4], 9, 0);
    let (mut now, mut asked) = (Instant::now(), Vec::new());
    let end = now + Duration::from_secs(3600);
    let begun = now;
    scene.push(Codec::Av1, 90, &whole);
    settled(&scene);
    while now < end {
        if scene.asks(now, TRIP) {
            asked.push(now - begun);
            scene.push(Codec::Av1, 90, &whole);
            settled(&scene);
        }
        now += TRIP;
    }
    assert!((5..=10).contains(&asked.len()), "{asked:?}");
    // At first as often as for what was lost.
    assert!(asked[1] < TRIP * 8, "{asked:?}");
    // Something that it can read begins all over.
    for at in 0..2 {
        scene.push(Codec::Av1, 9000 * at, &marked(&all[0].0, 50 + at as u16, 0));
        settled(&scene);
    }
    assert!(!scene.shelf().lost && !scene.asks(now, TRIP));
    scene.push(Codec::Av1, 90, &whole);
    settled(&scene);
    assert!(scene.asks(now, TRIP));
    // And what is known not to be readable is not even tried.
    scene.reads = vec![Codec::Av1];
    scene.push(Codec::H264, 90, &whole);
    assert!(scene.shelf().way.is_empty() && !scene.asks(now + LATER, TRIP));
}
