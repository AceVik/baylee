//! A video that is played, and the shorter errands.

use std::{
    collections::VecDeque,
    io::{Read, Write},
    path::PathBuf,
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
};

use super::{
    Answer, END, FACTS, Facts, HEARD, Heard, MADE, Made, Order, PICTURE, PLACED, SHARE, TILE,
    Takes, Tile, Word,
    memory::Memory,
    send,
    side::{Place, Side, Watch, Watched},
};
use crate::view;

/// Pictures that wait for their time. The other side rests while there are
/// that many.
const AHEAD: usize = 6;
/// As many of them let a play begin that then runs on: the first ones after a
/// new start take longer than those that follow.
const ENOUGH: usize = 3;
/// Whoever is further behind than this goes on from where they are.
const LATE: u32 = 120;
/// How far the pictures then jump past it.
const LEAP: u32 = 150;
/// More places than there are cannot wait for being given back.
const UNSAID: usize = 8;

/// One picture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Picture {
    /// When it is shown, in milliseconds.
    pub ms: u32,
    /// How wide and high it is.
    pub size: (u32, u32),
    /// Its light, then its colours in pairs at half the size: BT.709 between
    /// 16 and 235.
    pub nv12: Vec<u8>,
}

#[derive(Default)]
struct Shelf {
    facts: Option<Facts>,
    heard: Option<Arc<Heard>>,
    pictures: VecDeque<Picture>,
    /// Memory of pictures that were shown.
    spare: Vec<Vec<u8>>,
    /// Which play the pictures belong to.
    play: u32,
    /// To where it was last told to hurry.
    skipped: u32,
    /// No picture follows in this play.
    ended: bool,
    /// Nothing at all follows.
    over: bool,
}

#[derive(Default)]
struct Shared {
    shelf: Mutex<Shelf>,
    /// There is room on the shelf, or nobody reads from it any more.
    room: Condvar,
}

impl Shared {
    fn shelf(&self) -> MutexGuard<'_, Shelf> {
        self.shelf.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A video that plays. Dropping it ends the process behind it.
pub struct Show {
    shared: Arc<Shared>,
    watch: Arc<Watch>,
    words: mpsc::Sender<Word>,
}

impl Drop for Show {
    fn drop(&mut self) {
        self.shared.shelf().over = true;
        self.shared.room.notify_all();
        self.watch.end();
    }
}

impl Show {
    /// Plays a received video. Its bytes are asked for on a thread of their
    /// own, where they can be deciphered.
    pub fn received<F: AsRef<[u8]>>(
        file: impl FnOnce() -> Option<F> + Send + 'static,
        room: (u32, u32),
        place: Place,
    ) -> Option<Self> {
        Self::start(Order::Play { room }, file, place)
    }

    /// Plays a part of a file somebody chose.
    pub fn chosen(
        path: PathBuf,
        (from, ms): (u32, u32),
        room: (u32, u32),
        place: Place,
    ) -> Option<Self> {
        let order = Order::Watch {
            path,
            from,
            ms,
            room,
        };
        Self::start(order, || Some([]), place)
    }

    fn start<F: AsRef<[u8]>>(
        order: Order,
        file: impl FnOnce() -> Option<F> + Send + 'static,
        place: Place,
    ) -> Option<Self> {
        let mut side = Side::reads(place, true, order.path())?;
        let order = order.called(side.own.take());
        let Watched {
            watch,
            to,
            from,
            memory,
        } = Watch::over(side, || false)?;
        let (words, said) = mpsc::channel();
        let unsaid = Arc::<AtomicUsize>::default();
        // Whoever reads keeps the way to the other side open only if that is
        // a process, which ends without being told.
        let places = memory.map(|memory| Places {
            memory,
            words: words.clone(),
            unsaid: unsaid.clone(),
        });
        watch.waits(true);
        feed(order, file, to, said, unsaid)?;
        let shared = Arc::<Shared>::default();
        let (shelf, waits) = (shared.clone(), watch.clone());
        thread::Builder::new()
            .name("video reader".into())
            .spawn(move || {
                read(&shelf, &waits, from, places.as_ref());
                shelf.shelf().over = true;
                waits.end();
            })
            .ok()?;
        Some(Self {
            shared,
            watch,
            words,
        })
    }

    /// What it is, once that is known.
    pub fn facts(&self) -> Option<Facts> {
        self.shared.shelf().facts
    }

    /// Its sound, once it has arrived.
    pub fn heard(&self) -> Option<Arc<Heard>> {
        self.shared.shelf().heard.clone()
    }

    /// Whether so many pictures are there that it can play, or all that follow.
    pub fn ready(&self) -> bool {
        let shelf = self.shared.shelf();
        shelf.pictures.len() >= ENOUGH || shelf.ended || shelf.over
    }

    /// Whether it broke off: there is no picture, and none will come.
    pub fn broken(&self) -> bool {
        let shelf = self.shared.shelf();
        shelf.over && shelf.pictures.is_empty() && !shelf.ended
    }

    /// Whether the last picture was taken.
    pub fn ended(&self) -> bool {
        let shelf = self.shared.shelf();
        shelf.ended && shelf.pictures.is_empty()
    }

    /// The picture that is to be seen at `ms`, if it is not the one that was
    /// taken last. Gives the memory of an earlier one back with `old`.
    pub fn picture(&self, ms: u32, old: Option<Vec<u8>>) -> Option<Picture> {
        let mut shelf = self.shared.shelf();
        if let Some(old) = old {
            keep(&mut shelf, old);
        }
        let mut due = None;
        while shelf.pictures.front().is_some_and(|next| next.ms <= ms) {
            if let Some(Picture { nv12, .. }) = due.take() {
                keep(&mut shelf, nv12);
            }
            due = shelf.pictures.pop_front();
        }
        // So late that what is made next is late as well.
        let late = due
            .as_ref()
            .is_some_and(|due| due.ms.saturating_add(LATE) < ms)
            && shelf.pictures.is_empty();
        if late && shelf.skipped < ms && !shelf.ended {
            shelf.skipped = ms.saturating_add(LEAP);
            let _ = self.words.send(Word::Skip(shelf.skipped));
        }
        if due.is_some() {
            self.shared.room.notify_all();
        }
        due
    }

    /// The next picture, whether it is time for it or not.
    pub fn next(&self) -> Option<Picture> {
        let next = self.shared.shelf().pictures.pop_front();
        if next.is_some() {
            self.shared.room.notify_all();
        }
        next
    }

    /// Goes on from `ms`. Until the picture from there has come, there is none.
    pub fn seek(&self, ms: u32) {
        let mut shelf = self.shared.shelf();
        shelf.play = shelf.play.wrapping_add(1);
        shelf.skipped = 0;
        shelf.ended = false;
        while let Some(Picture { nv12, .. }) = shelf.pictures.pop_front() {
            keep(&mut shelf, nv12);
        }
        self.watch.waits(true);
        let _ = self.words.send(Word::Seek(shelf.play, ms));
        drop(shelf);
        self.shared.room.notify_all();
    }

    /// The pictures have to fit into this from now on.
    pub fn room(&self, (wide, high): (u32, u32)) {
        let _ = self.words.send(Word::Room(wide, high));
    }
}

fn keep(shelf: &mut Shelf, old: Vec<u8>) {
    if shelf.spare.len() < 3 {
        shelf.spare.push(old);
    }
}

/// Writes the order, the file, and then whatever is said.
fn feed<F: AsRef<[u8]>>(
    order: Order,
    file: impl FnOnce() -> Option<F> + Send + 'static,
    mut to: Box<dyn Write + Send>,
    words: mpsc::Receiver<Word>,
    unsaid: Arc<AtomicUsize>,
) -> Option<()> {
    thread::Builder::new()
        .name("video feed".into())
        .spawn(move || {
            send(&mut to, &serde_json::to_vec(&order).ok()?)?;
            if order.received() {
                send(&mut to, file()?.as_ref())?;
            }
            to.flush().ok()?;
            for word in words {
                word.write(&mut to).ok()?;
                if let Word::Free(_) = word {
                    unsaid.fetch_sub(1, Ordering::Relaxed);
                }
            }
            Some(())
        })
        .ok()
        .map(|_| ())
}

/// The places both sides see, and how one is given back.
struct Places {
    memory: Memory,
    words: mpsc::Sender<Word>,
    /// How often that was not yet written down.
    unsaid: Arc<AtomicUsize>,
}

impl Places {
    /// None if the other side does not listen any more, and still talks.
    fn free(&self, place: usize) -> Option<()> {
        let waiting = self.unsaid.fetch_add(1, Ordering::Relaxed);
        let place = u32::try_from(place).ok()?;
        (waiting < UNSAID && self.words.send(Word::Free(place)).is_ok()).then_some(())
    }
}

fn read(shared: &Shared, watch: &Watch, mut from: Box<dyn Read + Send>, places: Option<&Places>) {
    let spare = || shared.shelf().spare.pop().unwrap_or_default();
    let takes = Takes {
        kinds: &[FACTS, HEARD, PICTURE, PLACED, END],
        size: &|_| true,
    };
    loop {
        let Some(mut answer) = Answer::read(&mut from, &takes, &mut { spare }) else {
            return;
        };
        if let Answer::Placed {
            play,
            ms,
            size,
            place,
        } = answer
        {
            let Some(places) = places else {
                return;
            };
            // One from before somebody went elsewhere is not read.
            let wanted = play == shared.shelf().play;
            let mut nv12 = Vec::new();
            if wanted {
                nv12 = spare();
                let read = places.memory.read(place, view::bytes(size), &mut nv12);
                if read.is_none() {
                    return;
                }
            }
            if places.free(place).is_none() {
                return;
            }
            if !wanted {
                continue;
            }
            answer = Answer::Picture(play, Picture { ms, size, nv12 });
        }
        let mut shelf = shared.shelf();
        match answer {
            // Each is said once.
            Answer::Facts(facts) if shelf.facts.is_none() => shelf.facts = Some(facts),
            Answer::Heard(heard) if shelf.heard.is_none() => {
                shelf.heard = Some(Arc::new(heard));
            }
            Answer::Picture(play, picture) => {
                // Nobody waits for what a full shelf has no room for.
                watch.waits(false);
                while shelf.pictures.len() >= AHEAD && play == shelf.play && !shelf.over {
                    shelf = shared
                        .room
                        .wait(shelf)
                        .unwrap_or_else(PoisonError::into_inner);
                }
                if play == shelf.play {
                    shelf.pictures.push_back(picture);
                } else {
                    keep(&mut shelf, picture.nv12);
                }
                watch.waits(true);
            }
            Answer::End(play) => {
                if play == shelf.play {
                    shelf.ended = true;
                    watch.waits(false);
                }
            }
            Answer::Facts(_)
            | Answer::Heard(_)
            | Answer::Tile(_)
            | Answer::Share(_)
            | Answer::Made(_)
            | Answer::Came(_)
            | Answer::Placed { .. } => return,
        }
        if shelf.over {
            return;
        }
    }
}

/// An errand with more than one answer, each given to `told` until it has
/// heard enough. Only what it `takes` is an answer.
fn errand<F: AsRef<[u8]>>(
    order: Order,
    file: impl FnOnce() -> Option<F> + Send + 'static,
    stop: impl Fn() -> bool + Send + 'static,
    place: Place,
    takes: &Takes<'_>,
    mut told: impl FnMut(Answer) -> bool,
) -> Option<()> {
    let mut side = Side::reads(place, false, order.path())?;
    let order = order.called(side.own.take());
    let Watched {
        watch,
        to,
        mut from,
        ..
    } = Watch::over(side, stop)?;
    // What is dropped with this closes the pipe the other side listens to.
    let (_words, said) = mpsc::channel();
    watch.waits(true);
    feed(order, file, to, said, Arc::default())?;
    while let Some(answer) = Answer::read(&mut from, takes, &mut Vec::new) {
        watch.waits(true);
        if watch.ended() || !told(answer) {
            break;
        }
    }
    watch.end();
    Some(())
}

/// What a chosen file is, and then small pictures from all along it, as they
/// come.
pub fn look(
    path: PathBuf,
    (count, high): (u32, u32),
    stop: impl Fn() -> bool + Send + 'static,
    place: Place,
    mut facts: impl FnMut(Facts),
    mut tile: impl FnMut(Tile),
) -> Option<()> {
    let order = Order::Look { path, count, high };
    // First what it is, then each picture once, in their order.
    let mut known = false;
    let mut next = 0;
    let takes = Takes {
        kinds: &[FACTS, TILE],
        size: &|size| size.1 <= high.max(2),
    };
    errand(
        order,
        || Some([]),
        stop,
        place,
        &takes,
        |answer| {
            match answer {
                Answer::Facts(about) if !known => {
                    known = true;
                    facts(about);
                }
                Answer::Tile(one) if known && (next..count).contains(&one.at) => {
                    next = one.at + 1;
                    tile(one);
                }
                _ => return false,
            }
            true
        },
    )
}

/// Up to `count` pictures from all along a received video, the first of them
/// its first. None if it cannot be read.
pub fn stills<F: AsRef<[u8]>>(
    file: impl FnOnce() -> Option<F> + Send + 'static,
    (count, side): (u32, u32),
    stop: impl Fn() -> bool + Send + 'static,
    place: Place,
) -> Vec<Tile> {
    let mut found = Vec::new();
    let order = Order::Stills { count, side };
    let takes = Takes {
        kinds: &[TILE],
        size: &|size| size.0.max(size.1) <= side,
    };
    errand(order, file, stop, place, &takes, |answer| match answer {
        Answer::Tile(tile) if tile.at as usize == found.len() => {
            found.push(tile);
            found.len() < count as usize
        }
        _ => false,
    });
    found
}

/// A part of a chosen file as a video to send, in at most `limit` bytes.
/// `told` hears hundredths on the way.
pub fn made(
    path: PathBuf,
    (from, ms): (u32, u32),
    limit: u32,
    stop: impl Fn() -> bool + Send + 'static,
    place: Place,
    mut told: impl FnMut(u8),
) -> Option<Made> {
    let order = Order::Make {
        path,
        from,
        ms,
        limit,
    };
    let mut finished = None;
    let takes = Takes {
        kinds: &[SHARE, MADE],
        size: &|_| false,
    };
    errand(
        order,
        || Some([]),
        stop,
        place,
        &takes,
        |answer| match answer {
            Answer::Share(share) => {
                told(share);
                true
            }
            Answer::Made(made) => {
                finished = Some(made);
                false
            }
            _ => false,
        },
    )?;
    finished.filter(|made| made.file.len() <= limit as usize)
}
