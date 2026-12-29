//! An account that lives in another program than the game: in the browser, in
//! a worker of its own, so that its master key never enters the game's memory
//! (`docs/central-login.md` §"The account in another program").
//!
//! The game holds [`Far`], the account's program [`Served`]. What passes
//! between them is bytes; how they travel is the caller's, `postMessage` in a
//! page and a channel in the tests. Both are of one release, so a message that
//! does not read is no older version: the account counts as lost.
use super::{Answered, Asked, Clerk, Said, wire};
use crate::{Account, Error};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    pin::Pin,
    rc::Rc,
    task::{Context, Poll, Waker},
    time::Duration,
};
use web_time::Instant;
use zeroize::Zeroizing;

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

/// What the game sends.
#[derive(Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)] // one at a time, never stored in number
enum ToAccount {
    /// A question and its number.
    Ask(u64, Asked),
    /// The player signs out.
    SignOut,
}

/// What the account sends.
#[derive(Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)] // as above
enum ToGame {
    /// The answer to the question of that number.
    Said(u64, Answered),
    /// The account is gone: signed out, revoked, or unreadable.
    Gone,
}

struct State {
    send: Box<dyn Fn(Message)>,
    asked: u64,
    answer: Option<Said>,
    gone: bool,
    waker: Option<Waker>,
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
            waker: None,
        })))
    }

    /// The clerk that puts a job's questions to that account.
    #[must_use]
    pub fn clerk(&self) -> Clerk {
        Clerk::far(self.clone())
    }

    /// A message of the account's program arrived.
    pub fn hear(&self, message: &[u8]) {
        match wire::read(message) {
            Ok(ToGame::Said(number, answer)) => {
                let mut state = self.0.borrow_mut();
                // The answer to a job that was dropped is nobody's.
                if number != state.asked {
                    return;
                }
                let Ok(answer) = answer.back() else {
                    drop(state);
                    return self.lose();
                };
                state.answer = Some(answer);
                let waker = state.waker.take();
                drop(state);
                waker.into_iter().for_each(Waker::wake);
            }
            Ok(ToGame::Gone) | Err(_) => self.lose(),
        }
    }

    /// The account's program is gone, or said so. No question is answered any
    /// more, and [`Far::work`] drops the job that waits for one.
    pub fn lose(&self) {
        let mut state = self.0.borrow_mut();
        state.gone = true;
        state.answer = None;
        let waker = state.waker.take();
        drop(state);
        waker.into_iter().for_each(Waker::wake);
    }

    /// Whether the account still answers.
    #[must_use]
    pub fn lives(&self) -> bool {
        !self.0.borrow().gone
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

    /// Puts one question. The answer never comes once the account is gone.
    pub(super) fn put(&self, asked: Asked) -> Answer {
        let number = {
            let mut state = self.0.borrow_mut();
            state.asked += 1;
            state.answer = None;
            state.asked
        };
        self.send(&ToAccount::Ask(number, asked));
        Answer(self.clone())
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
pub(super) struct Answer(Far);

impl Future for Answer {
    type Output = Said;
    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Said> {
        let mut state = self.0.0.borrow_mut();
        if let Some(answer) = state.answer.take() {
            return Poll::Ready(answer);
        }
        state.waker = Some(context.waker().clone());
        Poll::Pending
    }
}

/// The account's end: it answers what arrives and keeps the session alive.
pub struct Served {
    account: Option<Account>,
    check_at: Instant,
    renew_at: Instant,
}

impl Served {
    /// Serves a signed-in account.
    #[must_use]
    pub fn new(account: Account) -> Self {
        let now = Instant::now();
        Self {
            account: Some(account),
            check_at: now + CHECK_EVERY,
            renew_at: now + RENEW_EVERY,
        }
    }

    /// Whether there is still an account to serve.
    #[must_use]
    pub const fn lives(&self) -> bool {
        self.account.is_some()
    }

    /// Answers one message; there is nothing to say to a sign-out but that the
    /// account is gone.
    pub fn hear(&mut self, message: &[u8]) -> Option<Message> {
        let account = self.account.as_mut()?;
        let answer = match wire::read(message) {
            Ok(ToAccount::Ask(number, asked)) => asked
                .back()
                .and_then(|ask| account.answer(ask).out())
                .and_then(|answer| wire::write(&ToGame::Said(number, answer))),
            Ok(ToAccount::SignOut) => {
                if let Some(account) = self.account.take() {
                    let _ = account.logout();
                }
                Err(Error::Rejected)
            }
            Err(error) => Err(error),
        };
        answer.map_or_else(|_| self.gone(), Some)
    }

    /// The time is `now`: renews the session and asks whether it lives, each
    /// when it is due. Says so once it has ended.
    pub fn tick(&mut self, now: Instant) -> Option<Message> {
        let account = self.account.as_ref()?;
        if now >= self.check_at {
            if account.check_active() == Err(Error::Rejected) {
                return self.gone();
            }
            self.check_at = now + CHECK_EVERY;
        }
        if now >= self.renew_at {
            let next = if account.renew().is_ok() {
                RENEW_EVERY
            } else {
                RENEW_RETRY
            };
            self.renew_at = now + next;
        }
        None
    }

    /// The keys are wiped with the account.
    fn gone(&mut self) -> Option<Message> {
        self.account = None;
        wire::write(&ToGame::Gone).ok()
    }
}
