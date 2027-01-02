//! From a file somebody chose to one they send: as good as the source looks,
//! as small as that allows, and never over the limit.
//!
//! It is made at the best quality at once, and its first seconds say whether
//! that fits. What does not fit loses a little quality first, down to where it
//! would begin to show, and after that size: a smaller sharp picture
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
    source::{self, Clip, Look, Part},
};

/// The quality a video has if there is room for it.
const BEST: u8 = 55;
/// Below this a smaller picture looks better.
const LEAST: u8 = 45;
/// The shorter sides a video is made smaller to.
const SHORT: [u32; 7] = [2160, 1440, 1080, 720, 540, 360, 240];
/// After so many milliseconds it is clear how much data a video needs.
const SURE: f64 = 2_000.;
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
    let clip = Clip::open(path)?;
    let look = clip.look();
    let bytes = source::open(path).and_then(|file| file.metadata());
    let bytes = bytes.map_or(u64::MAX, |about| about.len());
    let ms = order
        .ms
        .min(MOST_MS)
        .min(look.ms.saturating_sub(order.from));
    let mut work = Work {
        clip: &clip,
        from: order.from,
        ms,
        limit: order.limit,
        // No more than the source spends itself: more could not show more.
        source: bytes as f64 * f64::from(ms) / f64::from(look.ms),
        best: 0.,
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

/// What to do with pictures that need so many bytes as they are. `wanted`
/// may lower the quality only, `room` also the size.
fn choose(
    look: Look,
    (size, level): (Size, u8),
    needed: f64,
    wanted: f64,
    room: f64,
) -> Result<(Size, u8), Failed> {
    // A little room stays, as what is left of a video is not as the rest.
    let lower = |room: f64| f64::from(level) - levels(needed / (room * 0.94).max(1.));
    let enough = lower(wanted).max(f64::from(LEAST));
    // Always a step, or it would be made the same once more.
    let next = lower(room).min(enough).min(f64::from(level) - 1.);
    if next < f64::from(LEAST) && lower(room) >= f64::from(LEAST) {
        return Ok((size, LEAST));
    }
    step(look, size, next)
}

/// The largest size that does not need a level under [`LEAST`], if this
/// one would need `level`.
fn step(look: Look, size: Size, level: f64) -> Result<(Size, u8), Failed> {
    let smaller = SHORT
        .iter()
        .filter_map(|&short| look.fit(short))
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

struct Work<'a> {
    clip: &'a Clip,
    from: u32,
    ms: u32,
    limit: usize,
    source: f64,
    /// How far it has been.
    best: f32,
    told: &'a mut dyn FnMut(f32) -> bool,
}

/// Who makes the sound, beside the pictures.
#[derive(Clone, Copy)]
struct Hear<'a> {
    clip: &'a Clip,
    from: u32,
    ms: u32,
}

impl Hear<'_> {
    fn track(self, codec: Codec) -> Result<Option<Track>, Refused> {
        let look = self.clip.look();
        if look.channels == 0 {
            return Ok(None);
        }
        // The smallest picture there is: only what is heard matters here.
        let part = Part {
            size: look.fit(SHORT[6]).ok_or(Refused {
                what: "its form",
                code: 0,
            })?,
            from: self.from,
            ms: self.ms,
        };
        let mut source = self.clip.read(part)?;
        let mut samples = Vec::new();
        while source.sound(&mut samples)? {}
        if samples.iter().all(|s| *s == 0.) {
            return Ok(None);
        }
        sound::encode(codec, look.channels, &samples).map(Some)
    }
}

/// A stream with its times, before it becomes a file.
struct Coded {
    setup: Setup,
    pictures: Vec<(u32, Vec<u8>)>,
}

enum Stop {
    Failed(Failed),
    /// All of it would need about so many bytes, and that is too much.
    Over(f64),
}

impl From<Refused> for Stop {
    fn from(refused: Refused) -> Self {
        Self::Failed(refused.into())
    }
}

impl Work<'_> {
    fn with(&mut self, codec: Codec) -> Result<Made, Failed> {
        let look = self.clip.look();
        let size = look.fit(SHORT[0]).ok_or(Failed::Size)?;
        // What the sound takes is known before it is made. The pieces around
        // the packets are less than a hundredth, and 4 kB.
        let heard = f64::from(sound::bits(look.channels)) / 8000. * f64::from(self.ms) * 1.05;
        let room = (self.limit as f64 * 0.99 - 4096. - heard).max(0.);
        let wanted = room.min((self.source - heard).max(0.));
        let hear = Hear {
            clip: self.clip,
            from: self.from,
            ms: self.ms,
        };
        thread::scope(|scope| {
            let sound = scope.spawn(move || hear.track(codec));
            let (mut now, mut aim) = ((size, BEST), wanted);
            let mut coded = None;
            for _ in 0..TRIES {
                match self.whole(codec, now, aim, room) {
                    Ok(done) => {
                        coded = Some(done);
                        break;
                    }
                    Err(Stop::Failed(failed)) => return Err(failed),
                    Err(Stop::Over(needed)) => now = choose(look, now, needed, aim, room)?,
                }
                // What the source spends has had its say.
                aim = room;
            }
            let coded = coded.ok_or(Failed::Size)?;
            let sound = sound.join().map_err(|_| foreign())??;
            let file = self.file(&coded, now.0, sound.as_ref())?;
            if file.len() > self.limit {
                return Err(Failed::Size);
            }
            Ok(Made {
                file,
                codec,
                size: now.0,
                level: now.1,
            })
        })
    }

    fn config(&self, size: Size, aim: Aim) -> Config {
        Config {
            size,
            rate: self.clip.look().rate().round().max(1.) as u32,
            aim,
        }
    }

    /// All pictures, unless they turn out to need more than `aim`.
    fn whole(
        &mut self,
        codec: Codec,
        (size, level): (Size, u8),
        aim: f64,
        room: f64,
    ) -> Result<Coded, Stop> {
        let part = Part {
            size,
            from: self.from,
            ms: self.ms,
        };
        let config = self.config(size, Aim::Quality(level));
        let all = f64::from(self.ms);
        let (clip, told, best) = (self.clip, &mut *self.told, &mut self.best);
        code(clip, codec, part, config, &mut |read, coded, bytes| {
            let (coded, bytes) = (f64::from(coded), bytes as f64);
            if coded >= SURE && level > LEAST || bytes > room {
                // The further it is, the less the rest can change.
                let needed = bytes / (coded / all).clamp(0.02, 1.);
                let slack = 1. + 0.5 * (1. - coded / all).clamp(0., 1.);
                if needed > aim * slack || bytes > room {
                    return Err(Stop::Over(needed));
                }
            }
            // Made once more it does not begin again for who waits.
            *best = best.max((f64::from(read) / all) as f32);
            if told(*best) {
                Ok(())
            } else {
                Err(Stop::Failed(Failed::Stopped))
            }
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
/// picture how far it has read, how far it has coded and how many bytes that
/// is, and may end it.
fn code(
    clip: &Clip,
    codec: Codec,
    part: Part,
    config: Config,
    each: &mut dyn FnMut(u32, u32, usize) -> Result<(), Stop>,
) -> Result<Coded, Stop> {
    let (full, read) = sync_channel(AHEAD);
    let (back, empty) = sync_channel(AHEAD + 2);
    for _ in 0..AHEAD + 2 {
        let _ = back.send(Planes::new(part.size));
    }
    thread::scope(|scope| {
        let reader = scope.spawn(move || read_all(clip, part, &full, &empty));
        // Both take a while, so neither waits for the other.
        let read = read;
        let mut encoder = encode::open(codec, config)?;
        let (mut packets, mut first, mut kept) = (Vec::new(), None, Vec::new());
        let (mut far, mut bytes) = (0, 0);
        let mut keep = |packets: &mut Vec<Packet>| -> Result<(u32, usize), Stop> {
            for packet in packets.drain(..) {
                let setup = match &first {
                    Some(setup) => setup,
                    None => first.insert(Setup::find(codec, &packet.coded).map_err(|_| foreign())?),
                };
                let (coded, _) = setup.picture(&packet.coded).map_err(|_| foreign())?;
                bytes += coded.len();
                far = far.max(packet.ms);
                kept.push((packet.ms, coded));
            }
            Ok((far, bytes))
        };
        // Ends when the reader has read all or failed, and the reader when
        // nobody listens any more.
        let mut start = None;
        while let Ok((planes, ms)) = read.recv() {
            // The first picture of a part can come a little late.
            let start = *start.get_or_insert(ms);
            encoder.push(&planes, ms - start, ms == start, &mut packets)?;
            let _ = back.try_send(planes);
            let (far, bytes) = keep(&mut packets)?;
            each(ms, far, bytes)?;
        }
        reader.join().map_err(|_| foreign())??;
        encoder.finish(&mut packets)?;
        let (_, bytes) = keep(&mut packets)?;
        each(part.ms, part.ms, bytes)?;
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
    clip: &Clip,
    part: Part,
    full: &SyncSender<(Planes, u32)>,
    empty: &Receiver<Planes>,
) -> Result<(), Refused> {
    let mut source = clip.read(part)?;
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

    const LOOK: Look = Look {
        size: (3840, 2160),
        ms: 20_000,
        rate: 30.,
        channels: 2,
    };

    #[test]
    fn quality_gives_way_before_size_and_both_only_as_far_as_they_must() {
        let full = LOOK.fit(2160).unwrap();
        let chosen = |room: f64| {
            let (size, level) = choose(LOOK, (full, BEST), 40e6, room, room).unwrap();
            (size.high, level)
        };
        assert_eq!(chosen(25e6).0, 2160);
        assert!((45..55).contains(&chosen(25e6).1));
        let mut last = chosen(40e6);
        for room in (1..40).rev() {
            let now = chosen(f64::from(room) * 1e6);
            // Less room is never a larger picture, and no level is under the least.
            assert!(now.0 <= last.0 && now.1 >= LEAST, "{room}: {now:?}");
            last = now;
        }
        assert!(last.0 < 720);
        let none = choose(LOOK, (full, BEST), 40e6, 1e3, 1e3);
        assert_eq!(none, Err(Failed::Size));
    }

    #[test]
    fn a_source_that_spends_little_lowers_the_quality_but_never_the_size() {
        let full = LOOK.fit(2160).unwrap();
        let next = choose(LOOK, (full, BEST), 40e6, 1e6, 1e9).unwrap();
        assert_eq!(next, (full, LEAST));
    }

    #[test]
    fn what_came_out_too_large_is_made_smaller_each_time() {
        let mut now = (LOOK.fit(2160).unwrap(), BEST);
        for over in [1., 1.01, 1.5, 3.] {
            let next = choose(LOOK, now, 1e6 * over, 1e6, 1e6).unwrap();
            assert!(next.0.area() < now.0.area() || next.1 < now.1);
            now = next;
        }
    }
}
