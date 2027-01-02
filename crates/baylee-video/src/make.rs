//! From a file somebody chose to one they send: as good as the source looks,
//! as small as that allows, and never over the limit.
//!
//! A few short excerpts say how much data the video needs for the quality it
//! should have. What does not fit then loses a little quality first, down to
//! where it would begin to show, and after that size: a smaller sharp picture
//! is better than a large smeared one, and a large one with a little less
//! data is better than a small one. Its pace is never touched.

use std::{
    path::Path,
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    thread,
};

use crate::{
    Codec, Movie, Planes, Setup, Size, Video,
    encode::{self, Aim, Config, Packet, Refused},
    file::{MOST_MS, Picture},
    sound::{self, Track},
    source::{self, Look, Part},
};

/// The quality a video has if there is room for it.
const BEST: u8 = 55;
/// Below this a smaller picture looks better.
const LEAST: u8 = 45;
/// The shorter sides a video is made smaller to.
const SHORT: [u32; 7] = [2160, 1440, 1080, 720, 540, 360, 240];
/// How long an excerpt is, in milliseconds. Each starts with a whole picture,
/// so a short one would say too much.
const EXCERPT: u32 = 1_500;
/// Pictures on the way from the reader to the encoder.
const AHEAD: usize = 4;
/// Ten levels more need about this many times the data.
const TEN_LEVELS: f64 = 2.2;
/// How often a video that came out too large is made again.
const TRIES: usize = 5;

/// What is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    /// From where in the source, in milliseconds.
    pub from: u32,
    /// For how long.
    pub ms: u32,
    /// The file's most bytes.
    pub limit: usize,
}

/// Why nothing was made.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Failed {
    /// The system could not read or make it.
    #[error(transparent)]
    Refused(#[from] Refused),
    /// No picture of any size fits.
    #[error("the video does not fit")]
    Size,
    /// It was called off.
    #[error("called off")]
    Stopped,
}

/// What was made.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    /// The file.
    pub file: Vec<u8>,
    /// The kind of its pictures.
    pub codec: Codec,
    /// Their size.
    pub size: Size,
    /// The level of quality they were made with.
    pub level: u8,
}

/// Makes the video. `told` hears how far it is, from 0 to 1, and says whether
/// to go on.
///
/// # Errors
///
/// See [`Failed`].
pub fn make(path: &Path, order: Order, told: &mut dyn FnMut(f32) -> bool) -> Result<Made, Failed> {
    let look = source::look(path)?;
    let bytes = path.metadata().map_or(u64::MAX, |m| m.len());
    let ms = order
        .ms
        .min(MOST_MS)
        .min(look.ms.saturating_sub(order.from));
    let mut work = Work {
        path,
        look,
        from: order.from,
        ms,
        limit: order.limit,
        // No more than the source spends itself: more could not show more.
        source: bytes as f64 * f64::from(ms) / f64::from(look.ms),
        told,
    };
    let mut last = Refused {
        what: "any encoder",
        code: 0,
    };
    for codec in [Codec::Av1, Codec::H265, Codec::H264] {
        match work.with(codec) {
            // The next may do better where this machine has none of these.
            Err(Failed::Refused(refused)) => last = refused,
            done => return done,
        }
    }
    Err(last.into())
}

/// By how many levels the quality falls when there is so many times too much.
fn levels(times: f64) -> f64 {
    10. * times.ln() / TEN_LEVELS.ln()
}

struct Work<'a> {
    path: &'a Path,
    look: Look,
    from: u32,
    ms: u32,
    limit: usize,
    source: f64,
    told: &'a mut dyn FnMut(f32) -> bool,
}

/// A stream with its times, before it becomes a file.
struct Coded {
    setup: Setup,
    pictures: Vec<(u32, Vec<u8>)>,
}

impl Coded {
    fn len(&self) -> usize {
        self.pictures.iter().map(|p| p.1.len()).sum()
    }
}

enum Stop {
    Failed(Failed),
    /// The pictures up to here, in parts of all, took more than all may.
    Over(f64),
}

impl From<Refused> for Stop {
    fn from(refused: Refused) -> Self {
        Self::Failed(refused.into())
    }
}

impl Work<'_> {
    fn with(&mut self, codec: Codec) -> Result<Made, Failed> {
        // Nothing is read before it is clear that there is an encoder.
        let size = self.look.fit(SHORT[0]).ok_or(Failed::Size)?;
        drop(encode::open(codec, self.config(size, Aim::Quality(BEST)))?);
        let sound = self.sound(codec)?;
        let heard = sound.as_ref().map_or(0, Track::len);
        // The pieces around the packets: less than a hundredth, and 4 kB.
        let room = (self.limit as f64 * 0.99 - 4096. - heard as f64).max(0.);
        let needed = self.needed(codec, size)?;
        let wanted = room.min((self.source - heard as f64).max(0.));
        let (mut size, mut level) = self.choose(size, needed, wanted, room)?;
        for _ in 0..TRIES {
            match self.whole(codec, size, level, room) {
                Ok(coded) => {
                    let file = self.file(&coded, size, sound.as_ref())?;
                    if file.len() <= self.limit {
                        return Ok(Made {
                            file,
                            codec,
                            size,
                            level,
                        });
                    }
                    (size, level) = self.less(size, level, 1.)?;
                }
                Err(Stop::Over(part)) => (size, level) = self.less(size, level, part)?,
                Err(Stop::Failed(failed)) => return Err(failed),
            }
        }
        Err(Failed::Size)
    }

    fn config(&self, size: Size, aim: Aim) -> Config {
        Config {
            size,
            rate: self.look.rate().round().max(1.) as u32,
            aim,
        }
    }

    fn sound(&self, codec: Codec) -> Result<Option<Track>, Refused> {
        if self.look.channels == 0 {
            return Ok(None);
        }
        // The smallest picture there is: only what is heard matters here.
        let part = Part {
            size: self.look.fit(SHORT[6]).ok_or(Refused {
                what: "its form",
                code: 0,
            })?,
            from: self.from,
            ms: self.ms,
        };
        let mut source = source::open(self.path, part)?;
        let mut samples = Vec::new();
        while source.sound(&mut samples)? {}
        if samples.iter().all(|s| *s == 0.) {
            return Ok(None);
        }
        sound::encode(codec, self.look.channels, &samples).map(Some)
    }

    /// How many bytes all pictures need at the best quality.
    fn needed(&mut self, codec: Codec, size: Size) -> Result<f64, Failed> {
        if self.ms <= 3 * EXCERPT {
            return Ok(0.);
        }
        let (mut bytes, mut ms) = (0, 0);
        for at in [1, 5, 8] {
            let from = self.from + (self.ms - EXCERPT) / 9 * at;
            let part = Part {
                size,
                from,
                ms: EXCERPT,
            };
            let config = self.config(size, Aim::Quality(BEST));
            let coded = self.code(codec, part, config, &mut |_, _| Ok(()))?;
            bytes += coded.len();
            ms += EXCERPT;
            if !(self.told)(0.) {
                return Err(Failed::Stopped);
            }
        }
        // A little too much, as each excerpt begins with a whole picture.
        Ok(bytes as f64 / f64::from(ms) * f64::from(self.ms))
    }

    /// The best that fits. `wanted` may lower the quality only, `room` also
    /// the size.
    fn choose(
        &self,
        size: Size,
        needed: f64,
        wanted: f64,
        room: f64,
    ) -> Result<(Size, u8), Failed> {
        if needed <= 0. {
            return Ok((size, BEST));
        }
        // A little room stays, as excerpts are not the whole.
        let level = |room: f64| f64::from(BEST) - levels(needed / (room * 0.94).max(1.));
        let (fits, enough) = (level(room), level(wanted).max(f64::from(LEAST)));
        self.step(size, fits.min(enough))
    }

    /// The next step down when `part` of the pictures already took all the room.
    fn less(&self, size: Size, level: u8, part: f64) -> Result<(Size, u8), Failed> {
        self.step(size, f64::from(level) - levels(1. / part.max(0.02)) - 1.)
    }

    /// The largest size that does not need a level under [`LEAST`], if this
    /// one would need `level`.
    fn step(&self, size: Size, level: f64) -> Result<(Size, u8), Failed> {
        let smaller = SHORT
            .iter()
            .filter_map(|&short| self.look.fit(short))
            .filter(|s| s.area() < size.area());
        std::iter::once(size)
            .chain(smaller)
            .find_map(|to| {
                // Smaller pictures need more data for each of their pixels.
                let share = (to.area() as f64 / size.area() as f64).powf(0.8);
                let level = level - levels(share);
                (level >= f64::from(LEAST)).then(|| (to, level.min(f64::from(BEST)) as u8))
            })
            .ok_or(Failed::Size)
    }

    fn whole(&mut self, codec: Codec, size: Size, level: u8, room: f64) -> Result<Coded, Stop> {
        let part = Part {
            size,
            from: self.from,
            ms: self.ms,
        };
        let config = self.config(size, Aim::Quality(level));
        let all = f64::from(self.ms);
        let (path, told) = (self.path, &mut *self.told);
        code(path, codec, part, config, &mut |ms, bytes| {
            let part = f64::from(ms) / all;
            if bytes as f64 > room {
                Err(Stop::Over(part))
            } else if told(part as f32) {
                Ok(())
            } else {
                Err(Stop::Failed(Failed::Stopped))
            }
        })
    }

    fn code(
        &self,
        codec: Codec,
        part: Part,
        config: Config,
        each: &mut dyn FnMut(u32, usize) -> Result<(), Stop>,
    ) -> Result<Coded, Failed> {
        code(self.path, codec, part, config, each).map_err(|stop| match stop {
            Stop::Failed(failed) => failed,
            Stop::Over(_) => Failed::Size,
        })
    }

    fn file(&self, coded: &Coded, size: Size, sound: Option<&Track>) -> Result<Vec<u8>, Failed> {
        let unusable = |_| Refused {
            what: "what it made",
            code: 0,
        };
        let made = coded.setup.shape().map_err(unusable)?.size;
        let cut = made
            .0
            .checked_sub(size.wide)
            .zip(made.1.checked_sub(size.high));
        let last = coded.pictures.iter().map(|p| p.0).max().unwrap_or(0);
        let movie = Movie {
            video: Video {
                setup: coded.setup.clone(),
                pictures: coded
                    .pictures
                    .iter()
                    .map(|(ms, coded)| Picture { ms: *ms, coded })
                    .collect(),
                cut: cut.ok_or(crate::Error::Foreign("size")).map_err(unusable)?,
            },
            sound: sound.map(Track::sound),
            ms: self.ms.max(last + 1),
        };
        Ok(movie.write().map_err(unusable)?)
    }
}

/// Reads on one thread and encodes on this one. `each` hears after every
/// picture how far it is and how many bytes there are.
fn code(
    path: &Path,
    codec: Codec,
    part: Part,
    config: Config,
    each: &mut dyn FnMut(u32, usize) -> Result<(), Stop>,
) -> Result<Coded, Stop> {
    let mut encoder = encode::open(codec, config)?;
    let (full, read) = sync_channel(AHEAD);
    let (back, empty) = sync_channel(AHEAD + 2);
    for _ in 0..AHEAD + 2 {
        let _ = back.send(Planes::new(part.size));
    }
    thread::scope(|scope| {
        let reader = scope.spawn(move || read_all(path, part, &full, &empty));
        let (mut packets, mut first, mut kept, mut bytes) = (Vec::new(), None, Vec::new(), 0);
        let mut keep = |packets: &mut Vec<Packet>| -> Result<usize, Stop> {
            for packet in packets.drain(..) {
                let setup = match &first {
                    Some(setup) => setup,
                    None => first.insert(Setup::find(codec, &packet.coded).map_err(|_| foreign())?),
                };
                let (coded, _) = setup.picture(&packet.coded).map_err(|_| foreign())?;
                bytes += coded.len();
                kept.push((packet.ms, coded));
            }
            Ok(bytes)
        };
        // Ends when the reader has read all or failed, and the reader when
        // nobody listens any more.
        let read = read;
        let mut start = None;
        while let Ok((planes, ms)) = read.recv() {
            // The first picture of a part can come a little late.
            let start = *start.get_or_insert(ms);
            encoder.push(&planes, ms - start, ms == start, &mut packets)?;
            let _ = back.try_send(planes);
            let bytes = keep(&mut packets)?;
            each(ms, bytes)?;
        }
        reader.join().map_err(|_| foreign())??;
        encoder.finish(&mut packets)?;
        let bytes = keep(&mut packets)?;
        each(part.ms, bytes)?;
        Ok(Coded {
            setup: first.ok_or_else(foreign)?,
            pictures: kept,
        })
    })
}

fn foreign() -> Refused {
    Refused {
        what: "what it made",
        code: 0,
    }
}

fn read_all(
    path: &Path,
    part: Part,
    full: &SyncSender<(Planes, u32)>,
    empty: &Receiver<Planes>,
) -> Result<(), Refused> {
    let mut source = source::open(path, part)?;
    while let Ok(mut planes) = empty.recv() {
        let Some(ms) = source.picture(&mut planes)? else {
            break;
        };
        if full.send((planes, ms)).is_err() {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work(told: &mut dyn FnMut(f32) -> bool) -> Work<'_> {
        Work {
            path: Path::new(""),
            look: Look {
                size: (3840, 2160),
                ms: 20_000,
                rate: 30.,
                channels: 2,
            },
            from: 0,
            ms: 20_000,
            limit: 0,
            source: 0.,
            told,
        }
    }

    #[test]
    fn quality_gives_way_before_size_and_both_only_as_far_as_they_must() {
        let told = &mut |_| true;
        let work = work(told);
        let full = work.look.fit(2160).unwrap();
        let chosen = |room: f64| {
            let (size, level) = work.choose(full, 40e6, 1e9, room).unwrap();
            (size.high, level)
        };
        assert_eq!(chosen(1e9), (2160, 55));
        assert_eq!(chosen(25e6).0, 2160);
        assert!((45..55).contains(&chosen(25e6).1));
        let mut last = chosen(1e9);
        for room in (1..40).rev() {
            let now = chosen(f64::from(room) * 1e6);
            // Less room is never a larger picture, and no level is under the least.
            assert!(now.0 <= last.0 && now.1 >= LEAST, "{room}: {now:?}");
            last = now;
        }
        assert!(last.0 < 720);
        assert_eq!(work.choose(full, 40e6, 1e9, 1e3), Err(Failed::Size));
    }

    #[test]
    fn a_source_that_spends_little_lowers_the_quality_but_never_the_size() {
        let told = &mut |_| true;
        let work = work(told);
        let full = work.look.fit(2160).unwrap();
        let (size, level) = work.choose(full, 40e6, 1e6, 1e9).unwrap();
        assert_eq!((size, level), (full, LEAST));
    }

    #[test]
    fn what_came_out_too_large_is_made_smaller_each_time() {
        let told = &mut |_| true;
        let work = work(told);
        let mut now = (work.look.fit(2160).unwrap(), BEST);
        for part in [1., 0.9, 0.5] {
            let next = work.less(now.0, now.1, part).unwrap();
            assert!(next.0.area() < now.0.area() || next.1 < now.1);
            now = next;
        }
    }
}
