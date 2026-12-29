//! Signing in from Baylee's own page: the page's half of it, as Central's
//! library does it (baylee-central `docs/page-sign-in.md`), and a session as
//! bytes for the page's reload.
//!
//! What is put away here is a secret. `clerk::far::Served` hands it to a keeper
//! that seals it, and forgets it with the answer or the sign-out.
use super::{Account, PairedSession, format_profile_handle};
use crate::{CentralHttp, Endpoint, Error, TicketedSocket, machine::now};
use central_api::page::PageSocket;
use central_client::{Session, page::PageSignIn};
use std::time::{Duration, SystemTime};
use zeroize::Zeroizing;

/// How long the browser may be away at the website.
const PATIENCE: Duration = Duration::from_secs(600);
/// When a sign-in was begun, in Unix seconds, in front of what is put away of it.
const BEGUN: usize = 8;

/// An account that signed in from the page, and its name for the lobby's header.
pub(crate) type FromThePage = (Account, Option<String>);

impl Account {
    /// Begins a sign-in at the website: where the browser goes, and what is put
    /// away for the time it is there.
    pub(crate) fn leave_for_the_website(
        central: &Endpoint,
    ) -> Result<(String, Zeroizing<Vec<u8>>), Error> {
        let sign_in = PageSignIn::begin(central)?;
        let (begun, bytes) = (seconds(now()), sign_in.put_away());
        let mut away = Zeroizing::new(Vec::with_capacity(BEGUN + bytes.len()));
        away.extend_from_slice(&begun.to_be_bytes());
        away.extend_from_slice(&bytes);
        Ok((sign_in.address(), away))
    }

    /// Finishes the sign-in that was put away with the `fragment` the browser
    /// came back with. It counts once, whatever comes of it.
    ///
    /// # Errors
    /// `Rejected` for an answer to another question or one that took too long,
    /// before anything is sent, and for what Central turns away.
    pub(crate) fn back_from_the_website(
        central: &Endpoint,
        away: &[u8],
        fragment: &str,
    ) -> Result<FromThePage, Error> {
        let (begun, away) = away.split_first_chunk::<BEGUN>().ok_or(Error::Rejected)?;
        let waited = seconds(now()).checked_sub(u64::from_be_bytes(*begun));
        if waited.is_none_or(|waited| waited > PATIENCE.as_secs()) {
            return Err(Error::Rejected);
        }
        let http = CentralHttp::new(central.clone());
        let (session, account) = PageSignIn::take_up(central, away)?.redeem(&http, fragment)?;
        let arrived = PairedSession::new(http, session, account);
        let handle = arrived.profile_handle();
        Ok((arrived.accept()?, Some(handle)))
    }

    /// A way into Central's push socket for a page, which can send no header with
    /// a socket.
    ///
    /// # Errors
    /// `Rejected` once the session ended and for every session but a page's;
    /// `Busy` with too many of them open; transport failures.
    pub fn push_socket(&self) -> Result<TicketedSocket, Error> {
        let given = self.session.socket_ticket(&self.http, PageSocket::Push)?;
        Ok(TicketedSocket {
            url: self.http.endpoint().page_socket_url(),
            ticket: given.ticket.hex(),
        })
    }

    /// The session and the master key, for after a reload.
    pub(crate) fn put_away(&self) -> Result<Zeroizing<Vec<u8>>, Error> {
        self.session.put_away()
    }

    /// Takes up what [`Self::put_away`] gave, and asks Central at once.
    ///
    /// # Errors
    /// `Rejected` once the session has ended. Any other error says nothing about
    /// the session, which goes on: the bytes are good for another try.
    pub(crate) fn take_up(central: &Endpoint, kept: &[u8]) -> Result<FromThePage, Error> {
        let http = CentralHttp::new(central.clone());
        let session = Session::take_up(&http, kept)?;
        let account = Self::restored(http, session).map_err(|failed| failed.error)?;
        let handle = account.session.account_summary(&account.http).ok();
        let handle = handle.map(|told| {
            let name = told.display_name.filter(|name| !name.trim().is_empty());
            format_profile_handle(name.unwrap_or(told.username), told.tag)
        });
        Ok((account, handle))
    }
}

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}
