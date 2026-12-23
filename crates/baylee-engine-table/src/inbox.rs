//! Reading from the owner on a thread of its own.
//!
//! The reader never waits for the rules: the owner's end is the only sign that
//! the party is over, and it has to be seen while a rules operation runs, even
//! one that never returns.

use crate::Stopped;
use baylee_party_wire::table::{MESSAGE_BYTES, Message, ToTable};
use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError, channel};
use std::time::Instant;

/// The most that may wait to be read by a table busy with its rules. The party
/// program limits what each person sends far below it, so past this the table
/// is not busy but stuck.
const WAITING_BYTES: usize = 64 * 1024 * 1024;

/// What waiting for a message came to.
pub(super) enum Heard {
    /// One came.
    Message(Message<ToTable>),
    /// None came in time.
    Nothing,
}

pub(super) struct Inbox {
    queue: Receiver<(usize, Message<ToTable>)>,
    waiting: Arc<AtomicUsize>,
}

impl Inbox {
    /// Starts reading `input`; `gone` is called once, when nothing more comes.
    pub fn listen(
        mut input: impl Read + Send + 'static,
        gone: impl FnOnce() + Send + 'static,
    ) -> Result<Self, Stopped> {
        let (sender, queue) = channel();
        let waiting = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&waiting);
        std::thread::Builder::new()
            .name("baylee-table-owner".into())
            .spawn(move || {
                while let Ok(bytes) = baylee_worker::frame::read(&mut input, MESSAGE_BYTES) {
                    let size = bytes.len();
                    let Ok(message) = Message::read(bytes) else {
                        break;
                    };
                    if counted.fetch_add(size, Ordering::Relaxed) + size > WAITING_BYTES
                        || sender.send((size, message)).is_err()
                    {
                        break;
                    }
                }
                drop(sender);
                gone();
            })
            .map_err(|_| Stopped::Pipe)?;
        Ok(Self { queue, waiting })
    }

    /// The next message.
    pub fn next(&self) -> Result<Message<ToTable>, Stopped> {
        let taken = self.queue.recv().map_err(|_| Stopped::Gone)?;
        Ok(self.take(taken))
    }

    /// The next message, if one is there or comes before `until`; without a
    /// time, however long it takes.
    pub fn until(&self, until: Option<Instant>) -> Result<Heard, Stopped> {
        let Some(until) = until else {
            return self.next().map(Heard::Message);
        };
        let left = until.saturating_duration_since(Instant::now());
        match self.queue.recv_timeout(left) {
            Ok(taken) => Ok(Heard::Message(self.take(taken))),
            Err(RecvTimeoutError::Timeout) => Ok(Heard::Nothing),
            Err(RecvTimeoutError::Disconnected) => Err(Stopped::Gone),
        }
    }

    /// A message that is there already.
    pub fn ready(&self) -> Result<Heard, Stopped> {
        match self.queue.try_recv() {
            Ok(taken) => Ok(Heard::Message(self.take(taken))),
            Err(TryRecvError::Empty) => Ok(Heard::Nothing),
            Err(TryRecvError::Disconnected) => Err(Stopped::Gone),
        }
    }

    fn take(&self, (size, message): (usize, Message<ToTable>)) -> Message<ToTable> {
        self.waiting.fetch_sub(size, Ordering::Relaxed);
        message
    }
}
