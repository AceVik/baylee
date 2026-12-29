//! The account's end of [`super::Far`].
use super::{
    super::{
        errand::Errand,
        wire::{self, Crosses},
    },
    CHECK_EVERY, Knock, Message, Opened, RENEW_EVERY, RENEW_RETRY, ToAccount, ToGame,
};
use crate::{Account, Endpoint, Error};
use web_time::Instant;
use zeroize::Zeroizing;

/// The page's sign-in, as Central's library does it (baylee-central
/// `docs/page-sign-in.md` §"In the client library"). A trait only until that
/// library is pinned.
pub trait Door {
    /// Begins a sign-in: where the browser goes, and what is put away for the
    /// time it is there.
    ///
    /// # Errors
    /// There is no sign-in here.
    fn begin(&self, central: &Endpoint) -> Result<(String, Zeroizing<Vec<u8>>), Error>;
    /// Finishes the sign-in that was put away with the fragment the browser
    /// came back with. It counts once, whatever comes of it.
    ///
    /// # Errors
    /// The fragment answers another question, or Central turned it away.
    fn redeem(&self, central: &Endpoint, begun: &[u8], fragment: &str) -> Result<Account, Error>;
    /// The session and the master key, for after a reload.
    ///
    /// # Errors
    /// The session cannot be put away.
    fn put_away(&self, account: &Account) -> Result<Zeroizing<Vec<u8>>, Error>;
    /// Takes up what [`Self::put_away`] gave, and asks Central at once.
    ///
    /// # Errors
    /// `Rejected` once the session has ended.
    fn take_up(&self, central: &Endpoint, kept: &[u8]) -> Result<Account, Error>;
}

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
pub struct Served<K, D> {
    central: Endpoint,
    keeper: K,
    door: D,
    stands: Stands,
    /// What is kept of the session now.
    kept: Option<Zeroizing<Vec<u8>>>,
    check_at: Instant,
    renew_at: Instant,
}

/// Who is there.
enum Stands {
    /// Nobody yet, and why the last try came to nothing, until it was told.
    Outside(Option<Error>),
    In(Box<Account>),
    Gone,
}

impl<K: Keeper, D: Door> Served<K, D> {
    /// Waits for a sign-in at `central`.
    #[must_use]
    pub fn at_the_door(central: Endpoint, keeper: K, door: D) -> Self {
        let now = Instant::now();
        Self {
            central,
            keeper,
            door,
            stands: Stands::Outside(None),
            kept: None,
            check_at: now + CHECK_EVERY,
            renew_at: now + RENEW_EVERY,
        }
    }

    /// The page was opened with `fragment` in its address: finishes a sign-in
    /// it answers, or takes up the session that was kept. The fragment is the
    /// first thing this program hears, long before the game runs, because a
    /// code is good for a minute.
    pub async fn arrive(&mut self, fragment: &str) {
        if !matches!(self.stands, Stands::Outside(_)) {
            return;
        }
        if fragment.trim_start_matches('#').is_empty() {
            return self.take_up().await;
        }
        let begun = self.keeper.take(Kept::SignIn).await;
        self.keeper.forget(Kept::SignIn).await;
        let account = begun
            .ok_or(Error::Rejected)
            .and_then(|begun| self.door.redeem(&self.central, &begun, fragment));
        match account {
            Ok(account) => self.enter(account).await,
            Err(why) => self.stands = Stands::Outside(Some(why)),
        }
    }

    /// Takes up what was kept. A session that has ended is forgotten; one that
    /// Central could not be asked about stays for the next try.
    async fn take_up(&mut self) {
        let Some(kept) = self.keeper.take(Kept::Session).await else {
            self.stands = Stands::Outside(None);
            return;
        };
        match self.door.take_up(&self.central, &kept) {
            Ok(account) => self.enter(account).await,
            Err(Error::Rejected) => {
                self.keeper.forget(Kept::Session).await;
                self.stands = Stands::Outside(None);
            }
            Err(why) => self.stands = Stands::Outside(Some(why)),
        }
    }

    async fn enter(&mut self, account: Account) {
        let now = Instant::now();
        (self.check_at, self.renew_at) = (now + CHECK_EVERY, now + RENEW_EVERY);
        self.stands = Stands::In(Box::new(account));
        self.put_away().await;
    }

    /// Keeps the session as it is now, if it is not kept so already. One that
    /// cannot be kept ends with the page.
    async fn put_away(&mut self) {
        let Stands::In(account) = &self.stands else {
            return;
        };
        let Ok(plain) = self.door.put_away(account) else {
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
            return self.gone().await;
        }
        let answer = match (wire::read(message), &mut self.stands) {
            (Ok(ToAccount::Ask(number, asked)), Stands::In(account)) => asked
                .back()
                .and_then(|ask| account.answer(ask).out())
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
                Ok(Opened::Signed(Box::new(account.arrival(None))))
            }
            (Knock::Who, Stands::Outside(why)) => why.take().map_or(Ok(Opened::Nobody), Err),
            (Knock::Begin, Stands::Outside(_)) => {
                let (address, begun) = self.door.begin(&self.central)?;
                self.keeper.keep(Kept::SignIn, &begun).await?;
                Ok(Opened::Website(address))
            }
            (Knock::Begin, Stands::In(_)) | (_, Stands::Gone) => Err(Error::Rejected),
        }
    }

    /// The time is `now`: renews the session and asks whether it lives, each
    /// when it is due. Says so once it has ended.
    pub async fn tick(&mut self, now: Instant) -> Option<Message> {
        let Stands::In(account) = &self.stands else {
            return None;
        };
        if now >= self.check_at {
            if account.check_active() == Err(Error::Rejected) {
                return self.gone().await;
            }
            self.check_at = now + CHECK_EVERY;
        }
        if now >= self.renew_at {
            let renewed = account.renew().is_ok();
            self.renew_at = now + if renewed { RENEW_EVERY } else { RENEW_RETRY };
            if renewed {
                self.put_away().await;
            }
        }
        None
    }

    /// Ends the session at Central too, so that a game that failed leaves none
    /// behind.
    async fn sign_out(&mut self) -> Option<Message> {
        if let Stands::In(account) = std::mem::replace(&mut self.stands, Stands::Gone) {
            let _ = account.logout();
        }
        self.gone().await
    }

    /// The keys are wiped with the account, and nothing of it stays kept.
    async fn gone(&mut self) -> Option<Message> {
        self.stands = Stands::Gone;
        self.kept = None;
        self.keeper.forget(Kept::Session).await;
        wire::write(&ToGame::Gone).ok()
    }
}
