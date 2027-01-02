//! `WebM`: EBML (RFC 8794), Matroska (RFC 9559), and AV1 and Opus in them.
//!
//! The places to start reading from come before the pictures, so a player
//! that gets the file piece by piece can jump at once.

use super::{Checked, Cursor, Error, Movie, Picture, RATE, Setup, Sound, Video};

/// What every EBML file starts with.
pub(super) const MAGIC: [u8; 4] = [0x1A, 0x45, 0xDF, 0xA3];

const EBML: u32 = 0x1A45_DFA3;
const SEGMENT: u32 = 0x1853_8067;
const INFO: u32 = 0x1549_A966;
const DURATION: u32 = 0x4489;
const TRACKS: u32 = 0x1654_AE6B;
const ENTRY: u32 = 0xAE;
const PRIVATE: u32 = 0x63A2;
const PICTURE: u32 = 0xE0;
const CUT_BOTTOM: u32 = 0x54AA;
const CUT_RIGHT: u32 = 0x54DD;
const CUES: u32 = 0x1C53_BB6B;
const CLUSTER: u32 = 0x1F43_B675;
const TIME: u32 = 0xE7;
const BLOCK: u32 = 0xA3;

/// A block's time counts from its cluster's in 16 bits with a sign.
const MOST_CLUSTER_MS: u32 = 5_000;
const VIDEO_TRACK: u8 = 1;
const SOUND_TRACK: u8 = 2;
/// A cue with its place in eight bytes and its time in four.
const CUE: usize = 23;
/// How much an Opus decoder hears before it sounds right, in nanoseconds.
const PRE_ROLL: u64 = 80_000_000;

fn id(out: &mut Vec<u8>, id: u32) {
    let bytes = id.to_be_bytes();
    out.extend(&bytes[bytes.iter().take_while(|&&b| b == 0).count()..]);
}

/// A length in as few bytes as it takes.
fn length(out: &mut Vec<u8>, len: usize) {
    let len = len as u64;
    // All ones stand for a length nobody knows.
    let bytes = (1..8).find(|n| len < (1 << (7 * n)) - 1).unwrap_or(8);
    let marked = len | 1 << (7 * bytes);
    out.extend(&marked.to_be_bytes()[8 - bytes..]);
}

fn element(out: &mut Vec<u8>, name: u32, body: &[u8]) {
    id(out, name);
    length(out, body.len());
    out.extend(body);
}

fn number(out: &mut Vec<u8>, name: u32, value: u64) {
    let bytes = value.to_be_bytes();
    let zeros = bytes.iter().take_while(|&&b| b == 0).count().min(7);
    element(out, name, &bytes[zeros..]);
}

fn nest(out: &mut Vec<u8>, name: u32, fill: impl FnOnce(&mut Vec<u8>)) {
    let mut body = Vec::new();
    fill(&mut body);
    element(out, name, &body);
}

fn head() -> Vec<u8> {
    let mut out = Vec::new();
    nest(&mut out, EBML, |out| {
        number(out, 0x4286, 1);
        number(out, 0x42F7, 1);
        number(out, 0x42F2, 4);
        number(out, 0x42F3, 8);
        element(out, 0x4282, b"webm");
        number(out, 0x4287, 4);
        number(out, 0x4285, 2);
    });
    out
}

fn info(out: &mut Vec<u8>, ms: u32) {
    nest(out, INFO, |out| {
        number(out, 0x002A_D7B1, 1_000_000);
        element(out, 0x4D80, b"Baylee");
        element(out, 0x5741, b"Baylee");
        element(out, DURATION, &f64::from(ms).to_be_bytes());
    });
}

fn tracks(
    out: &mut Vec<u8>,
    movie: &Movie<'_>,
    header: &[u8],
    coded: (u32, u32),
) -> Result<(), Error> {
    let shape = movie.video.setup.shape()?;
    // The record of the AV1 file formats: its version, the profile with the
    // level, the tier with the samples' form, and no word about a delay.
    let mut private = shape.profile[..3].to_vec();
    private.push(0);
    private.extend(header);
    nest(out, TRACKS, |out| {
        nest(out, ENTRY, |out| {
            entry(out, VIDEO_TRACK, 1, b"V_AV1", &private);
            nest(out, PICTURE, |out| {
                number(out, 0xB0, coded.0.into());
                number(out, 0xBA, coded.1.into());
                let (right, bottom) = movie.video.cut;
                if bottom != 0 {
                    number(out, CUT_BOTTOM, bottom.into());
                }
                if right != 0 {
                    number(out, CUT_RIGHT, right.into());
                }
                nest(out, 0x55B0, |out| {
                    // BT.709 in the limited range.
                    for name in [0x55B1, 0x55B9, 0x55BA, 0x55BB] {
                        number(out, name, 1);
                    }
                });
            });
        });
        if let Some(sound) = &movie.sound {
            nest(out, ENTRY, |out| {
                entry(out, SOUND_TRACK, 2, b"A_OPUS", &opus_head(sound));
                let skipped = u64::from(sound.skip) * 1_000_000_000 / u64::from(RATE);
                number(out, 0x56AA, skipped);
                number(out, 0x56BB, PRE_ROLL);
                nest(out, 0xE1, |out| {
                    element(out, 0xB5, &f64::from(RATE).to_be_bytes());
                    number(out, 0x9F, sound.channels.into());
                });
            });
        }
    });
    Ok(())
}

fn entry(out: &mut Vec<u8>, track: u8, kind: u64, codec: &[u8], private: &[u8]) {
    number(out, 0xD7, track.into());
    number(out, 0x73C5, track.into());
    number(out, 0x83, kind);
    number(out, 0x9C, 0);
    element(out, 0x86, codec);
    element(out, PRIVATE, private);
}

/// RFC 7845 §5.1.
fn opus_head(sound: &Sound<'_>) -> Vec<u8> {
    let mut head = b"OpusHead\x01".to_vec();
    head.push(sound.channels);
    head.extend(sound.skip.to_le_bytes());
    head.extend(RATE.to_le_bytes());
    head.extend([0, 0, 0]);
    head
}

/// Every packet in the order of its time, a picture before the sound of the
/// same moment.
fn blocks<'a>(movie: &Movie<'a>, keys: &[bool]) -> Vec<(u32, u8, bool, &'a [u8])> {
    let mut out: Vec<_> = movie
        .video
        .pictures
        .iter()
        .zip(keys)
        .map(|(p, &key)| (p.ms, VIDEO_TRACK, key, p.coded))
        .collect();
    if let Some(sound) = &movie.sound {
        let packets = sound.packets.iter().enumerate();
        out.extend(packets.map(|(at, p)| (Sound::ms(true, at), SOUND_TRACK, true, *p)));
    }
    out.sort_by_key(|&(ms, track, ..)| (ms, track));
    out
}

pub(super) fn write(movie: &Movie<'_>, header: &[u8], checked: &Checked) -> Result<Vec<u8>, Error> {
    // The time, whether a cue leads to it, and the blocks with their heads.
    let mut clusters: Vec<(u32, bool, Vec<u8>)> = Vec::new();
    for (ms, track, key, data) in blocks(movie, &checked.keys) {
        let starts = track == VIDEO_TRACK && key;
        if starts
            || clusters
                .last()
                .is_none_or(|&(from, ..)| ms - from > MOST_CLUSTER_MS)
        {
            let mut body = Vec::new();
            number(&mut body, TIME, ms.into());
            clusters.push((ms, starts, body));
        }
        let Some((from, _, body)) = clusters.last_mut() else {
            return Err(Error::Foreign("start"));
        };
        let after = u16::try_from(ms - *from).map_err(|_| Error::Limit)?;
        id(body, BLOCK);
        length(body, data.len() + 4);
        body.push(0x80 | track);
        body.extend(after.to_be_bytes());
        body.push(u8::from(key) << 7);
        body.extend(data);
    }
    let mut front = Vec::new();
    info(&mut front, movie.ms);
    tracks(&mut front, movie, header, checked.coded)?;
    let cued = clusters.iter().filter(|c| c.1).count();
    let mut mark = Vec::new();
    id(&mut mark, CUES);
    length(&mut mark, cued * CUE);
    let mut at = front.len() + mark.len() + cued * CUE;
    front.extend(mark);
    let mut body = Vec::new();
    for (ms, starts, cluster) in &clusters {
        if *starts {
            nest(&mut front, 0xBB, |out| {
                element(out, 0xB3, &ms.to_be_bytes());
                nest(out, 0xB7, |out| {
                    number(out, 0xF7, VIDEO_TRACK.into());
                    element(out, 0xF1, &(at as u64).to_be_bytes());
                });
            });
        }
        let before = body.len();
        element(&mut body, CLUSTER, cluster);
        at += body.len() - before;
    }
    let mut out = head();
    id(&mut out, SEGMENT);
    length(&mut out, front.len() + body.len());
    out.extend(front);
    out.extend(body);
    Ok(out)
}

/// The next element: its name and body.
fn next<'a>(cursor: &mut Cursor<'a>) -> Result<Option<(u32, &'a [u8])>, Error> {
    let Some(&first) = cursor.rest.first() else {
        return Ok(None);
    };
    let bytes = first.leading_zeros() as usize + 1;
    if bytes > 4 {
        return Err(Error::Foreign("element"));
    }
    let name = cursor
        .take(bytes)?
        .iter()
        .fold(0, |name, &byte| name << 8 | u32::from(byte));
    let &first = cursor.rest.first().ok_or(Error::Short)?;
    let bytes = first.leading_zeros() as usize + 1;
    if bytes > 8 {
        return Err(Error::Foreign("length"));
    }
    let marked = cursor
        .take(bytes)?
        .iter()
        .fold(0, |len, &byte| len << 8 | u64::from(byte));
    let len = usize::try_from(marked ^ 1 << (7 * bytes)).map_err(|_| Error::Limit)?;
    Ok(Some((name, cursor.take(len)?)))
}

/// A number. What does not fit comes out as another, and the file is not ours.
fn whole(body: &[u8]) -> u32 {
    body.iter()
        .fold(0, |number, &byte| number << 8 | u32::from(byte))
}

fn find(body: &[u8], name: u32) -> Result<&[u8], Error> {
    let mut cursor = Cursor { rest: body };
    while let Some((found, body)) = next(&mut cursor)? {
        if found == name {
            return Ok(body);
        }
    }
    Err(Error::Foreign("missing part"))
}

pub(super) fn read(file: &[u8]) -> Result<Movie<'_>, Error> {
    let segment = find(file, SEGMENT)?;
    let duration = find(find(segment, INFO)?, DURATION)?;
    let duration = f64::from_be_bytes(duration.try_into().map_err(|_| Error::Short)?);
    // What is no whole number comes out as another and is not the same file.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let ms = duration.clamp(0., f64::from(u32::MAX)) as u32;
    let mut entries = Cursor {
        rest: find(segment, TRACKS)?,
    };
    let (_, video) = next(&mut entries)?.ok_or(Error::Short)?;
    let header = find(video, PRIVATE)?.get(4..).ok_or(Error::Short)?;
    let picture = find(video, PICTURE)?;
    // None is none cut off; what is too large for the field is no cut of ours.
    let cut = |name| find(picture, name).map_or(0, whole);
    let mut sound = match next(&mut entries)? {
        None => None,
        Some((_, entry)) => {
            let head = find(entry, PRIVATE)?;
            let &[channels, low, high] = head.get(9..12).ok_or(Error::Short)? else {
                return Err(Error::Short);
            };
            Some(Sound {
                channels,
                skip: u16::from_le_bytes([low, high]),
                packets: Vec::new(),
            })
        }
    };
    let mut pictures = Vec::new();
    let mut parts = Cursor { rest: segment };
    while let Some((name, cluster)) = next(&mut parts)? {
        if name != CLUSTER {
            continue;
        }
        let from = whole(find(cluster, TIME)?);
        let mut blocks = Cursor { rest: cluster };
        while let Some((name, block)) = next(&mut blocks)? {
            if name != BLOCK {
                continue;
            }
            let (head, coded) = block.split_first_chunk::<4>().ok_or(Error::Short)?;
            let after = u16::from_be_bytes([head[1], head[2]]);
            match (head[0] & 127, &mut sound) {
                (VIDEO_TRACK, _) => pictures.push(Picture {
                    ms: from.saturating_add(after.into()),
                    coded,
                }),
                (SOUND_TRACK, Some(sound)) => sound.packets.push(coded),
                _ => return Err(Error::Foreign("track")),
            }
        }
    }
    Ok(Movie {
        video: Video {
            setup: Setup::Av1(header.to_vec()),
            pictures,
            cut: (cut(CUT_RIGHT), cut(CUT_BOTTOM)),
        },
        sound,
        ms,
    })
}
