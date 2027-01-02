//! The pictures of a call, one by one.
//!
//! Each goes to the process that may fail over it, and comes back ready to be
//! drawn. Nothing is asked for that did not come, and nothing waits for a
//! later one. When many came at once after a silence, all are read, since each
//! needs the one before it, but only the newest are carried over.

use std::{
    collections::VecDeque,
    io::{Read, Write},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{self, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};

use super::{
    Answer, CAME, Came, Order, Picture, Word,
    memory::Memory,
    number, send,
    serve::{Out, Way, tell},
    side::{Place, Side, Watch, Watched},
};
use crate::{
    Codec,
    decode::{Maker, reads},
    live::{
        clock::Clock,
        read::{Fate, Live},
    },
    view::{self, Surface, within},
};

/// The most one coded picture has, as [`crate::live`] makes none that is
/// larger.
const MOST_CODED: usize = 4 << 20;
/// So many on their way to the other process are far more than one that keeps
/// up ever has.
const MOST_WAY: usize = 60;
const MOST_BYTES: usize = 16 << 20;
/// Of so many that wait the first is not shown any more.
const BEHIND: usize = 3;
/// Pictures that wait for their time: what the clock has them wait at most, at
/// 30 a second.
const MOST_SHELF: usize = 9;
/// How long the other process may take for one: opening a decoder on a busy
/// machine.
const PATIENCE: Duration = Duration::from_secs(10);
/// So long after the trip there and back a request was not heard.
const ASK_AGAIN: Duration = Duration::from_millis(100);

/// The kind of word a coded picture follows, with its codec.
const CODED: u8 = 16;

const fn kind(codec: Codec) -> u8 {
    match codec {
        Codec::Av1 => CODED,
        Codec::H265 => CODED + 1,
        Codec::H264 => CODED + 2,
    }
}

/// What goes to the other process.
enum Said {
    Word(Word),
    Coded {
        codec: Codec,
        name: u32,
        bytes: Vec<u8>,
    },
}

impl Said {
    fn write(&self, to: &mut impl Write) -> Option<()> {
        match self {
            Self::Word(word) => word.write(to).ok(),
            Self::Coded { codec, name, bytes } => {
                to.write_all(&[kind(*codec)]).ok()?;
                to.write_all(&name.to_be_bytes()).ok()?;
                send(to, bytes)?;
                to.flush().ok()
            }
        }
    }

    fn read(from: &mut impl Read) -> Option<Self> {
        let mut first = [0];
        from.read_exact(&mut first).ok()?;
        let codec = match first[0] {
            CODED => Codec::Av1,
            17 => Codec::H265,
            18 => Codec::H264,
            _ => return Word::read(&mut first.as_slice().chain(from)).map(Self::Word),
        };
        Some(Self::Coded {
            codec,
            name: number(from)?,
            bytes: super::take(from, MOST_CODED)?,
        })
    }
}

/// The other process's side: reads what comes until nobody is there any more.
pub(super) fn serve(
    mut input: impl Read + Send + 'static,
    mut room: (u32, u32),
    makers: &'static [Maker],
    out: &Out<'_>,
    mut way: Way,
) -> Option<()> {
    let (heard, said) = mpsc::channel();
    thread::Builder::new()
        .name("video words".into())
        .spawn(move || {
            while let Some(said) = Said::read(&mut input) {
                if heard.send(said).is_err() {
                    return;
                }
            }
        })
        .ok()?;
    let mut live = Live::new(makers);
    let mut waiting = VecDeque::new();
    loop {
        let next = if waiting.is_empty() || way.full() {
            said.recv().map_err(|_| TryRecvError::Disconnected)
        } else {
            said.try_recv()
        };
        match next {
            Ok(Said::Word(Word::Room(wide, high))) => room = (wide, high),
            Ok(Said::Word(Word::Free(place))) => way.free(place),
            Ok(Said::Word(_)) => {}
            Ok(Said::Coded { codec, name, bytes }) => waiting.push_back((codec, name, bytes)),
            Err(TryRecvError::Disconnected) => return Some(()),
            Err(TryRecvError::Empty) => {
                let (codec, name, bytes) = waiting.pop_front()?;
                let begun = Instant::now();
                let mut shown = None;
                let shows = waiting.len() < BEHIND;
                let fate = live.take(codec, &bytes, name, &mut |surface: &Surface<'_>| {
                    let size = (surface.size.0 as u32, surface.size.1 as u32);
                    let to = within(size, room);
                    if shows && let Some(place) = way.room(view::bytes(to)) {
                        view::show(surface, to, place);
                        shown = Some(to);
                    }
                });
                let took = u32::try_from(begun.elapsed().as_micros()).unwrap_or(u32::MAX);
                let seen = live.seen().to_be_bytes();
                let about = [fate as u8, seen[0], seen[1]];
                tell(
                    out,
                    CAME,
                    &[&name.to_be_bytes(), &about, &took.to_be_bytes()],
                )?;
                if let Some(to) = shown.filter(|_| fate == Fate::Read) {
                    way.send(0, name, to, out)?;
                }
            }
        }
    }
}

/// One that is on its way to the other process.
struct Sent {
    name: u32,
    at: u64,
    bytes: usize,
    since: Instant,
}

#[derive(Default)]
struct Shelf {
    clock: Clock,
    /// Each with the time of the camera it was taken at.
    pictures: VecDeque<(u64, Picture)>,
    spare: Vec<Vec<u8>>,
    way: VecDeque<Sent>,
    /// What is on its way in all.
    bytes: usize,
    /// The time of the one that was looked at last, if it follows.
    at: Option<u64>,
    next: u32,
    /// The time of the one that was taken last, and of the first one.
    shown: Option<u64>,
    first: Option<u64>,
    seen: u16,
    /// Nothing can be read until something is sent that does not need what is
    /// missing.
    lost: bool,
    asked: Option<Instant>,
    /// How long the last ones took, in seconds.
    took: f64,
    over: bool,
}

impl Shelf {
    fn keep(&mut self, old: Vec<u8>) {
        if self.spare.len() < 3 {
            self.spare.push(old);
        }
    }

    /// Takes what the other process says. None if it makes no sense.
    fn hear(&mut self, came: Came) -> Option<()> {
        let sent = self.way.pop_front().filter(|sent| sent.name == came.name)?;
        self.bytes -= sent.bytes;
        self.seen = came.seen;
        self.at = None;
        match came.fate {
            Fate::Read => {
                self.lost = false;
                self.at = Some(sent.at);
                let took = f64::from(came.took) / 1_000_000.;
                self.took += (took - self.took) * 0.1;
            }
            Fate::Broken | Fate::Unread => self.lost = true,
            Fate::Late => {}
        }
        Some(())
    }

    /// Puts one to the others, which is there from `now` on.
    fn put(&mut self, now: Instant, mut picture: Picture) -> Option<()> {
        let at = self.at.take()?;
        let first = *self.first.get_or_insert(at);
        picture.ms = u32::try_from(at.saturating_sub(first) / 90).unwrap_or(u32::MAX);
        self.clock.came(now, at);
        if self.pictures.len() >= MOST_SHELF
            && let Some((_, old)) = self.pictures.pop_front()
        {
            self.keep(old.nv12);
        }
        self.pictures.push_back((at, picture));
        Some(())
    }
}

/// What the other side of a call shows. Dropping it ends the process behind
/// it.
///
/// Whoever draws takes [`Scene::picture`] before each of their own. Whoever
/// talks to the other side passes on [`Scene::seen`], [`Scene::late`] and
/// [`Scene::pace`], and asks for a picture when [`Scene::asks`] says so.
pub struct Scene {
    shelf: Arc<Mutex<Shelf>>,
    watch: Arc<Watch>,
    say: mpsc::Sender<Said>,
}

impl Drop for Scene {
    fn drop(&mut self) {
        self.shelf().over = true;
        self.watch.end();
    }
}

fn lock(shelf: &Mutex<Shelf>) -> MutexGuard<'_, Shelf> {
    shelf.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Scene {
    /// What it can read there, the smallest streams first.
    #[must_use]
    pub fn reads(place: Place) -> Vec<Codec> {
        let all = [Codec::Av1, Codec::H265, Codec::H264];
        let beside = |codec: &Codec| *codec == Codec::Av1 && !Maker::SAFE.is_empty();
        all.into_iter()
            .filter(|codec| match place {
                Place::Process => reads(*codec),
                Place::Thread => beside(codec) || cfg!(test) && reads(*codec),
            })
            .collect()
    }

    /// Gets ready. Pictures have to fit into `room`, in pixels.
    #[must_use]
    pub fn start(room: (u32, u32), place: Place) -> Option<Self> {
        let shelf = Arc::<Mutex<Shelf>>::default();
        let mine = shelf.clone();
        let hangs = move || {
            let shelf = lock(&mine);
            let first = shelf.way.front();
            first.is_some_and(|sent| sent.since.elapsed() > PATIENCE)
        };
        let Watched {
            watch,
            mut to,
            from,
            memory,
        } = Watch::over(Side::start(place, true)?, hangs)?;
        let (say, said) = mpsc::channel::<Said>();
        let order = serde_json::to_vec(&Order::Live { room }).ok()?;
        thread::Builder::new()
            .name("call-feed".into())
            .spawn(move || {
                send(&mut to, &order)?;
                to.flush().ok()?;
                said.iter().try_for_each(|said| said.write(&mut to))
            })
            .ok()?;
        let (mine, waits, words) = (shelf.clone(), watch.clone(), say.clone());
        // Whoever reads keeps the way to the other side open only if that is a
        // process, which ends without being told.
        let memory = memory.map(|memory| (memory, words));
        thread::Builder::new()
            .name("call-reader".into())
            .spawn(move || {
                read(&mine, from, memory.as_ref());
                lock(&mine).over = true;
                waits.end();
            })
            .ok()?;
        Some(Self { shelf, watch, say })
    }

    fn shelf(&self) -> MutexGuard<'_, Shelf> {
        lock(&self.shelf)
    }

    /// A coded picture came, which was taken at `at` (1/90 000 s).
    pub fn push(&self, codec: Codec, at: u64, coded: &[u8]) {
        let mut shelf = self.shelf();
        let full = shelf.way.len() >= MOST_WAY || shelf.bytes + coded.len() > MOST_BYTES;
        if full || coded.is_empty() || coded.len() > MOST_CODED {
            // Those that need it are found to be broken.
            shelf.lost = true;
            return;
        }
        let name = shelf.next;
        shelf.next = shelf.next.wrapping_add(1);
        shelf.bytes += coded.len();
        shelf.way.push_back(Sent {
            name,
            at,
            bytes: coded.len(),
            since: Instant::now(),
        });
        let bytes = coded.to_vec();
        let _ = self.say.send(Said::Coded { codec, name, bytes });
    }

    /// The picture that is to be seen at `now`, if it is not the one that was
    /// taken last. Its `ms` count from the first one. Gives the memory of an
    /// earlier one back with `old`.
    pub fn picture(&self, now: Instant, old: Option<Vec<u8>>) -> Option<Picture> {
        let mut shelf = self.shelf();
        if let Some(old) = old {
            shelf.keep(old);
        }
        let mut due = None;
        while let Some((at, _)) = shelf.pictures.front()
            && shelf.clock.due(now, *at) <= now
        {
            let next = shelf.pictures.pop_front();
            if let Some((_, Picture { nv12, .. })) = std::mem::replace(&mut due, next) {
                shelf.keep(nv12);
            }
        }
        let (at, picture) = due?;
        shelf.shown = Some(at);
        Some(picture)
    }

    /// Pictures have to fit into this from now on.
    pub fn room(&self, (wide, high): (u32, u32)) {
        let _ = self.say.send(Said::Word(Word::Room(wide, high)));
    }

    /// Pictures are to be seen no earlier than so much after the quickest one
    /// could have been: as long as the voice waits before it is heard.
    pub fn least(&self, least: Duration) {
        self.shelf().clock.least(least);
    }

    /// The last picture that could be read, for the sender's
    /// [`arrived`](crate::live::send::Sender::arrived).
    #[must_use]
    pub fn seen(&self) -> u16 {
        self.shelf().seen
    }

    /// Whether to ask the other side for a picture now. What is missing is
    /// asked for once, and again when nothing came of it after a `trip` there
    /// and back.
    #[must_use]
    pub fn asks(&self, now: Instant, trip: Duration) -> bool {
        let mut shelf = self.shelf();
        if !shelf.lost {
            shelf.asked = None;
            return false;
        }
        let again = trip + trip / 2 + ASK_AGAIN;
        let asked = shelf.asked;
        if asked.is_some_and(|asked| now.saturating_duration_since(asked) < again) {
            return false;
        }
        shelf.asked = Some(now);
        true
    }

    /// How much later than it could be what is seen now is. A call that gets
    /// too much for the line shows here first.
    #[must_use]
    pub fn late(&self, now: Instant) -> Duration {
        let shelf = self.shelf();
        let shown = shelf.shown;
        shown.map_or(Duration::ZERO, |shown| shelf.clock.late(now, shown))
    }

    /// How many pictures a second could be read here, or 0 while nothing is
    /// known.
    #[must_use]
    pub fn pace(&self) -> u8 {
        let took = self.shelf().took;
        if took <= 0. {
            return 0;
        }
        (1. / took).clamp(1., 255.) as u8
    }

    /// Whether it broke off: none will come any more.
    #[must_use]
    pub fn broken(&self) -> bool {
        self.shelf().over
    }
}

/// Takes what comes back, until something makes no sense.
fn read(
    shared: &Mutex<Shelf>,
    mut from: Box<dyn Read + Send>,
    memory: Option<&(Memory, mpsc::Sender<Said>)>,
) -> Option<()> {
    let spare = || lock(shared).spare.pop().unwrap_or_default();
    loop {
        let answer = Answer::read(&mut from, &mut { spare })?;
        let picture = match answer {
            Answer::Came(came) => {
                lock(shared).hear(came)?;
                continue;
            }
            Answer::Picture(_, picture) => picture,
            Answer::Placed {
                ms, size, place, ..
            } => {
                let (memory, words) = memory?;
                let mut nv12 = spare();
                memory.read(place, view::bytes(size), &mut nv12)?;
                let place = u32::try_from(place).ok()?;
                words.send(Said::Word(Word::Free(place))).ok()?;
                Picture { ms, size, nv12 }
            }
            _ => return None,
        };
        let mut shelf = lock(shared);
        shelf.put(Instant::now(), picture)?;
        if shelf.over {
            return None;
        }
    }
}

#[cfg(test)]
mod tests;
