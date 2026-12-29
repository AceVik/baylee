//! The account's end of [`super::Far`].
use super::{
    super::{
        errand::Errand,
        wire::{self, Crosses},
    },
    CHECK_EVERY, Knock, Message, Opened, RENEW_EVERY, RENEW_RETRY, ToAccount, ToGame,
};
use crate::{
    Account, Endpoint, Error,
    account::{FromThePage, is_past},
};
use web_time::Instant;
use zeroize::Zeroizing;

/// What outlasts the account's program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// A sign-in while the browser is on the website.
    SignIn,
    /// The session and the master key.
    Session,
}

/// Where it is kept, sealed.
#[allow(async_fn_in_trait)] // one thread, and no caller but this one
pub trait Keeper {
    /// Keeps `plain` in place of whatever was kept as `what`.
    ///
    /// # Errors
    /// Nothing is kept here.
    async fn keep(&self, what: Kept, plain: &Zeroizing<Vec<u8>>) -> Result<(), Error>;
    /// What was kept as `what`, if it is there and whole.
    async fn take(&self, what: Kept) -> Option<Zeroizing<Vec<u8>>>;
    /// Forgets it.
    async fn forget(&self, what: Kept);
}

/// The account's end: it signs in, answers what arrives and keeps the session
/// alive.
pub struct Served<K> {
    central: Endpoint,
    keeper: K,
    stands: Stands,
    /// What is kept of the session now.
    kept: Option<Zeroizing<Vec<u8>>>,
    check_at: Instant,
    renew_at: Instant,
    /// Whether somebody has used the page since the last renewal. A page nobody
    /// uses is not renewed, and its session ends by itself.
    used: bool,
    /// When Central ends the session without another renewal, in Unix seconds.
    until: Option<i64>,
}

/// Who is there.
enum Stands {
    /// Nobody yet, and what came of the last try, until it was told.
    Outside(Option<Opened>),
    /// The account, and its name where it was told.
    In(Box<FromThePage>),
    Gone,
}

impl<K: Keeper> Served<K> {
    /// Waits for a sign-in at `central`.
    #[must_use]
    pub fn at_the_door(central: Endpoint, keeper: K) -> Self {
        let now = Instant::now();
        Self {
            central,
            keeper,
            stands: Stands::Outside(None),
            kept: None,
            check_at: now + CHECK_EVERY,
            renew_at: now + RENEW_EVERY,
            used: false,
            until: None,
        }
    }

    /// The page was opened with `fragment` in its address. One with a code in it
    /// answers a sign-in: it finishes the one that waits, or, if it answers
    /// another, is spent and signs nobody in, and the one that waits goes on
    /// waiting: anybody can send the player a link with a code in it. With any other the session that was
    /// kept is taken up, and a sign-in that waits goes on waiting. The fragment is
    /// the first thing this program hears, long before the game runs, because a
    /// code is good for a minute.
    pub async fn arrive(&mut self, fragment: &str) {
        if !matches!(self.stands, Stands::Outside(_)) {
            return;
        }
        if !Account::answers_a_sign_in(fragment) {
            return self.take_up().await;
        }
        let away = self.keeper.take(Kept::SignIn).await;
        let Some(begun) = away.and_then(|away| Account::begun(&self.central, &away, fragment))
        else {
            Account::not_begun_here(&self.central, fragment);
            self.stands = Stands::Outside(Some(Opened::NotYours));
            return;
        };
        self.keeper.forget(Kept::SignIn).await;
        match Account::back_from_the_website(&self.central, begun, fragment) {
            Ok(account) => self.enter(account).await,
            Err(why) => self.stands = Stands::Outside(Some(Opened::Refused(why))),
        }
    }

    /// Takes up what was kept. A session that has ended is forgotten; one that
    /// Central could not be asked about stays for the next try.
    async fn take_up(&mut self) {
        let Some(kept) = self.keeper.take(Kept::Session).await else {
            self.stands = Stands::Outside(None);
            return;
        };
        match Account::take_up(&self.central, &kept) {
            Ok(account) => self.enter(account).await,
            Err(Error::Rejected) => {
                self.keeper.forget(Kept::Session).await;
                self.stands = Stands::Outside(None);
            }
            Err(why) => self.stands = Stands::Outside(Some(Opened::Refused(why))),
        }
    }

    async fn enter(&mut self, account: FromThePage) {
        // Whoever signs in or loads the page is there. The renewal, due at once,
        // also tells when the session ends.
        let now = Instant::now();
        (self.check_at, self.renew_at, self.used) = (now + CHECK_EVERY, now, true);
        self.stands = Stands::In(Box::new(account));
        self.put_away().await;
    }

    /// Keeps the session as it is now, if it is not kept so already. One that
    /// cannot be kept ends with the page.
    async fn put_away(&mut self) {
        let Stands::In(account) = &self.stands else {
            return;
        };
        let Ok(plain) = account.0.put_away(self.until) else {
            return;
        };
        if self.kept.as_ref() != Some(&plain)
            && self.keeper.keep(Kept::Session, &plain).await.is_ok()
        {
            self.kept = Some(plain);
        }
    }

    /// Whether there is still an account to serve, or one may come.
    #[must_use]
    pub const fn lives(&self) -> bool {
        !matches!(self.stands, Stands::Gone)
    }

    /// Answers one message. To a sign-out, and to whatever comes after it, the
    /// answer is that the account is gone.
    pub async fn hear(&mut self, message: &[u8]) -> Option<Message> {
        if !self.lives() {
            return self.gone(false).await;
        }
        let answer = match (wire::read(message), &mut self.stands) {
            (Ok(ToAccount::Ask(number, asked)), Stands::In(account)) => asked
                .back()
                .and_then(|ask| account.0.answer(ask).out())
                .and_then(|answer| wire::write(&ToGame::Said(number, answer))),
            (Ok(ToAccount::Knock(number, knock)), _) => match Knock::back(knock) {
                Ok(knock) => {
                    let opened = self.knock(knock).await.unwrap_or_else(Opened::Refused);
                    wire::write(&ToGame::Opened(number, opened.out()))
                }
                Err(why) => Err(why),
            },
            (Ok(ToAccount::Errand(number, errand)), _) => Errand::back(errand)
                .map(|errand| errand.run(&self.central))
                .and_then(|brought| wire::write(&ToGame::Fetched(number, brought.out()))),
            (Ok(ToAccount::Used), _) => {
                self.used = true;
                return None;
            }
            // A sign-out, a question to nobody, or no message at all.
            (Ok(ToAccount::SignOut | ToAccount::Ask(..)) | Err(_), _) => Err(Error::Rejected),
        };
        match answer {
            Ok(answer) => Some(answer),
            Err(_) => self.sign_out().await,
        }
    }

    async fn knock(&mut self, knock: Knock) -> Result<Opened, Error> {
        // Told once why the last try came to nothing; asked again, what is kept
        // is tried again.
        if matches!((&knock, &self.stands), (Knock::Who, Stands::Outside(None))) {
            self.take_up().await;
        }
        match (knock, &mut self.stands) {
            (Knock::Who, Stands::In(account)) => {
                let handle = account.1.clone();
                Ok(Opened::Signed(Box::new(account.0.arrival(handle))))
            }
            (Knock::Who, Stands::Outside(why)) => Ok(why.take().unwrap_or(Opened::Nobody)),
            (Knock::Begin, Stands::Outside(_)) => {
                let (address, away) = Account::leave_for_the_website(&self.central)?;
                self.keeper.keep(Kept::SignIn, &away).await?;
                Ok(Opened::Website(address))
            }
            (Knock::Begin, Stands::In(_)) | (_, Stands::Gone) => Err(Error::Rejected),
        }
    }

    /// The time is `now`: renews the session, if the page was used since the
    /// last time, and asks whether it lives, each when it is due. Says so once it
    /// has ended.
    pub async fn tick(&mut self, now: Instant) -> Option<Message> {
        let Stands::In(account) = &self.stands else {
            return None;
        };
        if now >= self.check_at {
            if account.0.check_active() == Err(Error::Rejected) {
                let unused = !self.used && self.until.is_some_and(is_past);
                return self.gone(unused).await;
            }
            self.check_at = now + CHECK_EVERY;
        }
        if self.used && now >= self.renew_at {
            if let Ok(until) = account.0.renew() {
                self.used = false;
                self.until = Some(until);
                self.renew_at = now + RENEW_EVERY;
                self.put_away().await;
            } else {
                // It does not say why. Whether the session has ended is asked next.
                (self.renew_at, self.check_at) = (now + RENEW_RETRY, now);
            }
        }
        None
    }

    /// Ends the session at Central too, so that a game that failed leaves none
    /// behind.
    async fn sign_out(&mut self) -> Option<Message> {
        if let Stands::In(account) = std::mem::replace(&mut self.stands, Stands::Gone) {
            let (account, _) = *account;
            let _ = account.logout();
        }
        self.gone(false).await
    }

    /// The keys are wiped with the account, and nothing of it stays kept.
    async fn gone(&mut self, unused: bool) -> Option<Message> {
        self.stands = Stands::Gone;
        self.kept = None;
        self.keeper.forget(Kept::Session).await;
        wire::write(&ToGame::Gone { unused }).ok()
    }
}
