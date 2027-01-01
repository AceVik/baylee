//! The file around the samples. A picture of ours is a colour item or track,
//! perhaps one of opacity beside it, and nothing else: no metadata, no second
//! picture, no spare bytes. Everything in its header follows from the frames,
//! so a reader writes the header again and wants the same bytes.

use super::{BAD, BOUNDS, allowed};
use crate::boxes::{Atom, Cursor, children, full, needed, only};
use crate::{Error, Sample, Sequence, Track};
use std::num::NonZeroU64;

const ALPHA: &[u8] = b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha\0";
/// BT.709 primaries, the sRGB curve, BT.601 weights, full range.
const COLOUR: &[u8] = b"nclx\0\x01\0\x0d\0\x06\x80";

/// How finely colour is kept beside brightness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chroma {
    /// None: opacity, or a grey picture.
    None,
    /// One sample for four pixels.
    Half,
    /// One for each.
    Full,
}

/// One track's samples, end to end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Samples {
    /// Each one's length.
    pub sizes: Vec<u32>,
    /// Those that need none before them, counted from one.
    pub starts: Vec<u32>,
    /// All their bytes.
    pub bytes: Vec<u8>,
}

impl Samples {
    /// Takes one temporal unit. The file marks where it ends itself, so the
    /// marker in front of it goes.
    ///
    /// # Errors
    /// A unit that is no frame, or a stream past four gigabytes.
    pub fn push(&mut self, unit: &[u8]) -> Result<(), Error> {
        let unit = unit.strip_prefix(&[0x12, 0]).unwrap_or(unit);
        self.note(unit)?;
        self.bytes.extend_from_slice(unit);
        Ok(())
    }

    /// Puts another stretch of the same track behind this one.
    pub fn extend(&mut self, next: &Self) {
        let before = u32::try_from(self.sizes.len()).unwrap_or(u32::MAX);
        self.sizes.extend(&next.sizes);
        self.starts
            .extend(next.starts.iter().map(|at| at.saturating_add(before)));
        self.bytes.extend_from_slice(&next.bytes);
    }

    /// Everything but the bytes.
    fn note(&mut self, unit: &[u8]) -> Result<(), Error> {
        let starts = check(unit)?;
        if !starts && self.sizes.is_empty() {
            return Err(BAD);
        }
        self.sizes.push(u32::try_from(unit.len()).map_err(|_| BAD)?);
        if starts {
            self.starts
                .push(u32::try_from(self.sizes.len()).map_err(|_| BAD)?);
        }
        Ok(())
    }
}

/// A picture before its bytes are laid out, and after they were read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Width and height.
    pub size: (u32, u32),
    /// How long each frame stands, in milliseconds. One frame stands for 0.
    pub times: Vec<u32>,
    /// How often the frames are shown, 0 for ever.
    pub plays: u32,
    /// The colour samples' resolution.
    pub chroma: Chroma,
}

impl Plan {
    /// One pass, in milliseconds.
    #[must_use]
    pub fn ms(&self) -> u32 {
        self.times.iter().fold(0, |sum, ms| sum.saturating_add(*ms))
    }

    /// The whole file.
    ///
    /// # Errors
    /// Samples that are not the plan's frames, or a picture not [`allowed`].
    pub fn write(&self, colour: &Samples, alpha: Option<&Samples>) -> Result<Vec<u8>, Error> {
        let frames = self.times.len();
        if !allowed(self.size.0, self.size.1, frames, self.ms())
            || colour.sizes.len() != frames
            || alpha.is_some_and(|alpha| alpha.sizes.len() != frames)
        {
            return Err(BAD);
        }
        let mut out = self.header(
            (colour, level(&colour.bytes)?),
            alpha
                .map(|alpha| Ok::<_, Error>((alpha, level(&alpha.bytes)?)))
                .transpose()?,
        )?;
        out.extend_from_slice(&colour.bytes);
        if let Some(alpha) = alpha {
            out.extend_from_slice(&alpha.bytes);
        }
        Ok(out)
    }
}

/// A picture's plan and where its samples lie.
#[derive(Clone, Debug)]
pub struct Picture {
    /// What it shows.
    pub plan: Plan,
    pub(super) colour: Track,
    pub(super) alpha: Option<Track>,
}

impl Picture {
    /// Reads any simple AVIF, for a file from the player's own disk.
    ///
    /// # Errors
    /// A file that is none, that is laid out in a way this reader does not
    /// know (tiles of a grid, several pictures), or larger than we send.
    pub fn read(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > BOUNDS.max_bytes {
            return Err(Error::TooLarge(bytes.len()));
        }
        let top = children(bytes)?;
        if let Some(movie) = only(&top, b"moov")? {
            return Self::moving(bytes, &top, movie);
        }
        let brand = needed(&top, b"ftyp", "brand")?.body;
        let names = brand.get(8..).unwrap_or_default();
        if !brand.starts_with(b"avif") && !names.as_chunks::<4>().0.contains(b"avif") {
            return Err(BAD);
        }
        Self::still(bytes, &top)
    }

    /// Reads a picture of ours that should show `size`, `frames` and `ms`.
    ///
    /// # Errors
    /// Anything that [`Plan::write`] would not have written for it.
    pub fn ours(bytes: &[u8], size: (u32, u32), frames: usize, ms: u32) -> Result<Self, Error> {
        if !allowed(size.0, size.1, frames, ms) {
            return Err(BAD);
        }
        let picture = Self::read(bytes)?;
        let plan = &picture.plan;
        if plan.size != size || plan.times.len() != frames || plan.ms() != ms {
            return Err(BAD);
        }
        let facts = |track: &Track| {
            let mut samples = Samples::default();
            for sample in &track.samples {
                samples.note(&bytes[sample.offset..sample.offset + sample.len])?;
            }
            let first = track.samples.first().ok_or(BAD)?;
            let level = level(&bytes[first.offset..first.offset + first.len])?;
            Ok::<_, Error>((samples, level))
        };
        let (colour, depth) = facts(&picture.colour)?;
        let alpha = picture.alpha.as_ref().map(facts).transpose()?;
        let alpha = alpha.as_ref().map(|(alpha, level)| (alpha, *level));
        let header = plan.header((&colour, depth), alpha)?;
        let alpha = alpha.iter().flat_map(|alpha| &alpha.0.sizes);
        let samples = colour.sizes.iter().chain(alpha);
        let length = samples.fold(header.len(), |sum, n| sum.saturating_add(*n as usize));
        if length != bytes.len() || !bytes.starts_with(&header) {
            return Err(BAD);
        }
        Ok(picture)
    }

    /// Whether a second track says what can be seen through.
    #[must_use]
    pub fn alpha(&self) -> bool {
        self.alpha.is_some()
    }

    fn moving(bytes: &[u8], top: &[Atom<'_>], movie: Atom<'_>) -> Result<Self, Error> {
        let sequence = Sequence::read(bytes, &BOUNDS)?;
        let track = sequence.colour;
        let atoms = children(movie.body)?;
        let mut plays = 1;
        let mut tracks = 0;
        for atom in atoms.iter().filter(|atom| &atom.kind == b"trak") {
            tracks += 1;
            let parts = children(atom.body)?;
            let (version, _, mut head) = full(needed(&parts, b"tkhd", "track")?.body)?;
            head.skip(if version == 1 { 16 } else { 8 }, "times")?;
            if head.u32("track")? != track.id || !sequence.repeats {
                continue;
            }
            head.skip(4, "reserved")?;
            let long = |at: &mut Cursor<'_>, wide| {
                Ok::<_, Error>(if wide {
                    at.u64("duration")?
                } else {
                    match at.u32("duration")? {
                        u32::MAX => u64::MAX,
                        n => n.into(),
                    }
                })
            };
            let all = long(&mut head, version == 1)?;
            let edits = children(needed(&parts, b"edts", "edits")?.body)?;
            let (version, _, mut edit) = full(needed(&edits, b"elst", "edit list")?.body)?;
            if edit.u32("edits")? != 1 {
                return Err(BAD);
            }
            let pass = long(&mut edit, version == 1)?;
            plays = match all {
                u64::MAX => 0,
                _ if pass == 0 => return Err(BAD),
                _ => u32::try_from(all.div_ceil(pass)).map_err(|_| BAD)?,
            };
        }
        if tracks != 1 + usize::from(sequence.alpha.is_some()) {
            return Err(BAD);
        }
        let chroma = match only(top, b"meta")? {
            Some(_) => chroma(&properties(&items(top)?)?),
            None => Chroma::Half,
        };
        let mut times = Vec::with_capacity(track.samples.len());
        for sample in &track.samples {
            let ms = sample.duration_ms(track.timescale);
            times.push(u32::try_from(ms).map_err(|_| BAD)?);
        }
        if let [only] = &mut *times {
            *only = 0;
        }
        Ok(Self {
            plan: Plan {
                size: (track.width, track.height),
                times,
                plays,
                chroma,
            },
            colour: track,
            alpha: sequence.alpha,
        })
    }

    fn still(bytes: &[u8], top: &[Atom<'_>]) -> Result<Self, Error> {
        let meta = items(top)?;
        let (version, _, mut primary) = full(needed(&meta, b"pitm", "primary")?.body)?;
        if version != 0 {
            return Err(BAD);
        }
        let colour = primary.u16("primary")?;
        let fields = properties(&meta)?;
        let mut size = None;
        for atom in fields.iter().filter(|atom| &atom.kind == b"ispe") {
            let (_, _, mut at) = full(atom.body)?;
            let dims = (at.u32("width")?, at.u32("height")?);
            if !BOUNDS.contains_frame(dims.0, dims.1)
                || size.replace(dims).is_some_and(|old| old != dims)
            {
                return Err(BAD);
            }
        }
        let (width, height) = size.ok_or(BAD)?;
        let alpha = opacity(&meta, colour)?;
        let data = needed(top, b"mdat", "picture")?.body.as_ptr_range();
        let (version, _, mut at) = full(needed(&meta, b"iloc", "locations")?.body)?;
        let layout = at.u16("layout")?;
        let count = at.u16("items")?;
        if version != 0 || !matches!(layout, 0x4400 | 0x4440 | 0x0440) || !(1..=64).contains(&count)
        {
            return Err(BAD);
        }
        let (mut picture, mut mask) = (None, None);
        for _ in 0..count {
            let id = at.u16("item")?;
            if at.u16("source")? != 0 {
                return Err(BAD);
            }
            let base = if layout & 0xf0 == 0 {
                0
            } else {
                at.u32("base")?
            };
            if at.u16("extents")? != 1 {
                return Err(BAD);
            }
            let more = if layout & 0xf000 == 0 {
                0
            } else {
                at.u32("offset")?
            };
            let offset = base.checked_add(more).ok_or(BAD)? as usize;
            let len = at.u32("size")? as usize;
            let end = offset.checked_add(len).ok_or(BAD)?;
            let sample = bytes.get(offset..end).ok_or(BAD)?.as_ptr_range();
            if len == 0 || sample.start < data.start || sample.end > data.end {
                return Err(BAD);
            }
            let track = Track {
                id: id.into(),
                width,
                height,
                timescale: NonZeroU64::MIN,
                total_ticks: 0,
                samples: vec![Sample {
                    offset,
                    len,
                    start_ticks: 0,
                    duration_ticks: 0,
                }],
            };
            let place = match id {
                _ if id == colour => &mut picture,
                _ if Some(id) == alpha => &mut mask,
                _ => continue,
            };
            if place.replace(track).is_some() {
                return Err(BAD);
            }
        }
        if alpha.is_some() != mask.is_some() {
            return Err(BAD);
        }
        Ok(Self {
            plan: Plan {
                size: (width, height),
                times: vec![0],
                plays: 1,
                chroma: chroma(&fields),
            },
            colour: picture.ok_or(BAD)?,
            alpha: mask,
        })
    }
}

fn items<'a>(top: &[Atom<'a>]) -> Result<Vec<Atom<'a>>, Error> {
    children(full(needed(top, b"meta", "metadata")?.body)?.2.rest())
}

fn properties<'a>(meta: &[Atom<'a>]) -> Result<Vec<Atom<'a>>, Error> {
    let properties = children(needed(meta, b"iprp", "properties")?.body)?;
    children(needed(&properties, b"ipco", "container")?.body)
}

/// The first decoder configuration's: the primary picture's in every file
/// that the strict reader lets through. A looser file's frames say it again.
fn chroma(fields: &[Atom<'_>]) -> Chroma {
    let config = fields.iter().find(|atom| &atom.kind == b"av1C");
    match config.and_then(|atom| atom.body.get(2)) {
        Some(bits) if bits & 0x1c == 0 => Chroma::Full,
        Some(bits) if bits & 0x10 != 0 => Chroma::None,
        _ => Chroma::Half,
    }
}

fn opacity(meta: &[Atom<'_>], colour: u16) -> Result<Option<u16>, Error> {
    let Some(references) = only(meta, b"iref")? else {
        return Ok(None);
    };
    let (version, _, links) = full(references.body)?;
    let Some(link) = only(&children(links.rest())?, b"auxl")? else {
        return Ok(None);
    };
    let mut at = Cursor::new(link.body);
    let id = at.u16("opacity")?;
    if version != 0 || id == colour || at.u16("references")? != 1 || at.u16("target")? != colour {
        return Err(BAD);
    }
    Ok(Some(id))
}

/// One temporal unit as our encoder makes it: a frame, its length the rest of
/// the sample, and before one that stands alone a sequence header. Says
/// whether there was one.
fn check(unit: &[u8]) -> Result<bool, Error> {
    let starts = unit.first() == Some(&0x0a);
    let frame = if starts { part(unit, 0x0a)?.1 } else { unit };
    let (frame, rest) = part(frame, 0x32)?;
    if frame.is_empty() || !rest.is_empty() {
        return Err(BAD);
    }
    Ok(starts)
}

/// The open bitstream unit in front, which has to be of this kind, and what
/// follows it.
fn part(bytes: &[u8], kind: u8) -> Result<(&[u8], &[u8]), Error> {
    let mut rest = bytes.strip_prefix(&[kind]).ok_or(BAD)?;
    let mut len = 0u64;
    for shift in (0..56).step_by(7) {
        let (&byte, tail) = rest.split_first().ok_or(BAD)?;
        rest = tail;
        len |= u64::from(byte & 127) << shift;
        if byte < 128 {
            let len = usize::try_from(len).map_err(|_| BAD)?;
            return rest.split_at_checked(len).ok_or(BAD);
        }
    }
    Err(BAD)
}

/// The profile and level a stream states in its first sequence header (AV1
/// §5.5.1), as the second byte of `av1C` holds them.
fn level(stream: &[u8]) -> Result<u8, Error> {
    let header = part(stream, 0x0a)?.0;
    let bits = header
        .iter()
        .take(8)
        .fold(0u64, |bits, byte| bits << 8 | u64::from(*byte));
    let bits = bits << (8 * (8 - header.len().min(8)));
    let take = |at: u32, n: u32| (bits >> (64 - at - n) & ((1 << n) - 1)) as u8;
    let reduced = take(4, 1) == 1;
    // No timing, and one operating point.
    if header.len() < 4 || !reduced && (take(5, 1) != 0 || take(7, 5) != 0) {
        return Err(BAD);
    }
    Ok(take(0, 3) << 5 | take(if reduced { 5 } else { 24 }, 5))
}

/// A track's samples and its `av1C` byte.
type Facts<'a> = (&'a Samples, u8);

#[derive(Default)]
struct Writer {
    bytes: Vec<u8>,
    /// Places that name a track's first sample, and whether it is opacity's.
    offsets: Vec<(usize, bool)>,
}

impl Writer {
    fn put(&mut self, bytes: &[u8]) {
        self.bytes.extend_from_slice(bytes);
    }
    fn short(&mut self, n: u16) {
        self.put(&n.to_be_bytes());
    }
    fn word(&mut self, n: u32) {
        self.put(&n.to_be_bytes());
    }
    fn long(&mut self, n: u64) {
        self.put(&n.to_be_bytes());
    }
    fn offset(&mut self, alpha: bool) {
        self.offsets.push((self.bytes.len(), alpha));
        self.word(0);
    }
    fn atom(&mut self, kind: [u8; 4], body: impl FnOnce(&mut Self)) {
        let start = self.bytes.len();
        self.word(0);
        self.put(&kind);
        body(self);
        // Fixed fields and tables of at most `MAX_FRAMES` entries.
        let len = u32::try_from(self.bytes.len() - start).unwrap_or(u32::MAX);
        self.bytes[start..start + 4].copy_from_slice(&len.to_be_bytes());
    }
    fn full(&mut self, kind: [u8; 4], flags: u32, body: impl FnOnce(&mut Self)) {
        self.atom(kind, |w| {
            w.word(flags);
            body(w);
        });
    }
    fn handler(&mut self, alpha: bool) {
        self.full(*b"hdlr", 0, |w| {
            w.word(0);
            w.put(if alpha { b"auxv" } else { b"pict" });
            w.put(&[0; 13]);
        });
    }
    fn matrix(&mut self) {
        for n in [65536, 0, 0, 0, 65536, 0, 0, 0, 1 << 30] {
            self.word(n);
        }
    }
}

impl Plan {
    fn header(&self, colour: Facts<'_>, alpha: Option<Facts<'_>>) -> Result<Vec<u8>, Error> {
        let total = |sizes: &[u32]| {
            let sum = sizes.iter().try_fold(0u32, |sum, n| sum.checked_add(*n));
            sum.ok_or(Error::OutOfBounds("samples"))
        };
        let moving = self.times.len() > 1;
        let first = total(&colour.0.sizes)?;
        let payload = first
            .checked_add(alpha.map_or(Ok(0), |alpha| total(&alpha.0.sizes))?)
            .and_then(|n| n.checked_add(8))
            .ok_or(Error::OutOfBounds("samples"))?;
        let mut w = Writer::default();
        w.atom(*b"ftyp", |w| {
            if moving {
                w.put(b"avis\0\0\0\0avismsf1iso8");
            } else {
                w.put(b"avif\0\0\0\0");
            }
            w.put(b"avifmif1miaf");
        });
        self.meta(&mut w, colour, alpha);
        if moving {
            self.movie(&mut w, colour, alpha);
        }
        w.word(payload);
        w.put(b"mdat");
        let start = u32::try_from(w.bytes.len()).map_err(|_| BAD)?;
        start.checked_add(payload).ok_or(BAD)?;
        for (at, alpha) in w.offsets {
            let offset = if alpha { start + first } else { start };
            w.bytes[at..at + 4].copy_from_slice(&offset.to_be_bytes());
        }
        Ok(w.bytes)
    }

    /// `av1C`: ten bits always.
    fn config(&self, w: &mut Writer, level: u8, alpha: bool) {
        let shape = match self.chroma {
            _ if alpha => 0x5c,
            Chroma::None => 0x5c,
            Chroma::Half => 0x4c,
            Chroma::Full => 0x40,
        };
        w.atom(*b"av1C", |w| w.put(&[0x81, level, shape, 0]));
    }

    fn meta(&self, w: &mut Writer, colour: Facts<'_>, alpha: Option<Facts<'_>>) {
        let count = if alpha.is_some() { 2 } else { 1 };
        w.full(*b"meta", 0, |w| {
            w.handler(false);
            w.full(*b"pitm", 0, |w| w.short(1));
            w.full(*b"iloc", 0, |w| {
                w.short(0x4400);
                w.short(count);
                for (id, facts) in (1..).zip([Some(colour), alpha].into_iter().flatten()) {
                    w.short(id);
                    w.short(0);
                    w.short(1);
                    w.offset(id == 2);
                    w.word(facts.0.sizes.first().copied().unwrap_or_default());
                }
            });
            w.full(*b"iinf", 0, |w| {
                w.short(count);
                for id in 1..=count {
                    w.full(*b"infe", 2 << 24, |w| {
                        w.short(id);
                        w.short(0);
                        w.put(b"av01\0");
                    });
                }
            });
            if count == 2 {
                w.full(*b"iref", 0, |w| {
                    w.atom(*b"auxl", |w| w.put(&[0, 2, 0, 1, 0, 1]));
                });
            }
            w.atom(*b"iprp", |w| {
                w.atom(*b"ipco", |w| {
                    w.full(*b"ispe", 0, |w| {
                        w.word(self.size.0);
                        w.word(self.size.1);
                    });
                    w.full(*b"pixi", 0, |w| w.put(&[3, 10, 10, 10]));
                    self.config(w, colour.1, false);
                    w.atom(*b"colr", |w| w.put(COLOUR));
                    if let Some(alpha) = alpha {
                        w.full(*b"pixi", 0, |w| w.put(&[1, 10]));
                        self.config(w, alpha.1, true);
                        w.full(*b"auxC", 0, |w| w.put(ALPHA));
                    }
                });
                w.full(*b"ipma", 0, |w| {
                    w.word(count.into());
                    w.put(&[0, 1, 4, 1, 2, 0x83, 4]);
                    if count == 2 {
                        w.put(&[0, 2, 4, 1, 5, 0x86, 7]);
                    }
                });
            });
        });
    }

    fn movie(&self, w: &mut Writer, colour: Facts<'_>, alpha: Option<Facts<'_>>) {
        let pass = self.ms();
        let all = match self.plays {
            0 => u64::MAX,
            plays => u64::from(pass) * u64::from(plays),
        };
        w.atom(*b"moov", |w| {
            w.full(*b"mvhd", 1 << 24, |w| {
                w.put(&[0; 16]);
                w.word(1000);
                w.long(all);
                w.word(65536);
                w.short(256);
                w.put(&[0; 10]);
                w.matrix();
                w.put(&[0; 24]);
                w.word(3);
            });
            for (id, facts) in (1..).zip([Some(colour), alpha].into_iter().flatten()) {
                self.track(w, id, facts, pass, all);
            }
        });
    }

    fn track(&self, w: &mut Writer, id: u32, facts: Facts<'_>, pass: u32, all: u64) {
        let alpha = id == 2;
        w.atom(*b"trak", |w| {
            w.full(*b"tkhd", (1 << 24) | 3, |w| {
                w.put(&[0; 16]);
                w.word(id);
                w.word(0);
                w.long(all);
                w.put(&[0; 16]);
                w.matrix();
                w.word(self.size.0 << 16);
                w.word(self.size.1 << 16);
            });
            if self.plays != 1 {
                w.atom(*b"edts", |w| {
                    w.full(*b"elst", (1 << 24) | 1, |w| {
                        w.word(1);
                        w.long(pass.into());
                        w.long(0);
                        w.word(65536);
                    });
                });
            }
            if alpha {
                w.atom(*b"tref", |w| w.atom(*b"auxl", |w| w.word(1)));
            }
            w.atom(*b"mdia", |w| {
                w.full(*b"mdhd", 0, |w| {
                    w.long(0);
                    w.word(1000);
                    w.word(pass);
                    w.word(0x55c4_0000);
                });
                w.handler(alpha);
                w.atom(*b"minf", |w| {
                    w.full(*b"vmhd", 1, |w| w.long(0));
                    w.atom(*b"dinf", |w| {
                        w.full(*b"dref", 0, |w| {
                            w.word(1);
                            w.full(*b"url ", 1, |_| ());
                        });
                    });
                    self.table(w, alpha, facts);
                });
            });
        });
    }

    fn table(&self, w: &mut Writer, alpha: bool, (samples, level): Facts<'_>) {
        let number = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let count = number(samples.sizes.len());
        let side = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
        w.atom(*b"stbl", |w| {
            w.full(*b"stsd", 0, |w| {
                w.word(1);
                w.atom(*b"av01", |w| {
                    w.long(1);
                    w.put(&[0; 16]);
                    w.short(side(self.size.0));
                    w.short(side(self.size.1));
                    w.word(72 << 16);
                    w.word(72 << 16);
                    w.word(0);
                    w.short(1);
                    w.put(&[0; 32]);
                    w.short(24);
                    w.short(u16::MAX);
                    self.config(w, level, alpha);
                    if alpha {
                        w.full(*b"auxi", 0, |w| w.put(ALPHA));
                    } else {
                        w.atom(*b"colr", |w| w.put(COLOUR));
                    }
                });
            });
            w.full(*b"stts", 0, |w| {
                w.word(count);
                for ms in &self.times {
                    w.word(1);
                    w.word(*ms);
                }
            });
            w.full(*b"stss", 0, |w| {
                w.word(number(samples.starts.len()));
                for at in &samples.starts {
                    w.word(*at);
                }
            });
            w.full(*b"stsc", 0, |w| {
                w.word(1);
                w.word(1);
                w.word(count);
                w.word(1);
            });
            w.full(*b"stsz", 0, |w| {
                w.word(0);
                w.word(count);
                for len in &samples.sizes {
                    w.word(*len);
                }
            });
            w.full(*b"stco", 0, |w| {
                w.word(1);
                w.offset(alpha);
            });
        });
    }
}
