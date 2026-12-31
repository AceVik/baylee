//! The assistant at Baylee Central (baylee-central
//! `central:docs/website/assistant.md`, `docs/client/assistant.md` §"The
//! assistant"): Central asks a model; the client sends the player's words
//! and shows the checked answer. Each call is one short exchange on the
//! account worker; the client paces the polling.
//!
//! The SDK holds every answer to its ask before it returns one, so a filter
//! with a key the search does not know, a table outside its bounds or a
//! note shaped like a link never reaches a caller.
use super::{Account, Error};
use crate::said::{Polled, Started};
use central_api::assistant::{Ask, Language, Offer, Tier};

impl Account {
    /// What the assistant offers this account now. A Central without the
    /// assistant answers [`Error::Rejected`]: read it as nothing offered,
    /// never as the session's end.
    ///
    /// # Errors
    /// A rejected session or request, an implausible offer and transport
    /// failures.
    pub fn assistant_offer(&self) -> Result<Offer, Error> {
        self.session.assistant_offer(&self.http)
    }

    /// Start a job for `ask` at `tier`, its note in `language`.
    ///
    /// # Errors
    /// An ask out of its bounds (never sent), a rejected session and
    /// transport failures.
    pub fn assistant_ask(
        &self,
        tier: Tier,
        language: Language,
        ask: Ask,
    ) -> Result<Started, Error> {
        self.session
            .assistant_ask(&self.http, tier, language, ask)
            .map(Into::into)
    }

    /// How `job`, started for `ask`, stands; a done job's answer is held to
    /// `ask` first.
    ///
    /// # Errors
    /// An answer out of its bounds, a rejected session and transport
    /// failures.
    pub fn assistant_poll(&self, job: [u8; 16], ask: &Ask) -> Result<Polled, Error> {
        self.session
            .assistant_poll(&self.http, job, ask)
            .map(Into::into)
    }

    /// Drop `job`; its answer, if one comes, is thrown away. `true` when it
    /// was dropped, `false` when it was gone already.
    ///
    /// # Errors
    /// A rejected session and transport failures.
    pub fn assistant_cancel(&self, job: [u8; 16]) -> Result<bool, Error> {
        self.session.assistant_cancel(&self.http, job)
    }
}
