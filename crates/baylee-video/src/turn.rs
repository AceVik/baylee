//! Whoever opened NVIDIA's encoder first in this process closes it last.
//!
//! The driver has one thread for all sessions. It belongs to the first one, and
//! if that one closes while another is open, the thread reads its memory all
//! the same and the process ends (seen with 595.112, and with `libavcodec` in
//! front of it as well). So one that closes too early waits here until the
//! others are gone.

use std::{
    ops::{Deref, DerefMut},
    sync::{Mutex, MutexGuard, PoisonError},
};

/// All sessions of a driver.
pub struct Turns(Mutex<State>);

struct State {
    /// How many are in use.
    open: u32,
    next: u64,
    /// The one that has to close last.
    first: Option<u64>,
    /// It, when nobody uses it any more.
    waits: Option<Box<dyn Send>>,
}

/// NVIDIA's.
pub static NVIDIA: Turns = Turns::new();

/// A session that closes when it is its turn.
pub struct Turn<T: Send + 'static> {
    session: Option<T>,
    number: u64,
    turns: &'static Turns,
}

impl Turns {
    pub const fn new() -> Self {
        Self(Mutex::new(State {
            open: 0,
            next: 0,
            first: None,
            waits: None,
        }))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Opens a session. None opens or closes meanwhile, so that it is known
    /// which one was first.
    pub fn open<T: Send, E>(
        &'static self,
        open: impl FnOnce() -> Result<T, E>,
    ) -> Result<Turn<T>, E> {
        let mut state = self.state();
        let session = Some(open()?);
        let number = state.next;
        state.next += 1;
        state.open += 1;
        state.first.get_or_insert(number);
        Ok(Turn {
            session,
            number,
            turns: self,
        })
    }
}

impl<T: Send> Drop for Turn<T> {
    fn drop(&mut self) {
        let mut state = self.turns.state();
        state.open -= 1;
        if state.first == Some(self.number) && state.open > 0 {
            // It keeps its memory and its place among the driver's sessions
            // until then. There is never more than this one.
            state.waits = self.session.take().map(|one| Box::new(one) as _);
            return;
        }
        self.session = None;
        if state.open == 0 {
            state.waits = None;
            state.first = None;
        }
    }
}

const TAKEN: &str = "only its end takes a session away";

impl<T: Send> Deref for Turn<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.session.as_ref().expect(TAKEN)
    }
}

impl<T: Send> DerefMut for Turn<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.session.as_mut().expect(TAKEN)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    /// Writes down when it closes.
    struct One(char, Arc<Mutex<String>>);

    impl Drop for One {
        fn drop(&mut self) {
            self.1.lock().unwrap().push(self.0);
        }
    }

    #[test]
    fn the_first_one_closes_last() {
        static TURNS: Turns = Turns::new();
        let closed = Arc::<Mutex<String>>::default();
        let open = |name| TURNS.open(|| Ok::<_, ()>(One(name, closed.clone())));
        let seen = || closed.lock().unwrap().clone();

        // Alone it goes at once, and the next one is the first again.
        drop(open('a'));
        assert_eq!(seen(), "a");

        let (first, second) = (open('b'), open('c'));
        drop(first);
        assert_eq!(seen(), "a", "it waits");
        let third = open('d');
        drop(second);
        assert_eq!(seen(), "ac");
        // One that is refused changes nothing.
        assert!(TURNS.open(|| Err::<One, ()>(())).is_err());
        drop(third);
        assert_eq!(seen(), "acdb", "and goes when nobody is left");

        let (first, second) = (open('e'), open('f'));
        drop(second);
        drop(first);
        assert_eq!(seen(), "acdbfe");
    }
}
