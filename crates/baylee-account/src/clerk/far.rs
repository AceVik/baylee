//! An account that lives in another program than the game: in the browser, in
//! a worker of its own, so that its master key never enters the game's memory
//! (`docs/central-login.md` §"The account in another program").
//!
//! The game holds [`Far`], the account's program [`Served`]. What passes
//! between them is bytes; how they travel is the caller's, `postMessage` in a
//! page and a channel in the tests. Both are of one release, so a message that
//! does not read is no older version: the account counts as lost.
use super::{
    Answered, Asked, Clerk, Said,
    errand::{Errand, ErrandWire, Errands, Fetched, FetchedWire},
    wire::{self, Crosses, choice},
};
use crate::{Arrival, Error};
use serde::{Deserialize, Serialize};
#[cfg(feature = "client")]
pub use served::{Keeper, Kept, Served};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
    time::Duration,
};
use zeroize::Zeroizing;

#[cfg(feature = "client")]
mod served;

/// Bytes on their way between the two, wiped when dropped.
pub type Message = Zeroizing<Vec<u8>>;

/// How often an account without Central's push socket asks whether its session
/// still lives.
pub const CHECK_EVERY: Duration = Duration::from_secs(10);
/// How often the Central session is renewed: well inside the 30 minutes one
/// renewal grants.
pub const RENEW_EVERY: Duration = Duration::from_mins(10);
/// How soon a failed renewal is tried again (a Central restarting, or not
/// renewing yet).
pub const RENEW_RETRY: Duration = Duration::from_mins(1);

/// What the game asks about the sign-in. The page itself never sees a
/// password, a code or a key: the player signs in on the website, and what the
/// browser brings back goes to the account's program alone.
pub enum Knock {
    /// Who is signed in: who has just come back from the website, or was
    /// signed in before the page was loaded again.
    Who,
    /// Begins a sign-in.
    Begin,
}

/// The answer to a [`Knock`]. Nothing of it can sign in.
pub enum Opened {
    /// Nobody is signed in.
    Nobody,
    /// Signed in. From here on it answers a clerk.
    Signed(Box<Arrival>),
    /// Where on the website the browser goes now.
    Website(String),
    /// It did not go through, or was not its turn. Asked again, a sign-in that
    /// Central could not be asked about is tried again.
    Refused(Error),
    /// The page was opened with an answer to a sign-in that was not begun here.
    /// It signed nobody in and is worth nothing any more. Asked again, whoever was
    /// signed in before still is.
    NotYours,
}

choice!(Knock as KnockWire { Who, Begin });
choice!(Opened as OpenedWire {
    Nobody,
    Signed(who: Box<Arrival>),
    Website(address: String),
    Refused(why: Error),
    NotYours,
});

/// What the game sends.
#[derive(Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)] // one at a time, never stored in number
enum ToAccount {
    /// Something about the sign-in, and its number.
    Knock(u64, KnockWire),
    /// A question and its number.
    Ask(u64, Asked),
    /// An errand and its number. It has nothing to do with an account, and
    /// several may be out at once.
    Errand(u64, ErrandWire),
    /// The player signs out.
    SignOut,
    /// Somebody uses the page.
    Used,
}

/// What the account sends.
#[derive(Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)] // as above
enum ToGame {
    /// The answer to the knock of that number.
    Opened(u64, OpenedWire),
    /// The answer to the question of that number.
    Said(u64, Answered),
    /// What the errand of that number brought.
    Fetched(u64, FetchedWire),
    /// The account is gone: signed out, revoked, or unreadable. Or, if `unused`, its
    /// session ran out because nobody used the page.
    Gone { unused: bool },
}

/// An answer that arrived.
#[allow(clippy::large_enum_variant)] // as above
enum Heard {
    Opened(Opened),
    Said(Said),
}

struct State {
    send: Box<dyn Fn(Message)>,
    asked: u64,
    answer: Option<Heard>,
    gone: bool,
    unused: bool,
    waker: Option<Waker>,
    sent: u64,
    errands: BTreeMap<u64, Out>,
}

/// An errand that is out.
enum Out {
    Waiting(Option<Waker>),
    There(Box<Fetched>),
}

/// The game's end of an account in another program.
#[derive(Clone)]
pub struct Far(Rc<RefCell<State>>);

impl Far {
    /// `send` hands a message to the account's program and does not answer
    /// from within the call.
    pub fn new(send: impl Fn(Message) + 'static) -> Self {
        Self(Rc::new(RefCell::new(State {
            send: Box::new(send),
            asked: 0,
            answer: None,
            gone: false,
            unused: false,
            waker: None,
            sent: 0,
            errands: BTreeMap::new(),
        })))
    }

    /// The clerk that puts a job's questions to that account.
    #[must_use]
    pub fn clerk(&self) -> Clerk {
        Clerk::far(self.clone())
    }

    /// A message of the account's program arrived.
    pub fn hear(&self, message: &[u8]) {
        let (number, answer) = match wire::read(message) {
            Ok(ToGame::Said(number, answer)) => (number, answer.back().map(Heard::Said)),
            Ok(ToGame::Opened(number, answer)) => (number, Opened::back(answer).map(Heard::Opened)),
            Ok(ToGame::Fetched(number, brought)) => return self.fetched(number, brought),
            Ok(ToGame::Gone { unused }) => {
                self.0.borrow_mut().unused = unused;
                return self.lose();
            }
            Err(_) => return self.lose(),
        };
        let mut state = self.0.borrow_mut();
        // The answer to a job that was dropped is nobody's.
        if number != state.asked {
            return;
        }
        let Ok(answer) = answer else {
            drop(state);
            return self.lose();
        };
        state.answer = Some(answer);
        let waker = state.waker.take();
        drop(state);
        waker.into_iter().for_each(Waker::wake);
    }

    /// The account's program is gone, or said so. No question is answered any
    /// more, and [`Far::work`] drops the job that waits for one.
    pub fn lose(&self) {
        let mut state = self.0.borrow_mut();
        state.gone = true;
        state.answer = None;
        let mut wakers: Vec<_> = state.waker.take().into_iter().collect();
        for errand in std::mem::take(&mut state.errands).into_values() {
            if let Out::Waiting(Some(waker)) = errand {
                wakers.push(waker);
            }
        }
        drop(state);
        wakers.into_iter().for_each(Waker::wake);
    }

    /// Whether the account still answers.
    #[must_use]
    pub fn lives(&self) -> bool {
        !self.0.borrow().gone
    }

    /// Whether it is gone because nobody used the page for as long as a session
    /// lives.
    #[must_use]
    pub fn went_unused(&self) -> bool {
        self.0.borrow().unused
    }

    /// Tells the account's program that somebody uses the page, or that it plays
    /// a game. Without it the session is not renewed.
    pub fn used(&self) {
        self.send(&ToAccount::Used);
    }

    /// Asks the account's program to end the session at Central.
    pub fn sign_out(&self) {
        self.send(&ToAccount::SignOut);
    }

    /// Runs a job to its end, or drops it as soon as the account is gone.
    /// Whoever calls this one job after the other keeps what the desktop's
    /// thread keeps: a job is never interrupted by another.
    pub async fn work(&self, job: impl Future<Output = ()>) -> bool {
        let mut job = std::pin::pin!(job);
        std::future::poll_fn(|context| {
            if !self.lives() {
                return Poll::Ready(false);
            }
            match job.as_mut().poll(context) {
                Poll::Ready(()) => Poll::Ready(true),
                Poll::Pending if !self.lives() => Poll::Ready(false),
                Poll::Pending => {
                    self.0.borrow_mut().waker = Some(context.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }

    /// Asks about the sign-in. Nobody asks this and a clerk at once.
    pub async fn knock(&self, knock: Knock) -> Opened {
        let number = self.next();
        self.send(&ToAccount::Knock(number, knock.out()));
        match Answer(self.clone()).await {
            Heard::Opened(opened) => opened,
            Heard::Said(_) => {
                self.lose();
                std::future::pending().await
            }
        }
    }

    /// Puts one question. The answer never comes once the account is gone.
    pub(super) async fn put(&self, asked: Asked) -> Said {
        let number = self.next();
        self.send(&ToAccount::Ask(number, asked));
        match Answer(self.clone()).await {
            Heard::Said(said) => said,
            Heard::Opened(_) => {
                self.lose();
                std::future::pending().await
            }
        }
    }

    /// The errands this account's program runs, whoever is signed in.
    #[must_use]
    pub fn errands(&self) -> Errands {
        Errands::far(self.clone())
    }

    /// Sends one errand and waits for what it brings; none once the program is
    /// gone.
    pub(super) async fn fetch(&self, errand: Errand) -> Option<Fetched> {
        let number = {
            let mut state = self.0.borrow_mut();
            state.sent += 1;
            let number = state.sent;
            state.errands.insert(number, Out::Waiting(None));
            number
        };
        // Whoever stops waiting takes it off the list.
        let _out = Waits(self, number);
        self.send(&ToAccount::Errand(number, errand.out()));
        std::future::poll_fn(|context| {
            let mut state = self.0.borrow_mut();
            if state.gone {
                return Poll::Ready(None);
            }
            if let Some(Out::There(fetched)) = state.errands.remove(&number) {
                return Poll::Ready(Some(*fetched));
            }
            let waker = context.waker().clone();
            state.errands.insert(number, Out::Waiting(Some(waker)));
            Poll::Pending
        })
        .await
    }

    fn fetched(&self, number: u64, brought: FetchedWire) {
        let Ok(fetched) = Fetched::back(brought) else {
            return self.lose();
        };
        let waker = {
            let mut state = self.0.borrow_mut();
            // What nobody waits for any more is dropped.
            let Some(out) = state.errands.get_mut(&number) else {
                return;
            };
            match std::mem::replace(out, Out::There(Box::new(fetched))) {
                Out::Waiting(waker) => waker,
                Out::There(_) => None,
            }
        };
        waker.into_iter().for_each(Waker::wake);
    }

    fn next(&self) -> u64 {
        let mut state = self.0.borrow_mut();
        state.asked += 1;
        state.answer = None;
        state.asked
    }

    fn send(&self, message: &ToAccount) {
        if !self.lives() {
            return;
        }
        match wire::write(message) {
            Ok(bytes) => (self.0.borrow().send)(bytes),
            Err(_) => self.lose(),
        }
    }
}

/// The answer to the last question.
struct Answer(Far);

impl Future for Answer {
    type Output = Heard;
    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Heard> {
        let mut state = self.0.0.borrow_mut();
        if let Some(answer) = state.answer.take() {
            return Poll::Ready(answer);
        }
        state.waker = Some(context.waker().clone());
        Poll::Pending
    }
}

/// Somebody waits for that errand.
struct Waits<'a>(&'a Far, u64);

impl Drop for Waits<'_> {
    fn drop(&mut self) {
        self.0.0.borrow_mut().errands.remove(&self.1);
    }
}
