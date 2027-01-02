use super::{side::Place::Thread, *};
use crate::{
    Codec,
    file::tests::{with_movie, written},
};
use std::time::Instant;

/// Waits until `done` has something, at most half a minute.
fn until<T>(mut done: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = done() {
            return found;
        }
        assert!(start.elapsed().as_secs() < 30, "nothing comes");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn file() -> Vec<u8> {
    with_movie(Codec::Av1, true, |movie| movie.write().unwrap())
}

fn show() -> Show {
    Show::received(|| Some(file()), (64, 64), Thread).unwrap()
}

#[test]
fn a_received_video_plays_in_its_time_and_from_anywhere() {
    let show = show();
    let facts = until(|| show.facts());
    assert_eq!((facts.size, facts.ms, facts.channels), ((128, 96), 800, 1));
    let heard = until(|| show.heard());
    assert_eq!((heard.channels, heard.samples.len()), (1, 40 * 960 - 312));
    let first = until(|| show.picture(0, None));
    assert_eq!((first.ms, first.size), (0, (64, 48)));
    assert_eq!(first.nv12.len(), view::bytes(first.size));
    // None is given before its time.
    until(|| show.ready().then_some(()));
    assert_eq!(show.picture(32, None), None);
    // Those nobody saw are left out.
    let later = until(|| show.picture(100, None).filter(|p| p.ms == 100));
    // And what was there before one went elsewhere is gone.
    show.seek(700);
    let there = until(|| show.picture(u32::MAX, Some(later.nv12.clone())));
    assert!(there.ms >= 700, "{}", there.ms);
    until(|| {
        show.picture(u32::MAX, None);
        show.ended().then_some(())
    });
    assert!(!show.broken());
    // From the end it goes on as well, and in the size that is asked for.
    show.room((32, 32));
    show.seek(0);
    assert!(!show.ended());
    let again = until(|| show.picture(0, None));
    assert_eq!((again.ms, again.size), (0, (32, 24)));
}

#[test]
fn what_is_no_video_breaks_off() {
    let mut damaged = file();
    damaged[40] ^= 0x55;
    for bytes in [vec![1; 100], damaged] {
        let show = Show::received(move || Some(bytes), (64, 64), Thread).unwrap();
        until(|| show.broken().then_some(()));
        assert!(show.picture(0, None).is_none());
    }
    let show = Show::received(|| None::<Vec<u8>>, (64, 64), Thread).unwrap();
    until(|| show.broken().then_some(()));
}

#[test]
fn stills_come_from_all_along_as_pixels() {
    let found = stills(|| Some(file()), (4, 64), || false, Thread);
    assert_eq!(found.iter().map(|t| t.at).collect::<Vec<_>>(), [0, 1, 2, 3]);
    // The pattern moves, so they are four different ones.
    assert!(found.windows(2).all(|two| two[0].rgba != two[1].rgba));
    let tile = &found[0];
    assert_eq!((tile.size, tile.rgba.len()), ((64, 48), 64 * 48 * 4));
    // The pattern's first column is red and its last is blue and green.
    let at = |x: usize| &tile.rgba[(40 * 64 + x) * 4..][..4];
    let (red, cyan) = (at(4), at(60));
    assert!(red[0] > 200 && red[1] < 60 && red[2] < 60, "{red:?}");
    assert!(cyan[0] < 60 && cyan[1] > 200 && cyan[2] > 200, "{cyan:?}");
}

/// A chosen file is looked through, played and made into a message. Where the
/// system has no readers this ends with nothing.
#[test]
fn a_chosen_file_becomes_a_message() {
    if crate::alone("apart::tests::a_chosen_file_becomes_a_message") {
        return;
    }
    let system = cfg!(any(target_vendor = "apple", target_os = "linux", windows));
    let path = written(Codec::H264);
    let (mut facts, mut tiles) = (None, Vec::new());
    look(
        path.clone(),
        (3, 48),
        || false,
        Thread,
        |about| facts = Some(about),
        |tile| tiles.push((tile.at, tile.size)),
    )
    .unwrap();
    if system {
        assert_eq!(facts.unwrap().size, (128, 96));
        assert_eq!(tiles, [0, 1, 2].map(|at| (at, (64, 48))));
        let show = Show::chosen(path.clone(), (200, 400), (64, 64), Thread).unwrap();
        assert_eq!(until(|| show.facts()).ms, 400);
        assert_eq!(until(|| show.picture(0, None)).size, (64, 48));
        show.seek(200);
        let there = until(|| show.picture(u32::MAX, None));
        assert!(there.ms >= 190, "{}", there.ms);
    }
    let mut shares = Vec::new();
    let made = made(
        path.clone(),
        (100, 600),
        1 << 20,
        || false,
        Thread,
        |share| shares.push(share),
    );
    // Not every machine has an encoder.
    if let Some(made) = made {
        assert!(system && made.size == (128, 96) && made.preview.len() == PREVIEW);
        assert!((500..=640).contains(&made.ms), "{}", made.ms);
        assert!(shares.is_sorted());
        let tile = stills(move || Some(made.file), (1, 64), || false, Thread);
        assert_eq!(tile.len(), 1);
    }
    let _ = std::fs::remove_file(path);
}

/// Everything there is, of any size.
const ALL: Takes<'_> = Takes {
    kinds: &[FACTS, HEARD, PICTURE, END, TILE, SHARE, MADE, PLACED, CAME],
    size: &|_| true,
};

#[test]
fn words_and_answers_come_back_as_they_were_written() {
    for word in [Word::Seek(7, 80_000), Word::Skip(5), Word::Room(3840, 2160)] {
        let mut bytes = Vec::new();
        word.write(&mut bytes).unwrap();
        assert_eq!(Word::read(&mut bytes.as_slice()), Some(word));
    }
    // A length is believed only as far as it can be true.
    let mut none = Vec::new;
    for (kind, len) in [
        (PICTURE, 1u32 << 31),
        (HEARD, u32::MAX),
        (TILE, 12),
        (MADE, 9),
        (9, 0),
    ] {
        let mut bytes = vec![kind];
        bytes.extend(len.to_be_bytes());
        bytes.extend([1; 64]);
        assert!(
            Answer::read(&mut bytes.as_slice(), &ALL, &mut none).is_none(),
            "{kind}"
        );
    }
}

/// What the game would not survive is no answer, whoever sends it.
#[test]
fn a_picture_that_plays_has_whole_colours() {
    let read = |size: (u32, u32), kind: u8| {
        let len = view::bytes(size);
        let about = [1, 0, size.0, size.1].map(u32::to_be_bytes);
        let mut said = Vec::new();
        if kind == PLACED {
            answer(&mut said, kind, &[about.as_flattened(), &[0; 4]]).unwrap();
        } else {
            answer(&mut said, kind, &[about.as_flattened(), &vec![0; len]]).unwrap();
        }
        Answer::read(&mut &said[..], &ALL, &mut Vec::new).is_some()
    };
    for kind in [PICTURE, PLACED] {
        assert!(read((64, 48), kind) && read((2, 2), kind));
        for size in [(33, 33), (64, 47), (63, 48), (0, 2), (2, 0), (3842, 2)] {
            assert!(!read(size, kind), "{size:?}");
        }
    }
}
