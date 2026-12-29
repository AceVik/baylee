//! Signing in from Baylee's own page: the page's half of it, as Central's
//! library does it (baylee-central `docs/page-sign-in.md`), and a session as
//! bytes for the page's reload.
//!
//! What is put away here is a secret. `clerk::far::Served` hands it to a keeper
//! that seals it, and forgets it with the answer or the sign-out.
use super::{Account, PairedSession, format_profile_handle};
use crate::{CentralHttp, Endpoint, Error, TicketedSocket, machine::now};
use central_api::{Token, page::PageSocket, wire::Request};
use central_client::{Session, page::PageSignIn};
use std::time::{Duration, SystemTime};
use zeroize::Zeroizing;

/// How long the browser may be away at the website.
const PATIENCE: Duration = Duration::from_secs(600);
/// A time in Unix seconds in front of what is put away: when a sign-in was begun,
/// or when a session ends.
const STAMP: usize = 8;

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
        let mut away = Zeroizing::new(Vec::with_capacity(STAMP + bytes.len()));
        away.extend_from_slice(&begun.to_be_bytes());
        away.extend_from_slice(&bytes);
        Ok((sign_in.address(), away))
    }

    /// Whether the page was opened with an answer to a sign-in: a code, to
    /// whatever it belongs.
    pub(crate) fn answers_a_sign_in(fragment: &str) -> bool {
        field(fragment, "code").is_some()
    }

    /// Finishes the sign-in that was put `away` with the `fragment` the browser
    /// came back with. It counts once, whatever comes of it. `None` for an answer
    /// to a sign-in that was not begun here: its code is spent, so that nobody
    /// else signs in with it either.
    ///
    /// # Errors
    /// `Rejected` for one that took too long and for what Central turns away.
    pub(crate) fn back_from_the_website(
        central: &Endpoint,
        away: Option<&[u8]>,
        fragment: &str,
    ) -> Result<Option<FromThePage>, Error> {
        let http = CentralHttp::new(central.clone());
        let begun = away.and_then(|away| {
            let (begun, away) = away.split_first_chunk::<STAMP>()?;
            let sign_in = PageSignIn::take_up(central, away).ok()?;
            same_state(&sign_in.address(), fragment).then_some((*begun, sign_in))
        });
        let Some((begun, sign_in)) = begun else {
            spend(&http, fragment);
            return Ok(None);
        };
        let waited = seconds(now()).checked_sub(u64::from_be_bytes(begun));
        if waited.is_none_or(|waited| waited > PATIENCE.as_secs()) {
            spend(&http, fragment);
            return Err(Error::Rejected);
        }
        let (session, account) = sign_in.redeem(&http, fragment)?;
        let arrived = PairedSession::new(http, session, account);
        let handle = arrived.profile_handle();
        Ok(Some((arrived.accept()?, Some(handle))))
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

    /// The session, for after a reload, and `until` when it lives without
    /// another renewal, where Central has said so.
    pub(crate) fn put_away(&self, until: Option<i64>) -> Result<Zeroizing<Vec<u8>>, Error> {
        let bytes = self.session.put_away()?;
        let mut kept = Zeroizing::new(Vec::with_capacity(STAMP + bytes.len()));
        kept.extend_from_slice(&until.unwrap_or(i64::MAX).to_be_bytes());
        kept.extend_from_slice(&bytes);
        Ok(kept)
    }

    /// Takes up what [`Self::put_away`] gave, and asks Central at once.
    ///
    /// # Errors
    /// `Rejected` once the session has ended. Any other error says nothing about
    /// the session, which goes on: the bytes are good for another try.
    pub(crate) fn take_up(central: &Endpoint, kept: &[u8]) -> Result<FromThePage, Error> {
        let (until, kept) = kept.split_first_chunk::<STAMP>().ok_or(Error::Rejected)?;
        if u64::try_from(i64::from_be_bytes(*until)).unwrap_or(0) <= seconds(now()) {
            return Err(Error::Rejected);
        }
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

/// The value of `name` behind the `#` of an address.
fn field<'a>(address: &'a str, name: &str) -> Option<&'a str> {
    let fragment = address.rsplit_once('#').map_or(address, |(_, after)| after);
    fragment
        .split('&')
        .find_map(|field| field.strip_prefix(name)?.strip_prefix('='))
}

/// Whether an answer carries the state of this question. Tokens compare by
/// digest.
fn same_state(question: &str, answer: &str) -> bool {
    let state = |text| Some(Token::from_hex(field(text, "state")?).ok()?.digest());
    state(question).is_some_and(|asked| state(answer) == Some(asked))
}

/// Makes the code of an answer worthless: Central spends it with a verifier that
/// does not fit. Whether that went through changes nothing here.
fn spend(http: &CentralHttp, fragment: &str) {
    let code = field(fragment, "code").and_then(|code| Token::from_hex(code).ok());
    if let (Some(code), Ok(verifier)) = (code, Token::generate()) {
        let verifier = verifier.to_secret_bytes().to_vec();
        let _ = http.exchange(&Request::PageRedeem { code, verifier }, None);
    }
}

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

#[cfg(test)]
mod tests {
    use crate::Endpoint;

    /// The site that serves the page lets it reach what Central's library asks.
    #[test]
    fn the_pages_policy_names_centrals_listener_for_it() {
        let site = include_str!("../../../../scripts/server/play-app.caddy");
        let (_, allowed) = site.split_once("connect-src ").unwrap();
        let allowed: Vec<&str> = allowed.split(';').next().unwrap().split(' ').collect();
        let live = Endpoint::live();
        for url in [
            live.page_url(),
            live.page_picture_url(),
            live.page_socket_url(),
            live.page_url().replacen("https", "wss", 1) + "/ranked/socket",
        ] {
            assert!(
                allowed
                    .iter()
                    .any(|to| url == *to || to.ends_with('/') && url.starts_with(to)),
                "{url}"
            );
        }
    }
}
