//! The account's end of [`super::Far`].
use super::{
    super::wire::{self, Crosses},
    CHECK_EVERY, Knock, Message, Opened, RENEW_EVERY, RENEW_RETRY, ToAccount, ToGame,
};
use crate::{Account, Endpoint, Error, PairedSession, PairingClaim};
use web_time::Instant;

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
