//! The thread a camera belongs to from the first call to the last.
//!
//! The systems want their cameras opened, changed and closed by calls that
//! may take a while, and a game's frame must not wait for any of them. So
//! all of them happen here, and whoever holds the [`Stream`](crate::Stream)
//! only leaves a note.

use std::{
    sync::{Arc, Condvar, Mutex, PoisonError, mpsc},
    time::Duration,
};

use crate::{
    Refused, Wish,
    desk::Desk,
    shelf::{Shelf, lock},
};

/// An open camera of this system. Dropping it switches it off.
pub(crate) trait Source: Sized {
    /// Opens the camera and lets it run.
    fn open(id: &str, wish: Wish, desk: &mut Desk) -> Result<Self, Refused>;

    /// Ends the wait in [`next`](Self::next), now or the next time. Called
    /// from other threads, also after the source is gone.
    fn waker(&self) -> Box<dyn Fn() + Send + Sync>;

    /// Waits for pictures and puts them on the desk. Returns after some of
    /// them, after a wake, and now and then.
    fn next(&mut self, desk: &mut Desk) -> Result<(), Refused>;

    /// Goes on with the mode that suits this wish best.
    fn change(&mut self, wish: Wish, desk: &mut Desk) -> Result<(), Refused>;
}

/// The note for the thread.
#[derive(Default)]
struct Note {
    stop: bool,
    wish: Option<Wish>,
    /// Set by the thread: the camera is off and nobody reads this any more.
    over: bool,
}

/// A camera that runs on its thread until this is dropped.
pub(crate) struct Worker {
    note: Arc<Mutex<Note>>,
    wake: Box<dyn Fn() + Send + Sync>,
}

/// Cameras that were told to stop and have not yet.
static CLOSING: (Mutex<u32>, Condvar) = (Mutex::new(0), Condvar::new());

/// How long a camera that was just closed may keep the next one waiting.
const CLOSES: Duration = Duration::from_secs(3);

/// Waits until every camera this program closed is off. Whether they are.
pub(crate) fn closed(most: Duration) -> bool {
    let (cameras, less) = &CLOSING;
    let (cameras, _) = less
        .wait_timeout_while(lock(cameras), most, |cameras| *cameras > 0)
        .unwrap_or_else(PoisonError::into_inner);
    *cameras == 0
}

impl Worker {
    /// Opens the camera on a thread of its own and waits until it runs.
    pub(crate) fn start<S: Source>(
        id: &str,
        wish: Wish,
        shelf: &Arc<Shelf>,
    ) -> Result<Self, Refused> {
        // The camera may be one that is just being closed.
        closed(CLOSES);
        let note = Arc::<Mutex<Note>>::default();
        let (tell, told) = mpsc::channel();
        let (id, theirs, shelf) = (id.to_owned(), note.clone(), shelf.clone());
        let work = move || {
            // Dropped last, after the camera, also if something here panics.
            let over = Over {
                note: &theirs,
                shelf: &shelf,
            };
            let mut desk = Desk::new(shelf.clone());
            let ended = match S::open(&id, wish, &mut desk) {
                Ok(source) => {
                    let _ = tell.send(Ok(source.waker()));
                    run(source, over.note, &mut desk)
                }
                Err(why) => {
                    let _ = tell.send(Err(why));
                    Ok(())
                }
            };
            if let Err(why) = ended {
                over.shelf.end(why);
            }
        };
        std::thread::Builder::new()
            .name("camera".into())
            .spawn(work)
            .map_err(|_| Refused::failed("a thread", 0))?;
        let wake = told
            .recv()
            .map_err(|_| Refused::failed("the camera's thread", 0))??;
        Ok(Self { note, wake })
    }

    pub(crate) fn wish(&self, wish: Wish) {
        lock(&self.note).wish = Some(wish);
        (self.wake)();
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let mut note = lock(&self.note);
        if note.over {
            return;
        }
        note.stop = true;
        *lock(&CLOSING.0) += 1;
        drop(note);
        (self.wake)();
    }
}

/// The end of the thread, however it comes.
struct Over<'a> {
    note: &'a Mutex<Note>,
    shelf: &'a Shelf,
}

impl Drop for Over<'_> {
    fn drop(&mut self) {
        // Stands only if no better reason was given.
        self.shelf.end(Refused::failed("the camera's thread", 0));
        let mut note = lock(self.note);
        note.over = true;
        if note.stop {
            *lock(&CLOSING.0) -= 1;
            CLOSING.1.notify_all();
        }
    }
}

fn run<S: Source>(mut source: S, note: &Mutex<Note>, desk: &mut Desk) -> Result<(), Refused> {
    loop {
        let (stop, wish) = {
            let mut note = lock(note);
            (note.stop, note.wish.take())
        };
        if stop {
            return Ok(());
        }
        match wish {
            Some(wish) => source.change(wish, desk)?,
            None => source.next(desk)?,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Mode, Stream,
        desk::{About, Raw},
        picture::{Colours, Matrix, Plane, Turned},
        pixels::Layout,
    };
    use std::{
        sync::{
            MutexGuard,
            atomic::{AtomicU32, Ordering::SeqCst},
        },
        time::Instant,
    };

    /// How many of the cameras below are on.
    static ON: AtomicU32 = AtomicU32::new(0);
    /// They are counted, so one test runs at a time.
    static ALONE: Mutex<()> = Mutex::new(());

    /// A camera whose name says how it behaves. It gives a picture per tick,
    /// and the tests are its clock.
    struct Fake {
        ticks: mpsc::Receiver<bool>,
        tick: mpsc::Sender<bool>,
        mode: Mode,
        quits: bool,
    }

    static TICK: Mutex<Option<mpsc::Sender<bool>>> = Mutex::new(None);

    fn tick() {
        lock(&TICK).as_ref().unwrap().send(true).unwrap();
    }

    fn mode(wish: Wish) -> Mode {
        Mode {
            wide: wish.side * 2,
            high: wish.side,
            pace: wish.pace as f32,
            packed: false,
        }
    }

    impl Source for Fake {
        fn open(id: &str, wish: Wish, desk: &mut Desk) -> Result<Self, Refused> {
            match id {
                "busy" => return Err(Refused::Busy),
                "breaks" => panic!("a test's camera breaks while it is opened"),
                _ => {}
            }
            let (tick, ticks) = mpsc::channel();
            *lock(&TICK) = Some(tick.clone());
            desk.runs(mode(wish), wish);
            assert_eq!(ON.fetch_add(1, SeqCst), 0, "two cameras at once");
            Ok(Self {
                ticks,
                tick,
                mode: mode(wish),
                quits: id == "quits",
            })
        }

        fn waker(&self) -> Box<dyn Fn() + Send + Sync> {
            let tick = self.tick.clone();
            Box::new(move || {
                let _ = tick.send(false);
            })
        }

        fn next(&mut self, desk: &mut Desk) -> Result<(), Refused> {
            if !self.ticks.recv().unwrap() {
                return Ok(());
            }
            if self.quits {
                return Err(Refused::Lost);
            }
            let size = (self.mode.wide, self.mode.high);
            let plane = Plane {
                bytes: &vec![9; (size.0 * size.1 * 2) as usize],
                stride: size.0 as usize * 2,
            };
            let about = About {
                size,
                at: Instant::now(),
                turned: Turned::No,
                colours: Colours {
                    matrix: Matrix::Bt601,
                    full: false,
                },
            };
            desk.take(&Raw::Plain(Layout::Yuyv(plane)), about);
            Ok(())
        }

        fn change(&mut self, wish: Wish, desk: &mut Desk) -> Result<(), Refused> {
            self.mode = mode(wish);
            desk.runs(self.mode, wish);
            Ok(())
        }
    }

    impl Drop for Fake {
        fn drop(&mut self) {
            ON.fetch_sub(1, SeqCst);
        }
    }

    const SMALL: Wish = Wish { side: 8, pace: 30 };
    const LONG: Duration = Duration::from_mins(5);

    fn open(id: &str) -> Result<Stream, Refused> {
        Stream::start::<Fake>(id, SMALL)
    }

    fn alone() -> MutexGuard<'static, ()> {
        lock(&ALONE)
    }

    #[test]
    fn pictures_come_and_the_camera_goes_off_with_the_stream() {
        let _alone = alone();
        let stream = open("good").unwrap();
        assert!(stream.newest().is_none());
        tick();
        let picture = stream.next(LONG).unwrap();
        assert_eq!((picture.wide, picture.high), (16, 8));
        assert_eq!(picture.bright().bytes, [9; 128]);
        drop(stream);
        assert!(closed(LONG));
        assert_eq!(ON.load(SeqCst), 0);
        // The picture stays.
        assert_eq!(picture.colour().bytes, [9; 64]);
    }

    #[test]
    fn the_same_camera_opens_right_after_it_was_closed() {
        let _alone = alone();
        for _ in 0..50 {
            // Counted in `open`, which fails if the last one is still on.
            drop(open("good").unwrap());
        }
        assert!(closed(LONG));
    }

    #[test]
    fn the_camera_goes_off_when_its_holder_panics() {
        let _alone = alone();
        let broken = std::panic::catch_unwind(|| {
            let _stream = open("good").unwrap();
            panic!("a test's caller breaks");
        });
        assert!(broken.is_err());
        assert!(closed(LONG));
        assert_eq!(ON.load(SeqCst), 0);
    }

    #[test]
    fn another_wish_changes_the_mode_while_it_runs() {
        let _alone = alone();
        let stream = open("good").unwrap();
        stream.wish(Wish { side: 16, pace: 30 });
        tick();
        let picture = loop {
            // The note is read before the tick, the picture is of its size.
            if let Some(picture) = stream.next(LONG) {
                break picture;
            }
        };
        assert_eq!((picture.wide, picture.high), (32, 16));
        assert_eq!(stream.mode().high, 16);
        assert_eq!(stream.ended(), None);
        drop(stream);
        assert!(closed(LONG));
    }

    #[test]
    fn a_refusal_and_a_loss_are_said() {
        let _alone = alone();
        assert_eq!(open("busy").err(), Some(Refused::Busy));
        assert!(matches!(open("breaks"), Err(Refused::Failed { .. })));
        let stream = open("quits").unwrap();
        tick();
        assert!(stream.next(LONG).is_none());
        assert_eq!(stream.ended(), Some(Refused::Lost));
        // Its thread may be just about to end, and is counted once or not.
        drop(stream);
        assert!(closed(LONG));
        assert_eq!(ON.load(SeqCst), 0);
    }
}
