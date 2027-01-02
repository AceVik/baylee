//! MP4 (ISO/IEC 14496-12), with H.265 or H.264 (14496-15) and AAC (14496-14).
//!
//! The tables come before the pictures. Where a packet lies follows from the
//! sizes and times alone, so the reader calculates it as the writer did.

use super::{Checked, Cursor, Error, Movie, Picture, RATE, Setup, Sound, Video};
use std::ops::Range;

/// The movie's and the pictures' clock: milliseconds.
const CLOCK: u32 = 1000;
/// Pictures and sound take turns this often.
const TURN_MS: u32 = 500;

type Name = [u8; 4];
/// A box's name and what is in it.
type Box<'a> = (Name, &'a [u8]);
/// An entry's name, its fixed fields and the boxes behind them.
type Entry<'a> = (Name, &'a [u8], &'a [u8]);

fn fill(out: &mut Vec<u8>, name: Name, body: impl FnOnce(&mut Vec<u8>)) {
    let at = out.len();
    out.extend([0; 4]);
    out.extend(name);
    body(out);
    let len = u32::try_from(out.len() - at).unwrap_or(u32::MAX);
    out[at..at + 4].copy_from_slice(&len.to_be_bytes());
}

/// A box with a version and flags.
fn full(out: &mut Vec<u8>, name: Name, flags: u32, body: impl FnOnce(&mut Vec<u8>)) {
    fill(out, name, |out| {
        out.extend(flags.to_be_bytes());
        body(out);
    });
}

fn words(out: &mut Vec<u8>, words: &[u32]) {
    for word in words {
        out.extend(word.to_be_bytes());
    }
}

fn count(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// Runs of the same value, as the tables count them.
fn runs(values: impl Iterator<Item = u32>) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for value in values {
        match out.last_mut() {
            Some((times, same)) if *same == value => *times += 1,
            _ => out.push((1, value)),
        }
    }
    out
}

/// When each picture is decoded, and how far everything is moved so that none
/// is shown before that.
fn decoded(shown: &[u32]) -> (Vec<u32>, u32) {
    let mut times = shown.to_vec();
    times.sort_unstable();
    let late = times
        .iter()
        .zip(shown)
        .map(|(decoded, shown)| decoded.saturating_sub(*shown))
        .max()
        .unwrap_or_default();
    (times, late)
}

/// The turns of pictures and sound in the file.
struct Turn {
    pictures: Range<usize>,
    sound: Range<usize>,
}

fn turns(decoded: &[u32], sounds: usize) -> Vec<Turn> {
    let mut out = Vec::new();
    let (mut pictures, mut sound) = (0, 0);
    let mut until = TURN_MS;
    while pictures < decoded.len() || sound < sounds {
        let (from, heard) = (pictures, sound);
        while decoded.get(pictures).is_some_and(|&ms| ms < until) {
            pictures += 1;
        }
        while sound < sounds && Sound::ms(false, sound) < until {
            sound += 1;
        }
        until += TURN_MS;
        out.push(Turn {
            pictures: from..pictures,
            sound: heard..sound,
        });
    }
    out
}

struct Table<'t> {
    sizes: Vec<usize>,
    chunks: Vec<(usize, u32)>,
    decoded: Vec<(u32, u32)>,
    shown: Option<Vec<(u32, u32)>>,
    keys: Option<&'t [bool]>,
}

impl Table<'_> {
    fn write(&self, out: &mut Vec<u8>, entry: impl FnOnce(&mut Vec<u8>)) {
        fill(out, *b"stbl", |out| {
            full(out, *b"stsd", 0, |out| {
                words(out, &[1]);
                entry(out);
            });
            let pairs = |out: &mut Vec<u8>, pairs: &[(u32, u32)]| {
                words(out, &[count(pairs.len())]);
                for &(a, b) in pairs {
                    words(out, &[a, b]);
                }
            };
            full(out, *b"stts", 0, |out| pairs(out, &self.decoded));
            if let Some(shown) = &self.shown {
                full(out, *b"ctts", 0, |out| pairs(out, shown));
            }
            if let Some(keys) = self.keys {
                let keys: Vec<u32> = (1..)
                    .zip(keys)
                    .filter_map(|(at, &key)| key.then_some(at))
                    .collect();
                full(out, *b"stss", 0, |out| {
                    words(out, &[count(keys.len())]);
                    words(out, &keys);
                });
            }
            full(out, *b"stsc", 0, |out| {
                let mut last = None;
                let changes: Vec<_> = (1u32..)
                    .zip(&self.chunks)
                    .filter(|(_, (held, _))| last.replace(*held) != Some(*held))
                    .collect();
                words(out, &[count(changes.len())]);
                for (chunk, (held, _)) in changes {
                    words(out, &[chunk, count(*held), 1]);
                }
            });
            full(out, *b"stsz", 0, |out| {
                words(out, &[0, count(self.sizes.len())]);
                for &size in &self.sizes {
                    words(out, &[count(size)]);
                }
            });
            full(out, *b"stco", 0, |out| {
                words(out, &[count(self.chunks.len())]);
                for &(_, at) in &self.chunks {
                    words(out, &[at]);
                }
            });
        });
    }
}

/// What a track's boxes differ in.
struct Track<'t> {
    id: u32,
    ms: u32,
    /// What is left out at the start, and the clock it is counted with.
    skip: u32,
    clock: u32,
    length: u32,
    size: (u32, u32),
    handler: Name,
    table: Table<'t>,
}

const MATRIX: [u32; 9] = [0x1_0000, 0, 0, 0, 0x1_0000, 0, 0, 0, 0x4000_0000];

impl Track<'_> {
    fn write(&self, out: &mut Vec<u8>, entry: impl FnOnce(&mut Vec<u8>)) {
        let heard = &self.handler == b"soun";
        fill(out, *b"trak", |out| {
            // Enabled, and part of the movie.
            full(out, *b"tkhd", 3, |out| {
                words(out, &[0, 0, self.id, 0, self.ms, 0, 0, 0]);
                words(out, &[if heard { 0x0100_0000 } else { 0 }]);
                words(out, &MATRIX);
                words(out, &[self.size.0 << 16, self.size.1 << 16]);
            });
            fill(out, *b"edts", |out| {
                full(out, *b"elst", 0, |out| {
                    words(out, &[1, self.ms, self.skip, 0x1_0000]);
                });
            });
            fill(out, *b"mdia", |out| {
                full(out, *b"mdhd", 0, |out| {
                    // No language.
                    words(out, &[0, 0, self.clock, self.length, 0x55C4_0000]);
                });
                full(out, *b"hdlr", 0, |out| {
                    words(out, &[0]);
                    out.extend(self.handler);
                    out.extend([0; 13]);
                });
                fill(out, *b"minf", |out| {
                    if heard {
                        full(out, *b"smhd", 0, |out| words(out, &[0]));
                    } else {
                        full(out, *b"vmhd", 1, |out| words(out, &[0, 0]));
                    }
                    fill(out, *b"dinf", |out| {
                        full(out, *b"dref", 0, |out| {
                            words(out, &[1]);
                            // In this file.
                            full(out, *b"url ", 1, |_| ());
                        });
                    });
                    self.table.write(out, entry);
                });
            });
        });
    }
}

fn picture_entry(out: &mut Vec<u8>, setup: &Setup, size: (u32, u32)) -> Result<(), Error> {
    let shape = setup.shape()?;
    let name = if matches!(setup, Setup::H264(_)) {
        *b"avc1"
    } else {
        *b"hvc1"
    };
    let side = |side: u32| u16::try_from(side).unwrap_or(u16::MAX).to_be_bytes();
    let set = |out: &mut Vec<u8>, set: &[u8]| {
        out.extend(u16::try_from(set.len()).unwrap_or(u16::MAX).to_be_bytes());
        out.extend(set);
    };
    fill(out, name, |out| {
        out.extend([0; 6]);
        out.extend([0, 1]);
        out.extend([0; 16]);
        out.extend(side(size.0));
        out.extend(side(size.1));
        // 72 dots an inch, one picture in a sample, no name, 24 bits.
        words(out, &[0x48_0000, 0x48_0000, 0]);
        out.extend([0, 1]);
        out.extend([0; 32]);
        out.extend([0, 24, 255, 255]);
        let depth = if shape.deep { 2 } else { 0 };
        match setup {
            Setup::H265(sets) => fill(out, *b"hvcC", |out| {
                out.push(1);
                out.extend(shape.profile);
                // No hint at pieces or parallel reading, 4:2:0, the depth
                // twice, no rate, one time level, four bytes for a length.
                out.extend([0xF0, 0, 0xFC, 0xFC | 1, 0xF8 | depth, 0xF8 | depth]);
                out.extend([0, 0, 0b0000_1111, 3]);
                for (kind, own) in [32, 33, 34].into_iter().zip(sets) {
                    out.extend([0x80 | kind, 0, 1]);
                    set(out, own);
                }
            }),
            Setup::H264(sets) => fill(out, *b"avcC", |out| {
                out.push(1);
                out.extend(&shape.profile[..3]);
                out.extend([0xFF, 0xE1]);
                set(out, &sets[0]);
                out.push(1);
                set(out, &sets[1]);
                if shape.profile[0] == 100 {
                    out.extend([0xFD, 0xF8, 0xF8, 0]);
                }
            }),
            Setup::Av1(_) => (),
        }
        fill(out, *b"colr", |out| {
            // BT.709 in the limited range.
            out.extend(b"nclx\0\x01\0\x01\0\x01\0");
        });
    });
    Ok(())
}

fn sound_entry(out: &mut Vec<u8>, sound: &Sound<'_>) {
    fill(out, *b"mp4a", |out| {
        out.extend([0; 6]);
        out.extend([0, 1]);
        words(out, &[0, 0]);
        out.extend([0, sound.channels, 0, 16]);
        words(out, &[0, RATE << 16]);
        full(out, *b"esds", 0, |out| {
            // Each part's tag and length: the stream, its decoder, the
            // decoder's own two bytes (AAC-LC, 48 kHz), and the layer's.
            out.extend([3, 25, 0, 0, 0, 4, 17, 0x40, 0x15, 0, 0, 0]);
            words(out, &[0, 0]);
            out.extend([5, 2, 0x11, 0x80 | sound.channels << 3, 6, 1, 2]);
        });
    });
}

/// `moov` for packets that start at `at`.
fn movie_box(movie: &Movie<'_>, checked: &Checked, at: u32) -> Result<Vec<u8>, Error> {
    let pictures = &movie.video.pictures;
    let shown: Vec<u32> = pictures.iter().map(|p| p.ms).collect();
    let (decoded, late) = decoded(&shown);
    let sounds = movie.sound.as_ref().map_or(0, |s| s.packets.len());
    let mut at = at as usize;
    let (mut seen, mut heard) = (Vec::new(), Vec::new());
    for turn in turns(&decoded, sounds) {
        if !turn.pictures.is_empty() {
            seen.push((turn.pictures.len(), count(at)));
            at += pictures[turn.pictures]
                .iter()
                .map(|p| p.coded.len())
                .sum::<usize>();
        }
        if let Some(sound) = movie.sound.as_ref().filter(|_| !turn.sound.is_empty()) {
            heard.push((turn.sound.len(), count(at)));
            at += sound.packets[turn.sound]
                .iter()
                .map(|p| p.len())
                .sum::<usize>();
        }
    }
    let after = decoded.iter().skip(1).copied().chain([movie.ms]);
    let steps = runs(after.zip(&decoded).map(|(next, now)| next - now));
    let moved = decoded
        .iter()
        .zip(&shown)
        .map(|(at, shown)| shown + late - at);
    let video = Track {
        id: 1,
        ms: movie.ms,
        skip: late,
        clock: CLOCK,
        length: movie.ms,
        size: checked.coded,
        handler: *b"vide",
        table: Table {
            sizes: pictures.iter().map(|p| p.coded.len()).collect(),
            chunks: seen,
            decoded: steps,
            shown: (late > 0).then(|| runs(moved)),
            keys: Some(&checked.keys),
        },
    };
    let mut out = Vec::new();
    let mut entry = Vec::new();
    picture_entry(&mut entry, &movie.video.setup, checked.coded)?;
    fill(&mut out, *b"moov", |out| {
        full(out, *b"mvhd", 0, |out| {
            words(out, &[0, 0, CLOCK, movie.ms, 0x1_0000, 0x0100_0000, 0, 0]);
            words(out, &MATRIX);
            words(out, &[0, 0, 0, 0, 0, 0, 3]);
        });
        video.write(out, |out| out.extend(entry));
        if let Some(sound) = &movie.sound {
            let held = count(sounds);
            let samples = held.saturating_mul(Sound::samples(false));
            let left = samples.saturating_sub(sound.skip.into());
            Track {
                id: 2,
                ms: (left / (RATE / CLOCK)).min(movie.ms),
                skip: sound.skip.into(),
                clock: RATE,
                length: samples,
                size: (0, 0),
                handler: *b"soun",
                table: Table {
                    sizes: sound.packets.iter().map(|p| p.len()).collect(),
                    chunks: heard,
                    decoded: vec![(held, Sound::samples(false))],
                    shown: None,
                    keys: None,
                },
            }
            .write(out, |out| sound_entry(out, sound));
        }
    });
    Ok(out)
}

fn front(setup: &Setup) -> Vec<u8> {
    let mut out = Vec::new();
    fill(&mut out, *b"ftyp", |out| {
        out.extend(b"isom\0\0\x02\0isomiso2mp41");
        out.extend(if matches!(setup, Setup::H264(_)) {
            b"avc1"
        } else {
            b"hvc1"
        });
    });
    out
}

pub(super) fn write(movie: &Movie<'_>, checked: &Checked) -> Result<Vec<u8>, Error> {
    let mut out = front(&movie.video.setup);
    // Its length is the same wherever the packets start.
    let length = movie_box(movie, checked, 0)?.len();
    let start = u32::try_from(out.len() + length + 8).map_err(|_| Error::Limit)?;
    out.extend(movie_box(movie, checked, start)?);
    let shown: Vec<u32> = movie.video.pictures.iter().map(|p| p.ms).collect();
    let sounds = movie.sound.as_ref().map_or(0, |s| s.packets.len());
    fill(&mut out, *b"mdat", |out| {
        for turn in turns(&decoded(&shown).0, sounds) {
            for picture in &movie.video.pictures[turn.pictures] {
                out.extend(picture.coded);
            }
            for packet in movie
                .sound
                .iter()
                .flat_map(|s| &s.packets[turn.sound.clone()])
            {
                out.extend(*packet);
            }
        }
    });
    Ok(out)
}

fn next<'a>(cursor: &mut Cursor<'a>) -> Result<Option<Box<'a>>, Error> {
    if cursor.rest.is_empty() {
        return Ok(None);
    }
    let len = cursor.u32()? as usize;
    let name = cursor.u32()?.to_be_bytes();
    let body = cursor.take(len.checked_sub(8).ok_or(Error::Foreign("box"))?)?;
    Ok(Some((name, body)))
}

/// The first box of this name inside `body`.
fn find(body: &[u8], name: Name) -> Result<&[u8], Error> {
    let mut cursor = Cursor { rest: body };
    while let Some((found, body)) = next(&mut cursor)? {
        if found == name {
            return Ok(body);
        }
    }
    Err(Error::Foreign("missing box"))
}

fn path<'a>(body: &'a [u8], names: &[Name]) -> Result<&'a [u8], Error> {
    names.iter().try_fold(body, |body, name| find(body, *name))
}

/// The words of a table after its version and flags.
fn table(body: &[u8]) -> Result<Vec<u32>, Error> {
    let (words, rest) = body.get(4..).ok_or(Error::Short)?.as_chunks::<4>();
    if rest.is_empty() {
        Ok(words.iter().map(|word| u32::from_be_bytes(*word)).collect())
    } else {
        Err(Error::Short)
    }
}

/// A table of runs, as one value for each of `most` packets at the most.
fn spread(body: &[u8], most: usize) -> Result<Vec<u32>, Error> {
    let words = table(body)?;
    let (pairs, _) = words.get(1..).ok_or(Error::Short)?.as_chunks::<2>();
    let mut out = Vec::new();
    for &[times, value] in pairs {
        if times as usize > most - out.len() {
            return Err(Error::Foreign("table"));
        }
        out.extend(std::iter::repeat_n(value, times as usize));
    }
    Ok(out)
}

fn sizes(stbl: &[u8]) -> Result<Vec<usize>, Error> {
    let words = table(find(stbl, *b"stsz")?)?;
    let sizes = words.get(2..).ok_or(Error::Short)?;
    Ok(sizes.iter().map(|&size| size as usize).collect())
}

fn start_of(trak: &[u8]) -> Result<u32, Error> {
    let words = table(path(trak, &[*b"edts", *b"elst"])?)?;
    words.get(2).copied().ok_or(Error::Short)
}

/// The boxes of a track's one entry, which follow its fixed fields.
fn entry(stbl: &[u8], fixed: usize) -> Result<Entry<'_>, Error> {
    let stsd = find(stbl, *b"stsd")?.get(8..).ok_or(Error::Short)?;
    let (name, body) = next(&mut Cursor { rest: stsd })?.ok_or(Error::Short)?;
    let (head, boxes) = body.split_at_checked(fixed).ok_or(Error::Short)?;
    Ok((name, head, boxes))
}

/// The parameter sets, each after `gap` bytes and its length.
fn sets<const N: usize>(mut cursor: Cursor<'_>, gap: usize) -> Result<[Vec<u8>; N], Error> {
    let mut out = [const { Vec::new() }; N];
    for set in &mut out {
        cursor.take(gap)?;
        let len = cursor.take(2)?;
        *set = cursor
            .take(usize::from(u16::from_be_bytes([len[0], len[1]])))?
            .to_vec();
    }
    Ok(out)
}

pub(super) fn read(file: &[u8]) -> Result<Movie<'_>, Error> {
    let moov = find(file, *b"moov")?;
    let ms = *table(find(moov, *b"mvhd")?)?.get(3).ok_or(Error::Short)?;
    let mut traks = Vec::new();
    let mut boxes = Cursor { rest: moov };
    while let Some((name, body)) = next(&mut boxes)? {
        if &name == b"trak" {
            traks.push(body);
        }
    }
    let (video, sound) = match traks[..] {
        [video] => (video, None),
        [video, sound] => (video, Some(sound)),
        _ => return Err(Error::Foreign("tracks")),
    };
    let to_table: [Name; 3] = [*b"mdia", *b"minf", *b"stbl"];
    let stbl = path(video, &to_table)?;
    let (name, _, boxes) = entry(stbl, 78)?;
    let setup = match &name {
        b"hvc1" => {
            let rest = find(boxes, *b"hvcC")?.get(23..).ok_or(Error::Short)?;
            Setup::H265(sets(Cursor { rest }, 3)?)
        }
        b"avc1" => {
            let rest = find(boxes, *b"avcC")?.get(5..).ok_or(Error::Short)?;
            Setup::H264(sets(Cursor { rest }, 1)?)
        }
        _ => return Err(Error::Foreign("codec")),
    };
    let seen = sizes(stbl)?;
    if ms > super::MOST_MS || seen.len() > super::most_pictures(ms) {
        return Err(Error::Limit);
    }
    let late = start_of(video)?;
    let mut now = 0u32;
    let decoded: Vec<u32> = spread(find(stbl, *b"stts")?, seen.len())?
        .into_iter()
        .map(|step| {
            let at = now;
            now = now.saturating_add(step);
            at
        })
        .collect();
    let moved = if late == 0 {
        vec![0; seen.len()]
    } else {
        spread(find(stbl, *b"ctts")?, seen.len())?
    };
    if decoded.len() != seen.len() || moved.len() != seen.len() || now != ms {
        return Err(Error::Foreign("table"));
    }
    let (heard, mut sound) = match sound {
        None => (Vec::new(), None),
        Some(trak) => {
            let stbl = path(trak, &to_table)?;
            let (_, head, _) = entry(stbl, 28)?;
            let sound = Sound {
                channels: head[17],
                skip: u16::try_from(start_of(trak)?).map_err(|_| Error::Limit)?,
                packets: Vec::new(),
            };
            (sizes(stbl)?, Some(sound))
        }
    };
    if heard.len() > super::MOST_MS as usize {
        return Err(Error::Limit);
    }
    let mut data = Cursor {
        rest: find(file, *b"mdat")?,
    };
    let mut pictures = Vec::with_capacity(seen.len());
    for turn in turns(&decoded, heard.len()) {
        for at in turn.pictures {
            pictures.push(Picture {
                ms: decoded[at]
                    .saturating_add(moved[at])
                    .checked_sub(late)
                    .ok_or(Error::Foreign("times"))?,
                coded: data.take(seen[at])?,
            });
        }
        for at in turn.sound {
            let packet = data.take(heard[at])?;
            if let Some(sound) = &mut sound {
                sound.packets.push(packet);
            }
        }
    }
    Ok(Movie {
        video: Video {
            setup,
            pictures,
            cut: (0, 0),
        },
        sound,
        ms,
    })
}
