//! Where the newest picture lies until somebody takes it.

use std::{
    ops::{Deref, DerefMut},
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, Weak},
    time::Duration,
};

use crate::{Count, Mode, Picture, Refused};

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// One place, always for the newest. Whoever reaches it only moves a picture,
/// so nobody waits for longer than that.
pub(crate) struct Shelf {
    state: Mutex<State>,
    came: Condvar,
}

#[derive(Default)]
struct State {
    newest: Option<Picture>,
    /// The number of the newest that ever lay here.
    last: u64,
    count: Count,
    mode: Mode,
    ended: Option<Refused>,
}

impl Shelf {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::default(),
            came: Condvar::new(),
        })
    }

    /// Lays a picture there. They are numbered from one on, because two
    /// decoders may finish in the wrong order: then the older one is late.
    pub(crate) fn put(&self, number: u64, picture: Picture) {
        let mut state = lock(&self.state);
        state.count.came += 1;
        let old = if number > state.last {
            state.last = number;
            state.newest.replace(picture)
        } else {
            Some(picture)
        };
        state.count.skipped += u64::from(old.is_some());
        drop(state);
        self.came.notify_all();
        // What it held goes back without anybody waiting for it.
        drop(old);
    }

    pub(crate) fn take(&self) -> Option<Picture> {
        lock(&self.state).newest.take()
    }

    pub(crate) fn wait(&self, most: Duration) -> Option<Picture> {
        let (mut state, _) = self
            .came
            .wait_timeout_while(lock(&self.state), most, |state| {
                state.newest.is_none() && state.ended.is_none()
            })
            .unwrap_or_else(PoisonError::into_inner);
        state.newest.take()
    }

    /// Pictures that came and that nobody could have taken.
    pub(crate) fn skip(&self, pictures: u64) {
        let mut state = lock(&self.state);
        state.count.came += pictures;
        state.count.skipped += pictures;
    }

    /// A picture that came broken.
    pub(crate) fn spoilt(&self) {
        let mut state = lock(&self.state);
        state.count.came += 1;
        state.count.spoilt += 1;
    }

    pub(crate) fn count(&self) -> Count {
        lock(&self.state).count
    }

    pub(crate) fn runs(&self, mode: Mode) {
        lock(&self.state).mode = mode;
    }

    pub(crate) fn mode(&self) -> Mode {
        lock(&self.state).mode
    }

    /// The first reason stands.
    pub(crate) fn end(&self, why: Refused) {
        lock(&self.state).ended.get_or_insert(why);
        self.came.notify_all();
    }

    pub(crate) fn ended(&self) -> Option<Refused> {
        lock(&self.state).ended
    }
}

/// Memory for pictures, used again and again: a fresh page for every 4 KiB of
/// every picture would cost more than filling it.
#[derive(Default)]
pub(crate) struct Home(Mutex<Free>);

#[derive(Default)]
struct Free {
    /// How long each of them is: as the last one that was asked for.
    len: usize,
    buffers: Vec<Vec<u8>>,
}

impl Home {
    /// As many as can be in use at once: one on the shelf, two in somebody's
    /// hands and one in each decoder.
    const MOST: usize = 6;

    /// Some memory, with whatever an earlier picture left in it.
    pub(crate) fn buffer(self: &Arc<Self>, len: usize) -> Buffer {
        let mut free = lock(&self.0);
        if free.len != len {
            *free = Free {
                len,
                buffers: vec![],
            };
        }
        let old = free.buffers.pop();
        drop(free);
        Buffer {
            bytes: old.unwrap_or_else(|| vec![0; len]),
            home: Arc::downgrade(self),
        }
    }
}

/// Some of it, which goes back by itself.
pub(crate) struct Buffer {
    bytes: Vec<u8>,
    home: Weak<Home>,
}

impl Deref for Buffer {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}

impl DerefMut for Buffer {
    fn deref_mut(&mut self) -> &mut [u8] {
        &mut self.bytes
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        if let Some(home) = self.home.upgrade() {
            let mut free = lock(&home.0);
            // One of an earlier size is at the end of its use.
            if free.len == self.bytes.len() && free.buffers.len() < Home::MOST {
                free.buffers.push(std::mem::take(&mut self.bytes));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::tests::picture;

    #[test]
    fn only_the_newest_is_kept_and_it_is_taken_once() {
        let (shelf, home) = (Shelf::new(), Arc::default());
        assert!(shelf.take().is_none());
        for number in 1..=3 {
            shelf.put(number, picture(&home, number as u8));
        }
        assert_eq!(shelf.take().unwrap().bright().bytes[0], 3);
        assert!(shelf.take().is_none());
        let count = shelf.count();
        assert_eq!((count.came, count.skipped, count.spoilt), (3, 2, 0));
    }

    #[test]
    fn one_that_was_decoded_too_late_never_replaces_a_newer_one() {
        let (shelf, home) = (Shelf::new(), Arc::default());
        shelf.put(2, picture(&home, 2));
        shelf.put(1, picture(&home, 1));
        assert_eq!(shelf.take().unwrap().bright().bytes[0], 2);
        // Also after the newer one was taken.
        shelf.put(1, picture(&home, 1));
        assert!(shelf.take().is_none());
        assert_eq!(shelf.count().skipped, 2);
    }

    #[test]
    fn whoever_waits_is_woken_by_a_picture_and_by_the_end() {
        let (shelf, home) = (Shelf::new(), Arc::<Home>::default());
        assert!(shelf.wait(Duration::ZERO).is_none());
        let long = Duration::from_mins(5);
        std::thread::scope(|scope| {
            let waits = scope.spawn(|| shelf.wait(long).is_some());
            shelf.put(1, picture(&home, 1));
            assert!(waits.join().unwrap());
            let waits = scope.spawn(|| shelf.wait(long).is_some());
            shelf.end(Refused::Lost);
            assert!(!waits.join().unwrap());
        });
        shelf.end(Refused::Busy);
        assert_eq!(shelf.ended(), Some(Refused::Lost));
    }

    #[test]
    fn memory_is_used_again_and_never_piles_up() {
        let home = Arc::<Home>::default();
        let first = home.buffer(64);
        let place = first.as_ptr();
        drop(first);
        let again = home.buffer(64);
        assert_eq!(again.as_ptr(), place);
        drop(again);
        let mut many: Vec<_> = (0..20).map(|_| home.buffer(64)).collect();
        let late = many.pop();
        drop(many);
        assert_eq!(lock(&home.0).buffers.len(), Home::MOST);
        // Another size clears out the old one, also what comes back later.
        drop(home.buffer(128));
        drop(late);
        assert_eq!(lock(&home.0).buffers.len(), 1);
        assert_eq!(home.buffer(128).len(), 128);
        // And a picture may outlive its camera.
        let last = home.buffer(128);
        drop(home);
        assert_eq!(last.len(), 128);
    }
}
