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
