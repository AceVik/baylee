//! When the pictures and the sound of an MP4 really begin.
//!
//! Cameras write both a little early, pictures because later ones may be
//! decoded first and sound because its decoder needs a start, and a list in
//! the file says how much of it is not to be shown. Media Foundation follows
//! that list in one version of Windows and only half of it in another, so
//! lips would move up to a tenth of a second beside their words.

use std::io::{Read, Seek, SeekFrom};

/// The largest table of contents that is read. An hour of video needs less
/// than a tenth of it.
const MOST: u64 = 64 << 20;
/// Boxes in a file, or in one of its boxes, that are looked at.
const BOXES: usize = 4096;
/// Pieces that may come before the first that is shown. Whoever cuts a file
/// without coding it again leaves those since the last key.
const EARLY: usize = 4096;
/// Steps of time in a second.
const SECOND: i128 = 10_000_000;
/// And in a millisecond.
const STEPS: i64 = 10_000;

/// Times in steps of 100 ns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Start {
    /// How much later than the track says everything of it is due. Less than
    /// nothing where its beginning is not to be shown or heard.
    later: i64,
    /// When the second piece is due by the track alone.
    second: i64,
    /// When the first pieces are due, in the order they are decoded, up to the
    /// last one that is not due later than at nothing.
    pub early: Vec<i64>,
}

impl Start {
    /// How much later everything is than the system says, by when the second
    /// piece is due for it. The first one's time may be cut off at nothing.
    pub(super) fn missing(&self, second: i64) -> i64 {
        let missing = self.later - (second - self.second);
        // Files and systems round.
        if second <= 0 || missing.abs() < STEPS {
            0
        } else {
            missing
        }
    }
}

/// What the first track of pictures, and of sound, begins with. None where the
/// file does not say so in the usual way.
pub(super) fn starts(file: &mut (impl Read + Seek)) -> [Option<Start>; 2] {
    let none = [None, None];
    let Some(movie) = contents(file) else {
        return none;
    };
    // In a file of fragments the first piece is described elsewhere.
    if find(&movie, *b"mvex").is_some() {
        return none;
    }
    let Some(scale) = find(&movie, *b"mvhd").and_then(scale) else {
        return none;
    };
    [*b"vide", *b"soun"].map(|kind| {
        let mut tracks = Boxes(&movie).filter(|(name, _)| *name == b"trak");
        let (_, track) = tracks.find(|(_, track)| handled(track) == Some(kind))?;
        start(track, scale)
    })
}

/// The file's table of contents.
fn contents(file: &mut (impl Read + Seek)) -> Option<Vec<u8>> {
    let mut at = 0u64;
    for _ in 0..BOXES {
        file.seek(SeekFrom::Start(at)).ok()?;
        let mut head = [0; 16];
        file.read_exact(&mut head[..8]).ok()?;
        let (len, name) = (word(&head)?, word(&head[4..])?.to_be_bytes());
        let (len, body) = match len {
            // The last one, up to the end of the file.
            0 => (u64::MAX, 8),
            1 => {
                file.read_exact(&mut head[8..]).ok()?;
                (u64::from_be_bytes(*head[8..].first_chunk()?), 16)
            }
            len => (len.into(), 8),
        };
        let inside = len.checked_sub(body)?;
        if name == *b"moov" {
            let mut all = Vec::new();
            file.take(inside.min(MOST)).read_to_end(&mut all).ok()?;
            return Some(all);
        }
        at = at.checked_add(len)?;
    }
    None
}

/// The boxes in a piece of memory, until one of them is damaged.
struct Boxes<'a>(&'a [u8]);

impl<'a> Iterator for Boxes<'a> {
    type Item = (&'a [u8; 4], &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let len = word(self.0)? as usize;
        let name = self.0.get(4..)?.first_chunk()?;
        let body = self.0.get(8..len)?;
        self.0 = &self.0[len..];
        Some((name, body))
    }
}

fn find(body: &[u8], name: [u8; 4]) -> Option<&[u8]> {
    let mut boxes = Boxes(body).take(BOXES);
    boxes.find(|(is, _)| **is == name).map(|(_, body)| body)
}

fn path<'a>(body: &'a [u8], names: &[&[u8; 4]]) -> Option<&'a [u8]> {
    names.iter().try_fold(body, |body, name| find(body, **name))
}

fn word(body: &[u8]) -> Option<u32> {
    body.first_chunk().map(|word| u32::from_be_bytes(*word))
}

/// Steps in a second, from a box that says when something was made.
fn scale(header: &[u8]) -> Option<u32> {
    let times = if *header.first()? == 1 { 20 } else { 12 };
    word(header.get(times..)?).filter(|scale| *scale > 0)
}

fn handled(track: &[u8]) -> Option<[u8; 4]> {
    let about = path(track, &[b"mdia", b"hdlr"])?;
    about.get(8..)?.first_chunk().copied()
}

fn start(track: &[u8], movie: u32) -> Option<Start> {
    let scale = scale(path(track, &[b"mdia", b"mdhd"])?)?;
    let table = path(track, &[b"mdia", b"minf", b"stbl"])?;
    // How long each piece lasts, and how much later than it is decoded it is
    // shown. Older files say that without a sign, and never with so large a
    // number.
    let runs = |name| Runs {
        rest: find(table, name).and_then(|runs| runs.get(8..)),
        left: 0,
        value: 0,
    };
    let (lasts, mut shown) = (runs(*b"stts"), runs(*b"ctts"));
    let (empty, from) = path(track, &[b"edts", b"elst"])
        .and_then(edits)
        .unwrap_or((0, 0));
    let own = |time: i128| time * SECOND / i128::from(scale);
    let before = i128::from(empty) * SECOND / i128::from(movie);
    let later = i64::try_from(before - own(from.into())).ok()?;
    let mut decoded = 0;
    let times = lasts.map_while(|lasts| {
        let shown = shown.next().unwrap_or(0).cast_signed();
        let at = own(decoded + i128::from(shown));
        decoded += i128::from(lasts);
        i64::try_from(at).ok()
    });
    let times: Vec<i64> = times.take(EARLY).collect();
    let early = times.iter().map(|at| at.saturating_add(later));
    let count = early.clone().rposition(|at| at <= 0).map_or(0, |at| at + 1);
    Some(Start {
        later,
        second: *times.get(1)?,
        // That many say that more were not read.
        early: early.take(count % EARLY).collect(),
    })
}

/// A table that says how many pieces in a row have the same number.
struct Runs<'a> {
    rest: Option<&'a [u8]>,
    left: u32,
    value: u32,
}

impl Iterator for Runs<'_> {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        while self.left == 0 {
            let (run, rest) = self.rest?.split_first_chunk::<8>()?;
            (self.left, self.value) = (word(run)?, word(&run[4..])?);
            self.rest = Some(rest);
        }
        self.left -= 1;
        Some(self.value)
    }
}

/// How long nothing is shown first, and what of the track is shown then.
fn edits(list: &[u8]) -> Option<(u64, i64)> {
    let long = *list.first()? == 1;
    let count = word(list.get(4..)?)? as usize;
    let mut empty = 0u64;
    let entries = list.get(8..)?.chunks_exact(if long { 20 } else { 12 });
    for entry in entries.take(count.min(BOXES)) {
        let (lasts, from) = if long {
            (
                u64::from_be_bytes(*entry.first_chunk()?),
                i64::from_be_bytes(*entry[8..].first_chunk()?),
            )
        } else {
            (word(entry)?.into(), word(&entry[4..])?.cast_signed().into())
        };
        if from >= 0 {
            return Some((empty, from));
        }
        empty = empty.checked_add(lasts)?;
    }
    None
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn boxed(name: &[u8], body: &[u8]) -> Vec<u8> {
        let len = u32::try_from(body.len() + 8).unwrap();
        [&len.to_be_bytes()[..], name, body].concat()
    }

    fn words(words: &[i32]) -> Vec<u8> {
        words.iter().flat_map(|word| word.to_be_bytes()).collect()
    }

    fn track(kind: &[u8], scale: i32, edits: &[i32], lasts: i32, shown: &[i32]) -> Vec<u8> {
        let about = [&words(&[0, 0])[..], kind, &words(&[0, 0, 0])].concat();
        let lasts = boxed(b"stts", &words(&[0, 1, 9, lasts]));
        let shown = if shown.is_empty() {
            Vec::new()
        } else {
            boxed(b"ctts", &words(&[&[0, 2], shown].concat()))
        };
        let table = boxed(b"stbl", &[lasts, shown].concat());
        let media = [
            boxed(b"mdhd", &words(&[0, 0, 0, scale, 0])),
            boxed(b"hdlr", &about),
            boxed(b"minf", &table),
        ];
        let list = boxed(b"edts", &boxed(b"elst", &words(edits)));
        boxed(b"trak", &[list, boxed(b"mdia", &media.concat())].concat())
    }

    fn file(tracks: &[Vec<u8>]) -> Vec<u8> {
        let head = boxed(b"mvhd", &words(&[0, 0, 0, 1000, 0]));
        let movie = boxed(b"moov", &[head, tracks.concat()].concat());
        [boxed(b"ftyp", b"isom"), boxed(b"mdat", &[7; 99]), movie].concat()
    }

    #[test]
    fn what_is_left_out_at_the_beginning_is_told() {
        const MS: i64 = 10_000;
        let one = 1 << 16;
        let start = |later: i64, second: i64, early: &[i64]| {
            let [later, second] = [later, second].map(|ms| ms * MS);
            let early = early.iter().map(|ms| ms * MS).collect();
            Some(Start {
                later,
                second,
                early,
            })
        };
        // A camera's: two pictures late, and 960 samples that only start the
        // decoder.
        let shown = [1, 80, 8, 200];
        let usual = file(&[
            track(b"vide", 1000, &[0, 1, 1200, 80, one], 40, &shown),
            track(b"soun", 48_000, &[0, 1, 1200, 960, one], 960, &[]),
        ]);
        let found = starts(&mut Cursor::new(&usual));
        assert_eq!(found, [start(-80, 240, &[0]), start(-20, 20, &[-20, 0])]);
        // Half a second of nothing first, and a list that says nothing.
        let late = file(&[
            track(b"soun", 48_000, &[0, 0], 960, &[]),
            track(
                b"vide",
                1000,
                &[0, 2, 500, -1, one, 9, 40, one],
                40,
                &[9, 80],
            ),
        ]);
        let found = starts(&mut Cursor::new(&late));
        assert_eq!(found, [start(460, 120, &[]), start(0, 20, &[0])]);
        // Cut off behind the fifth picture, which is decoded before the
        // third.
        let shown = [2, 40, 1, 120, 2, 0, 4, 40];
        let cut = file(&[track(b"vide", 1000, &[0, 1, 9, 200, one], 40, &shown)]);
        let [found, none] = starts(&mut Cursor::new(&cut));
        let early = [-160, -120, 0, -80, -40];
        assert_eq!((found, none), (start(-200, 80, &early), None));
        // A system that knows nothing of it, one that follows it and cuts off
        // what is less than nothing, and one that only leaves out the gap.
        for (later, second, told, missing) in [
            (-80, 240, 240, -80),
            (-80, 240, 160, 0),
            (-20, 20, 20, -20),
            (-20, 20, 0, 0),
            (460, 120, 80, 500),
        ] {
            let start = start(later, second, &[]).unwrap();
            assert_eq!(start.missing(told * MS), missing * MS);
        }
        // Nothing of this may be read beyond its end.
        for len in 0..usual.len() {
            let _ = starts(&mut Cursor::new(&usual[..len]));
        }
        let mut damaged = usual;
        for at in 0..damaged.len() {
            for with in [0, 1, 0x7F, 0xFF] {
                let was = std::mem::replace(&mut damaged[at], with);
                let _ = starts(&mut Cursor::new(&damaged));
                damaged[at] = was;
            }
        }
    }
}
