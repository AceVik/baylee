//! Carries the letters of calls to Central and back, on a thread and a
//! connection of its own. It opens none of them.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender, TryRecvError};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use baylee_account::call::{CallRequest, CallResponse, DOORS, Signal};
use baylee_account::{Error, calls::Link, chat_api};
use baylee_phone::Door;
use uuid::Uuid;

use super::{Wake, dig::door};
use crate::lobby::central::Handle;

/// How often Central is asked anyway while its push socket stands. That one
/// tells of a letter at once.
const STANDS: Duration = Duration::from_secs(60);
/// While it does not.
const DOWN: Duration = Duration::from_secs(5);
/// While a call waits for an answer.
const WAITS: Duration = Duration::from_secs(1);
/// The longest wait after a failure.
const WORST: Duration = Duration::from_secs(30);
/// What waits before a letter that did not get through goes again. Central
/// takes the same one twice, and the friend's client hears it once.
const AGAIN: [Duration; 3] = [
    Duration::from_millis(250),
    Duration::from_millis(750),
    Duration::from_secs(2),
];

/// What the thread is asked to do.
pub(super) enum Errand {
    Letter {
        tag: String,
        conv: String,
        sealed: Box<chat_api::Sealed>,
    },
    Way {
        conv: String,
        call: Uuid,
        at: Option<String>,
    },
    /// Something may have come.
    Look,
    /// Whether a call waits for an answer.
    Waits(bool),
    /// Says when everything before it is done.
    Done(SyncSender<()>),
}

/// What it brings.
pub(super) enum News {
    /// This Central carries calls.
    Ready,
    Letters(Vec<Signal>),
    /// The gateways this call may go over, if there are any.
    Way(Uuid, Vec<Door>),
    /// The friend's devices are others than those a letter was for.
    Others(String),
}

pub(super) struct Post {
    line: Handle,
    errands: Sender<Errand>,
    news: Mutex<Receiver<News>>,
    /// A letter went since somebody waited for it.
    wrote: bool,
}

impl Post {
    /// For this device of the signed-in account. `None` while the account's
    /// worker has no room.
    pub(super) fn start(line: &Handle, device: String, wake: Wake) -> Option<Self> {
        let (errands, take) = mpsc::channel();
        let (tell, news) = mpsc::channel();
        let (held, looks) = (line.clone(), errands.clone());
        let submitted = line.submit(async move |clerk| {
            let account = clerk.account();
            let Some(link) = account.and_then(baylee_account::Account::call_link) else {
                return;
            };
            let carrier = Carrier {
                link,
                line: held,
                device,
                after: 0,
                known: false,
                tell,
                wake,
            };
            let _ = std::thread::Builder::new()
                .name("call post".into())
                .spawn(move || carrier.run(&take));
        });
        if !submitted {
            return None;
        }
        line.on_call(Some(Box::new(move || {
            let _ = looks.send(Errand::Look);
        })));
        Some(Self {
            line: line.clone(),
            errands,
            news: Mutex::new(news),
            wrote: false,
        })
    }

    /// One without a thread: what it is asked for, and how it is given news.
    #[cfg(test)]
    pub(super) fn bare() -> (Self, Receiver<Errand>, Sender<News>) {
        let (errands, asked) = mpsc::channel();
        let (tell, news) = mpsc::channel();
        let post = Self {
            line: Handle::unavailable_for_test(),
            errands,
            news: Mutex::new(news),
            wrote: false,
        };
        (post, asked, tell)
    }

    /// What came. `Err` once the thread is gone: the sign-in ended, or this
    /// Central carries no calls.
    pub(super) fn news(&self) -> Result<Option<News>, ()> {
        let news = self.news.lock().unwrap_or_else(PoisonError::into_inner);
        match news.try_recv() {
            Ok(news) => Ok(Some(news)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(()),
        }
    }

    pub(super) fn letter(&mut self, tag: String, conv: String, sealed: chat_api::Sealed) {
        self.wrote = true;
        let sealed = Box::new(sealed);
        let _ = self.errands.send(Errand::Letter { tag, conv, sealed });
    }

    pub(super) fn way(&self, conv: String, call: Uuid, at: Option<String>) {
        let _ = self.errands.send(Errand::Way { conv, call, at });
    }

    pub(super) fn waits(&self, waits: bool) {
        let _ = self.errands.send(Errand::Waits(waits));
    }

    /// Waits until the letters have gone, if there are any, but not for long.
    pub(super) fn finish(self, most: Duration) {
        let (done, gone) = mpsc::sync_channel(1);
        if self.wrote && self.errands.send(Errand::Done(done)).is_ok() {
            let _ = gone.recv_timeout(most);
        }
    }
}

impl Drop for Post {
    fn drop(&mut self) {
        // It holds the last other end of the thread's errands.
        self.line.on_call(None);
    }
}

struct Carrier {
    link: Link,
    line: Handle,
    device: String,
    /// The number of the last letter that came.
    after: u64,
    /// Central answered once.
    known: bool,
    tell: Sender<News>,
    wake: Wake,
}

impl Carrier {
    fn run(mut self, errands: &Receiver<Errand>) {
        let (mut waits, mut worse) = (false, Duration::from_millis(500));
        let mut due = Instant::now();
        loop {
            let mut errand = errands.recv_timeout(due.saturating_duration_since(Instant::now()));
            let mut look = false;
            loop {
                if !self.line.is_active() {
                    return;
                }
                match errand {
                    Ok(Errand::Letter { tag, conv, sealed }) => self.letter(tag, &conv, &sealed),
                    Ok(Errand::Way { conv, call, at }) => self.way(&conv, call, at),
                    Ok(Errand::Waits(now)) => {
                        waits = now;
                        look |= now;
                    }
                    Ok(Errand::Done(done)) => drop(done.try_send(())),
                    Ok(Errand::Look) | Err(RecvTimeoutError::Timeout) => look = true,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
                // However often it was told, it looks once.
                match errands.try_recv() {
                    Ok(next) => errand = Ok(next),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return,
                }
            }
            if !look {
                continue;
            }
            due = Instant::now()
                + match self.look() {
                    Ok(()) => {
                        worse = Duration::from_millis(500);
                        if waits {
                            WAITS
                        } else if self.line.ws_live() {
                            STANDS
                        } else {
                            DOWN
                        }
                    }
                    Err(Error::Busy | Error::Unavailable) => {
                        worse = (worse * 2).min(WORST);
                        if waits { WAITS } else { worse }
                    }
                    Err(_) => return,
                };
        }
    }

    fn look(&mut self) -> Result<(), Error> {
        let answer = self.link.ask(CallRequest::Take {
            device: self.device.clone(),
            after: self.after,
        })?;
        let CallResponse::Signals { signals } = answer else {
            return Err(Error::Rejected);
        };
        if !self.known {
            self.known = true;
            self.tell(News::Ready);
        }
        if let Some(last) = signals.last() {
            self.after = self.after.max(last.seq);
            self.tell(News::Letters(signals));
        }
        Ok(())
    }

    /// Asks until there is an answer or the patience is over.
    fn ask(&self, request: impl Fn() -> CallRequest) -> Result<CallResponse, Error> {
        let mut waits = AGAIN.iter();
        loop {
            match self.link.ask(request()) {
                Err(Error::Busy | Error::Unavailable) if self.line.is_active() => {
                    let Some(wait) = waits.next() else {
                        return Err(Error::Unavailable);
                    };
                    std::thread::sleep(*wait);
                }
                answer => return answer,
            }
        }
    }

    fn letter(&self, tag: String, conv: &str, sealed: &chat_api::Sealed) {
        let request = || CallRequest::Send {
            conv: conv.to_owned(),
            sealed: sealed.clone(),
        };
        // Whoever may not be called looks like somebody who does not answer.
        if let Err(Error::Conflict) = self.ask(request) {
            self.tell(News::Others(tag));
        }
    }

    /// Asks Central for the gateways. One that says none leaves the phone with
    /// those it has.
    fn way(&self, conv: &str, call: Uuid, at: Option<String>) {
        let request = || CallRequest::Relay {
            conv: conv.to_owned(),
            call: call.to_string(),
            at: at.clone(),
        };
        let doors = match self.ask(request) {
            Ok(CallResponse::Relay { doors }) => doors,
            _ => Vec::new(),
        };
        let gates = doors.into_iter().take(DOORS);
        let doors = gates.filter_map(|named| self.link.gate(named)).map(door);
        self.tell(News::Way(call, doors.collect()));
    }

    fn tell(&self, news: News) {
        if self.tell.send(news).is_ok() {
            (self.wake)();
        }
    }
}
