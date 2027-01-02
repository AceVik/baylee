//! Between a driver and the shelf: every picture becomes NV12 in memory of
//! ours, and the driver has its own back at once.

use std::{
    sync::{Arc, Condvar, Mutex, PoisonError},
    time::Instant,
};

use crate::{
    Colours, Matrix, Mode, Picture, Turned, Wish,
    jpeg::Jpeg,
    picture::Memory,
    pixels::{self, Layout},
    shelf::{Home, Shelf, lock},
};

/// A picture where the driver left it.
pub(crate) enum Raw<'a> {
    Plain(Layout<'a>),
    Jpeg(&'a [u8]),
}

/// What is known about it besides.
#[derive(Clone, Copy)]
pub(crate) struct About {
    /// As the driver says it, so perhaps odd.
    pub size: (u32, u32),
    pub at: Instant,
    pub turned: Turned,
    pub colours: Colours,
}

/// What a JPEG's numbers stand for, whoever made it.
const JPEG: Colours = Colours {
    matrix: Matrix::Bt601,
    full: true,
};

/// Where the thread that waits for the driver leaves its pictures.
pub(crate) struct Desk {
    pub shelf: Arc<Shelf>,
    home: Arc<Home>,
    decoders: Option<Decoders>,
    /// The number of the last picture.
    last: u64,
    /// Of so many pictures one is wanted.
    each: u64,
    came: u64,
}

impl Desk {
    pub(crate) fn new(shelf: Arc<Shelf>) -> Self {
        Self {
            shelf,
            home: Arc::default(),
            decoders: None,
            last: 0,
            each: 1,
            came: 0,
        }
    }

    /// The camera runs in this mode from now on.
    pub(crate) fn runs(&mut self, mode: Mode, wish: Wish) {
        // A camera that only knows sixty leaves every second one out here,
        // before anybody works on it.
        let times = mode.pace / wish.pace.max(1) as f32;
        self.each = ((times + 0.05) as u64).max(1);
        self.came = 0;
        let threads = if mode.packed {
            Decoders::number(mode)
        } else {
            0
        };
        if self.decoders.as_ref().map_or(0, |old| old.threads) != threads {
            self.decoders =
                (threads > 0).then(|| Decoders::start(threads, &self.shelf, &self.home));
        }
        self.shelf.runs(mode);
    }

    /// Takes one from the driver, which has it back when this returns.
    pub(crate) fn take(&mut self, raw: &Raw<'_>, about: About) {
        self.came += 1;
        if !(self.came - 1).is_multiple_of(self.each) {
            return;
        }
        self.last += 1;
        match raw {
            Raw::Jpeg(bytes) => match &self.decoders {
                Some(decoders) => decoders.take(self.last, bytes, about, &self.shelf),
                None => self.shelf.spoilt(),
            },
            Raw::Plain(layout) => {
                let size = even(about.size);
                let mut buffer = self.home.buffer(pixels::bytes(size));
                match pixels::nv12(*layout, size, &mut buffer) {
                    Some(()) => self
                        .shelf
                        .put(self.last, about.picture(Memory::Ours(buffer))),
                    None => self.shelf.spoilt(),
                }
            }
        }
    }
}

/// Half a pixel of colour cannot be said, so an odd line is left out.
fn even((wide, high): (u32, u32)) -> (usize, usize) {
    ((wide & !1) as usize, (high & !1) as usize)
}

impl About {
    fn picture(self, memory: Memory) -> Picture {
        Picture {
            wide: self.size.0 & !1,
            high: self.size.1 & !1,
            at: self.at,
            turned: self.turned,
            colours: self.colours,
            memory,
        }
    }
}

/// Threads that decode JPEGs, each one picture at a time. So a picture takes
/// as long as it takes, but the next one need not wait for it.
struct Decoders {
    threads: usize,
    queue: Arc<(Mutex<Queue>, Condvar)>,
}

#[derive(Default)]
struct Queue {
    /// The newest nobody works on yet. An older one is not worth the work.
    waits: Option<Job>,
    /// Memory for the bytes of the next ones.
    free: Vec<Vec<u8>>,
    over: bool,
}

struct Job {
    number: u64,
    bytes: Vec<u8>,
    about: About,
}

impl Decoders {
    /// A core of today needs five milliseconds for 1080 lines. Three threads
    /// keep up with 4K on one that is a third as fast, and sleep elsewhere.
    fn number(mode: Mode) -> usize {
        match u64::from(mode.wide) * u64::from(mode.high) {
            0..=921_600 => 1,
            921_601..=2_500_000 => 2,
            _ => 3,
        }
    }

    fn start(threads: usize, shelf: &Arc<Shelf>, home: &Arc<Home>) -> Self {
        let queue = Arc::<(Mutex<Queue>, Condvar)>::default();
        for _ in 0..threads {
            let (queue, shelf, home) = (queue.clone(), shelf.clone(), home.clone());
            let work = move || {
                let mut jpeg = Jpeg::default();
                while let Some(job) = next(&queue) {
                    decode(&mut jpeg, &job, &shelf, &home);
                    lock(&queue.0).free.push(job.bytes);
                }
            };
            // Without one the others do its work. Without any, nothing comes.
            let _ = std::thread::Builder::new()
                .name("camera pictures".into())
                .spawn(work);
        }
        Self { threads, queue }
    }

    fn take(&self, number: u64, from: &[u8], about: About, shelf: &Shelf) {
        let mut bytes = lock(&self.queue.0).free.pop().unwrap_or_default();
        bytes.clear();
        bytes.extend_from_slice(from);
        let about = About {
            colours: JPEG,
            ..about
        };
        let mut queue = lock(&self.queue.0);
        let old = queue.waits.replace(Job {
            number,
            bytes,
            about,
        });
        let late = u64::from(old.is_some());
        queue.free.extend(old.map(|job| job.bytes));
        drop(queue);
        self.queue.1.notify_one();
        shelf.skip(late);
    }
}

impl Drop for Decoders {
    fn drop(&mut self) {
        // Nobody waits for them: one that is at work lays its last picture
        // down and ends.
        lock(&self.queue.0).over = true;
        self.queue.1.notify_all();
    }
}

fn next((queue, more): &(Mutex<Queue>, Condvar)) -> Option<Job> {
    let mut queue = more
        .wait_while(lock(queue), |queue| queue.waits.is_none() && !queue.over)
        .unwrap_or_else(PoisonError::into_inner);
    if queue.over { None } else { queue.waits.take() }
}

fn decode(jpeg: &mut Jpeg, job: &Job, shelf: &Shelf, home: &Arc<Home>) {
    let size = even(job.about.size);
    let mut buffer = home.buffer(pixels::bytes(size));
    match jpeg.nv12(&job.bytes, size, &mut buffer) {
        Some(()) => shelf.put(job.number, job.about.picture(Memory::Ours(buffer))),
        None => shelf.spoilt(),
    }
}
