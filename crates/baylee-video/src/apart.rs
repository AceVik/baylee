//! Reading, making and playing videos in a process of its own.
//!
//! On a desktop the client starts its own executable again as
//! `--chat-video`. That process gets one order on its standard input, and with
//! it either the path of a file its player chose or the bytes of one somebody
//! else sent. It answers with pixels and sound, or with a finished file. A file
//! that makes a decoder fail, hang or ask for all the memory there is costs
//! that process, and the client shows that the video could not be read.
//!
//! Before it reads a file it gives its rights away: see `cage`. What comes
//! back is checked as if somebody else had written it: every length
//! before anything is set aside for it, every size against what was asked for,
//! and a finished file by the reader that a friend's client would use.
//!
//! Answers are a kind, a length and that many bytes. After the order the other
//! way carries words of nine bytes: a kind and two numbers. Pictures that play
//! lie in memory both sides see, where there is such a thing: see `memory`.
//! The pictures of a call come that way as well, each behind a word of its
//! own: see [`Scene`].

mod cage;
mod live;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod memory;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[path = "apart/no_memory.rs"]
mod memory;
mod serve;
mod show;
mod side;
#[cfg(test)]
mod tests;

use std::{
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use serde::{Deserialize, Serialize};

#[cfg(windows)]
pub(crate) use cage::handed;

use crate::{
    Movie,
    file::{MOST_MS, MOST_SIDE},
    live::read::Fate,
    view,
};

pub use live::Scene;
pub use serve::helper_if_asked;
pub use show::{Picture, Show, look, made, stills};
pub use side::Place;

/// Starts this executable again as the process that reads videos.
pub const FLAG: &str = "--chat-video";

/// The most an order has: a path, and a few numbers.
const MOST_ORDER: usize = 64 << 10;
/// The most a received file has.
const MOST_FILE: usize = 64 << 20;
/// How long the next answer may take: the first look into a large file on a
/// slow disk, or a second of video on a slow processor.
const PATIENCE: Duration = Duration::from_secs(40);
/// Samples of the tiny preview, four by three pixels.
pub const PREVIEW: usize = 36;

/// What is asked for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    /// What a chosen file says about itself, and so many pictures from all
    /// along it, each at most `high` pixels high.
    Look {
        /// Where it is.
        path: PathBuf,
        /// How many pictures.
        count: u32,
        /// Their height at most.
        high: u32,
    },
    /// A part of a chosen file, played.
    Watch {
        /// Where it is.
        path: PathBuf,
        /// Where the part starts, in milliseconds.
        from: u32,
        /// How long it is.
        ms: u32,
        /// What its pictures have to fit into.
        room: (u32, u32),
    },
    /// That part as a video to send.
    Make {
        /// Where it is.
        path: PathBuf,
        /// What is made of it.
        from: u32,
        /// How long it is.
        ms: u32,
        /// The file's most bytes.
        limit: u32,
    },
    /// A received video, played. Its bytes follow the order.
    Play {
        /// What its pictures have to fit into.
        room: (u32, u32),
    },
    /// Pictures from all along a received one, whose bytes follow as well.
    /// The first of them is its first.
    Stills {
        /// How many pictures.
        count: u32,
        /// Their longer side at most.
        side: u32,
    },
    /// The pictures of a call, which come one by one.
    Live {
        /// What they have to fit into.
        room: (u32, u32),
    },
}

impl Order {
    /// The file somebody chose, if it is about one.
    fn path(&self) -> Option<&Path> {
        match self {
            Self::Look { path, .. } | Self::Watch { path, .. } | Self::Make { path, .. } => {
                Some(path)
            }
            Self::Play { .. } | Self::Stills { .. } | Self::Live { .. } => None,
        }
    }

    /// The same with the name its file has on the other side, if there is one.
    fn called(mut self, own: Option<PathBuf>) -> Self {
        if let (
            Self::Look { path, .. } | Self::Watch { path, .. } | Self::Make { path, .. },
            Some(own),
        ) = (&mut self, own)
        {
            *path = own;
        }
        self
    }

    /// Whether a file's bytes follow.
    const fn received(&self) -> bool {
        matches!(self, Self::Play { .. } | Self::Stills { .. })
    }
}

/// What a video is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facts {
    /// How wide and high it is shown.
    pub size: (u32, u32),
    /// How long it is, in milliseconds.
    pub ms: u32,
    /// Pictures in a second, on average. Of a received one nobody asks.
    pub rate: f32,
    /// Channels of its sound: none, one or two.
    pub channels: u8,
}

/// Sound as it is played: 48,000 samples a second, channel beside channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heard {
    /// One or two.
    pub channels: u8,
    /// All of them.
    pub samples: Vec<i16>,
}

/// A small picture of straight RGBA.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    /// Which one of them.
    pub at: u32,
    /// How wide and high it is.
    pub size: (u32, u32),
    /// Four bytes for each pixel.
    pub rgba: Vec<u8>,
}

/// A video to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    /// The file.
    pub file: Vec<u8>,
    /// How wide and high it is shown.
    pub size: (u32, u32),
    /// How long it is, in milliseconds.
    pub ms: u32,
    /// How many pictures it has.
    pub pictures: u32,
    /// Four by three pixels of it, each red, green and blue.
    pub preview: Vec<u8>,
}

/// What comes back.
enum Answer {
    Facts(Facts),
    Heard(Heard),
    /// One for the time it is shown, of the play that began with this number.
    Picture(u32, Picture),
    /// The same, which lies in a place both sides see until [`Word::Free`].
    Placed {
        play: u32,
        ms: u32,
        size: (u32, u32),
        place: usize,
    },
    /// None follows in that play.
    End(u32),
    Tile(Tile),
    /// Hundredths of the work that are done.
    Share(u8),
    Made(Made),
    /// One of a call was looked at. If it can be shown, it follows.
    Came(Came),
}

/// What became of a picture of a call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Came {
    /// Which one.
    name: u32,
    fate: Fate,
    /// The last one that was read, as the other side counts them.
    seen: u16,
    /// How long it took, in microseconds.
    took: u32,
}

impl Came {
    fn read(from: &mut impl Read) -> Option<Self> {
        let name = number(from)?;
        let mut about = [0; 3];
        from.read_exact(&mut about).ok()?;
        let [fate, seen @ ..] = about;
        Some(Self {
            name,
            fate: Fate::of(fate)?,
            seen: u16::from_be_bytes(seen),
            took: number(from)?,
        })
    }
}

/// What is said while a video plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Word {
    /// Go on from there, as the play with this number.
    Seek(u32, u32),
    /// Nobody needs what comes before this any more.
    Skip(u32),
    /// Pictures have to fit into this from now on.
    Room(u32, u32),
    /// What lay in this place was read.
    Free(u32),
}

impl Word {
    fn write(self, to: &mut impl Write) -> io::Result<()> {
        let (kind, a, b) = match self {
            Self::Seek(play, ms) => (1, play, ms),
            Self::Skip(ms) => (2, ms, 0),
            Self::Room(wide, high) => (3, wide, high),
            Self::Free(place) => (4, place, 0),
        };
        let mut word = [kind; 9];
        word[1..5].copy_from_slice(&a.to_be_bytes());
        word[5..].copy_from_slice(&b.to_be_bytes());
        to.write_all(&word)?;
        to.flush()
    }

    fn read(from: &mut impl Read) -> Option<Self> {
        let mut kind = [0];
        from.read_exact(&mut kind).ok()?;
        let (a, b) = (number(from)?, number(from)?);
        Some(match kind[0] {
            1 => Self::Seek(a, b),
            2 => Self::Skip(a),
            3 => Self::Room(a, b),
            4 => Self::Free(a),
            _ => return None,
        })
    }
}

/// Gives away what this process does not need to read a file it is given, for
/// good. For those that read other people's pictures with safe decoders, to
/// whom it is a second wall: where the system has no such lock they go on.
/// Called while the process has one thread.
pub fn lock_in() {
    cage::leave();
    let _ = cage::close(None);
}

/// Locks this process in as the one that reads a received file is.
#[cfg(test)]
pub(crate) fn locked() -> bool {
    cage::close(None)
}

fn number(from: &mut (impl Read + ?Sized)) -> Option<u32> {
    let mut word = [0; 4];
    from.read_exact(&mut word).ok()?;
    Some(u32::from_be_bytes(word))
}

/// A length, checked before anything is set aside for it, and that many bytes.
fn take(from: &mut (impl Read + ?Sized), most: usize) -> Option<Vec<u8>> {
    let len = number(from)? as usize;
    if !(1..=most).contains(&len) {
        return None;
    }
    let mut bytes = vec![0; len];
    from.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

fn send(to: &mut (impl Write + ?Sized), bytes: &[u8]) -> Option<()> {
    to.write_all(&u32::try_from(bytes.len()).ok()?.to_be_bytes())
        .ok()?;
    to.write_all(bytes).ok()
}

/// One answer, in as many parts as are at hand.
fn answer(to: &mut (impl Write + ?Sized), kind: u8, parts: &[&[u8]]) -> Option<()> {
    let len = parts.iter().map(|part| part.len()).sum::<usize>();
    let mut head = [kind; 5];
    head[1..].copy_from_slice(&u32::try_from(len).ok()?.to_be_bytes());
    to.write_all(&head).ok()?;
    for part in parts {
        to.write_all(part).ok()?;
    }
    to.flush().ok()
}

const FACTS: u8 = 1;
const HEARD: u8 = 2;
const PICTURE: u8 = 3;
const END: u8 = 4;
const TILE: u8 = 5;
const SHARE: u8 = 6;
const MADE: u8 = 7;
const PLACED: u8 = 8;
const CAME: u8 = 9;

/// A size a picture may have here.
fn fits(size: (u32, u32)) -> bool {
    let fits = |side: u32| (1..=MOST_SIDE).contains(&side);
    fits(size.0) && fits(size.1)
}

/// A size a picture that plays may have: its colours have half of each side.
fn halves(size: (u32, u32)) -> bool {
    fits(size) && size.0.is_multiple_of(2) && size.1.is_multiple_of(2)
}

/// What was asked for. Nothing else is read, or has memory set aside for it.
struct Takes<'a> {
    kinds: &'a [u8],
    /// Whether a picture may have this size.
    size: &'a dyn Fn((u32, u32)) -> bool,
}

impl Answer {
    /// The next one. `spare` is memory that an earlier picture had.
    fn read(
        from: &mut impl Read,
        takes: &Takes<'_>,
        spare: &mut dyn FnMut() -> Vec<u8>,
    ) -> Option<Self> {
        let mut kind = [0];
        from.read_exact(&mut kind).ok()?;
        if !takes.kinds.contains(&kind[0]) {
            return None;
        }
        let len = number(from)? as usize;
        match kind[0] {
            FACTS if len == 17 => {
                let facts = Facts {
                    size: (number(from)?, number(from)?),
                    ms: number(from)?,
                    rate: f32::from_bits(number(from)?),
                    channels: {
                        let mut channels = [0];
                        from.read_exact(&mut channels).ok()?;
                        channels[0]
                    },
                };
                (facts.channels <= 2 && facts.rate.is_finite() && facts.rate >= 0.)
                    .then_some(Self::Facts(facts))
            }
            HEARD => {
                let most = MOST_MS as usize * 48 * 2 * 2;
                let mut channels = [0];
                from.read_exact(&mut channels).ok()?;
                let bytes = exactly(from, len.checked_sub(1)?, most, Vec::new())?;
                let whole = usize::from(channels[0]) * 2;
                if !matches!(channels[0], 1 | 2) || !bytes.len().is_multiple_of(whole) {
                    return None;
                }
                let (samples, _) = bytes.as_chunks();
                Some(Self::Heard(Heard {
                    channels: channels[0],
                    samples: samples.iter().map(|s| i16::from_le_bytes(*s)).collect(),
                }))
            }
            PICTURE => {
                let (play, ms) = (number(from)?, number(from)?);
                let size = (number(from)?, number(from)?);
                if !halves(size) || !(takes.size)(size) || len != 16 + view::bytes(size) {
                    return None;
                }
                let nv12 = exactly(from, len - 16, usize::MAX, spare())?;
                Some(Self::Picture(play, Picture { ms, size, nv12 }))
            }
            PLACED if len == 20 => {
                let (play, ms) = (number(from)?, number(from)?);
                let size = (number(from)?, number(from)?);
                let place = number(from)? as usize;
                (halves(size) && (takes.size)(size)).then_some(Self::Placed {
                    play,
                    ms,
                    size,
                    place,
                })
            }
            END if len == 4 => number(from).map(Self::End),
            TILE => {
                let at = number(from)?;
                let size = (number(from)?, number(from)?);
                if !fits(size)
                    || !(takes.size)(size)
                    || len != 12 + size.0 as usize * size.1 as usize * 4
                {
                    return None;
                }
                let rgba = exactly(from, len - 12, usize::MAX, Vec::new())?;
                Some(Self::Tile(Tile { at, size, rgba }))
            }
            CAME if len == 11 => Came::read(from).map(Self::Came),
            SHARE if len == 1 => {
                let mut share = [0];
                from.read_exact(&mut share).ok()?;
                (share[0] <= 100).then_some(Self::Share(share[0]))
            }
            MADE => {
                let mut preview = vec![0; PREVIEW];
                from.read_exact(&mut preview).ok()?;
                let file = exactly(from, len.checked_sub(PREVIEW)?, MOST_FILE, Vec::new())?;
                // No friend's client would open anything else, so nor is it
                // sent.
                let movie = Movie::read(&file, MOST_FILE).ok()?;
                let (size, ms) = (movie.size().ok()?, movie.ms);
                let pictures = u32::try_from(movie.video.pictures.len()).ok()?;
                Some(Self::Made(Made {
                    file,
                    size,
                    ms,
                    pictures,
                    preview,
                }))
            }
            _ => None,
        }
    }
}

/// So many bytes, and no more than `most`, in the memory of `bytes`.
fn exactly(from: &mut impl Read, len: usize, most: usize, mut bytes: Vec<u8>) -> Option<Vec<u8>> {
    if len > most {
        return None;
    }
    bytes.truncate(len);
    bytes.resize(len, 0);
    from.read_exact(&mut bytes).ok()?;
    Some(bytes)
}
