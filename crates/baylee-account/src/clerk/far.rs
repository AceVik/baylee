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
    wire::{self, Crosses, choice},
};
use crate::{Account, Endpoint, Error, PairedSession, PairingClaim};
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

/// What the game asks while nobody is signed in. A page signs in as a client
/// paired on the website does: no password is ever typed here.
pub enum Knock {
    /// Claims the pairing a link names, by its handle and its one-time secret.
    Claim((Zeroizing<[u8; 32]>, Zeroizing<[u8; 32]>)),
    /// Whether the player approved it on the website.
    Approved,
    /// Takes the approved pairing's session.
    Redeem,
    /// The player says that this is their account.
    Accept,
    /// The player says no.
    Decline,
}

/// The answer to a [`Knock`]. Nothing of it can sign in.
pub enum Opened {
    /// The six characters the website shows beside its button.
    Claimed(String),
    /// Whether it is approved.
    Approved(bool),
    /// Whom the session signs in as, for the player's question.
    Redeemed(String),
    /// Signed in, and the account's `Name#tag`. From here on it answers a
    /// clerk.
    Signed(String),
    /// The session has ended again.
    Declined,
    /// It did not go through, or was not its turn.
    Refused(Error),
}

choice!(Knock as KnockWire {
    Claim(link: (Zeroizing<[u8; 32]>, Zeroizing<[u8; 32]>)),
    Approved,
    Redeem,
    Accept,
    Decline,
});
choice!(Opened as OpenedWire {
    Claimed(code: String),
    Approved(yes: bool),
    Redeemed(who: String),
    Signed(handle: String),
    Declined,
    Refused(why: Error),
});

/// What the game sends.
#[derive(Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)] // one at a time, never stored in number
enum ToAccount {
    /// Something before the sign-in, and its number.
    Knock(u64, KnockWire),
    /// A question and its number.
    Ask(u64, Asked),
    /// The player signs out.
    SignOut,
}

/// What the account sends.
#[derive(Serialize, Deserialize)]
#[allow(clippy::large_enum_variant)] // as above
enum ToGame {
    /// The answer to the knock of that number.
    Opened(u64, OpenedWire),
    /// The answer to the question of that number.
    Said(u64, Answered),
    /// The account is gone: signed out, revoked, or unreadable.
    Gone,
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
        let (number, answer) = match wire::read(message) {
            Ok(ToGame::Said(number, answer)) => (number, answer.back().map(Heard::Said)),
            Ok(ToGame::Opened(number, answer)) => (number, Opened::back(answer).map(Heard::Opened)),
            Ok(ToGame::Gone) | Err(_) => return self.lose(),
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

    /// Asks before the sign-in. Nobody asks this and a clerk at once.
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

/// The account's end: it answers what arrives and keeps the session alive.
pub struct Served {
    stands: Stands,
    check_at: Instant,
    renew_at: Instant,
}

/// How far the sign-in has come.
enum Stands {
    Outside(Endpoint),
    Claimed(Endpoint, Box<PairingClaim>),
    Redeemed(Endpoint, Box<PairedSession>),
    In(Box<Account>),
    Gone,
}

impl Served {
    /// Serves a signed-in account.
    #[must_use]
    pub fn new(account: Account) -> Self {
        Self::standing(Stands::In(Box::new(account)))
    }

    /// Waits for a sign-in at `central`.
    #[must_use]
    pub fn at_the_door(central: Endpoint) -> Self {
        Self::standing(Stands::Outside(central))
    }

    fn standing(stands: Stands) -> Self {
        let now = Instant::now();
        Self {
            stands,
            check_at: now + CHECK_EVERY,
            renew_at: now + RENEW_EVERY,
        }
    }

    /// Whether there is still an account to serve, or one may come.
    #[must_use]
    pub const fn lives(&self) -> bool {
        !matches!(self.stands, Stands::Gone)
    }

    /// Answers one message. To a sign-out, and to whatever comes after it, the
    /// answer is that the account is gone.
    pub fn hear(&mut self, message: &[u8]) -> Option<Message> {
        if !self.lives() {
            return self.gone();
        }
        let answer = match (wire::read(message), &mut self.stands) {
            (Ok(ToAccount::Ask(number, asked)), Stands::In(account)) => asked
                .back()
                .and_then(|ask| account.answer(ask).out())
                .and_then(|answer| wire::write(&ToGame::Said(number, answer))),
            (Ok(ToAccount::Knock(number, knock)), _) => Knock::back(knock)
                .map(|knock| self.knock(knock).unwrap_or_else(Opened::Refused))
                .and_then(|opened| wire::write(&ToGame::Opened(number, opened.out()))),
            // A sign-out, a question to nobody, or no message at all.
            (Ok(ToAccount::SignOut | ToAccount::Ask(..)) | Err(_), _) => Err(Error::Rejected),
        };
        answer.map_or_else(|_| self.sign_out(), Some)
    }

    /// One step of the sign-in. A step out of its turn is refused and changes
    /// nothing. A no, and a pairing or session that came to nothing, lead back
    /// outside, where another link may be claimed.
    fn knock(&mut self, knock: Knock) -> Result<Opened, Error> {
        match knock {
            Knock::Claim((handle, secret)) => {
                let (Stands::Outside(central) | Stands::Claimed(central, _)) = &self.stands else {
                    return Err(Error::Rejected);
                };
                let central = central.clone();
                let claim = Account::claim_pairing(central.clone(), &handle, &secret)?;
                let code = claim.comparison_code();
                self.stands = Stands::Claimed(central, Box::new(claim));
                Ok(Opened::Claimed(code))
            }
            Knock::Approved => match &self.stands {
                Stands::Claimed(_, claim) => claim.approved().map(Opened::Approved),
                _ => Err(Error::Rejected),
            },
            Knock::Redeem => {
                let Stands::Claimed(central, _) = &self.stands else {
                    return Err(Error::Rejected);
                };
                let central = central.clone();
                let outside = Stands::Outside(central.clone());
                let Stands::Claimed(_, claim) = std::mem::replace(&mut self.stands, outside) else {
                    return Err(Error::Rejected);
                };
                let paired = claim.redeem()?;
                let who = paired.who();
                self.stands = Stands::Redeemed(central, Box::new(paired));
                Ok(Opened::Redeemed(who))
            }
            Knock::Accept | Knock::Decline => {
                let Stands::Redeemed(central, _) = &self.stands else {
                    return Err(Error::Rejected);
                };
                let outside = Stands::Outside(central.clone());
                let Stands::Redeemed(_, paired) = std::mem::replace(&mut self.stands, outside)
                else {
                    return Err(Error::Rejected);
                };
                if matches!(knock, Knock::Decline) {
                    let _ = paired.decline();
                    return Ok(Opened::Declined);
                }
                let handle = paired.profile_handle();
                *self = Self::new(paired.accept()?);
                Ok(Opened::Signed(handle))
            }
        }
    }

    /// The time is `now`: renews the session and asks whether it lives, each
    /// when it is due. Says so once it has ended.
    pub fn tick(&mut self, now: Instant) -> Option<Message> {
        let Stands::In(account) = &self.stands else {
            return None;
        };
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
    /// Ends the session at Central too, so that a game that failed leaves none
    /// behind. One not accepted yet ends when it is dropped.
    fn sign_out(&mut self) -> Option<Message> {
        if let Stands::In(account) = std::mem::replace(&mut self.stands, Stands::Gone) {
            let _ = account.logout();
        }
        self.gone()
    }

    fn gone(&mut self) -> Option<Message> {
        self.stands = Stands::Gone;
        wire::write(&ToGame::Gone).ok()
    }
}
