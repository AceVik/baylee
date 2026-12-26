//! The signed-in account's own page: what Central keeps about it that the
//! player sees and changes in the client (`docs/client.md` §"The account
//! page"). Passwords, the recovery key, the private details and the account's
//! gateways stay on the website.
//!
//! Every part is asked on its own ([`Part`]): a Central from before
//! 22.12.2026 answers all but the address on its website alone, and one part
//! that gets no answer says nothing about the others.
use super::Account;
use crate::Error;
use central_api::email::{EmailRequest, EmailState};
use central_api::export::AccountExport;
use central_api::owner::{PlaySession, SessionInfo, SessionKind};
use central_api::picture::PictureUpload;
pub use central_api::picture::{PictureNotice, PictureReason, PictureRefusal, UploadBlock};
pub use central_client::{AccountSummary, OwnPicture};
use serde::Serialize;

/// Where the account is signed in.
#[derive(Debug)]
pub struct SignedIn {
    /// The client's session and the website's, the asking one first.
    pub sessions: Vec<SessionInfo>,
    /// The browsers that play at a gateway.
    pub plays: Vec<PlaySession>,
}

/// What became of a picture that was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// It is the account's picture now.
    Stored,
    /// No picture is taken from this account for now.
    Blocked,
    /// Central did not take the picture, and why.
    Refused(PictureRefusal),
}

/// What Central said of one part of the page.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum Part<T> {
    /// This is so.
    Told(T),
    /// This Central has it on its website alone.
    #[default]
    Website,
    /// It gave no answer this time: nothing is known, and it may be asked
    /// again.
    Failed(Error),
}

impl<T> Part<T> {
    /// What Central told, if it did.
    pub const fn told(&self) -> Option<&T> {
        match self {
            Self::Told(value) => Some(value),
            Self::Website | Self::Failed(_) => None,
        }
    }

    /// [`Self::told`], to be changed.
    pub const fn told_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Told(value) => Some(value),
            Self::Website | Self::Failed(_) => None,
        }
    }

    const fn failed(&self) -> Option<Error> {
        match self {
            Self::Failed(error) => Some(*error),
            Self::Told(_) | Self::Website => None,
        }
    }
}

/// Everything the page shows, read at once.
#[derive(Debug, Default)]
pub struct Own {
    /// The e-mail address and one that waits for its code.
    pub email: Part<EmailState>,
    /// Its names and its tag.
    pub summary: Part<AccountSummary>,
    /// The profile picture.
    pub picture: Part<OwnPicture>,
    /// Whether the public page is shown.
    pub public_page: Part<bool>,
    /// Where the account is signed in.
    pub signed_in: Part<SignedIn>,
}

impl Own {
    /// `Name#Tag`, as others see the player; the username while there is no
    /// display name.
    #[must_use]
    pub fn handle(&self) -> Option<String> {
        let summary = self.summary.told()?;
        let name = summary.display_name.as_ref().unwrap_or(&summary.username);
        Some(super::format_profile_handle(name.clone(), summary.tag))
    }

    /// Whether any part was told.
    const fn told_any(&self) -> bool {
        self.email.told().is_some()
            || self.summary.told().is_some()
            || self.picture.told().is_some()
            || self.public_page.told().is_some()
            || self.signed_in.told().is_some()
    }

    /// Why the first part without an answer has none.
    fn failure(&self) -> Option<Error> {
        self.email
            .failed()
            .or_else(|| self.summary.failed())
            .or_else(|| self.picture.failed())
            .or_else(|| self.public_page.failed())
            .or_else(|| self.signed_in.failed())
    }
}

/// Asks for one part. After one question got no answer at all the rest are
/// not asked: each would wait its ten seconds for the same.
///
/// A Central that does not know a request, and one that keeps it to its
/// website, both answer `401`, and so does a listener without the route
/// (`404`): `Rejected` for this client (`http::status_error`).
fn part<T>(silent: &mut bool, ask: impl FnOnce() -> Result<T, Error>) -> Part<T> {
    if *silent {
        return Part::Failed(Error::Unavailable);
    }
    match ask() {
        Ok(value) => Part::Told(value),
        Err(Error::Rejected) => Part::Website,
        Err(error) => {
            *silent = error == Error::Unavailable;
            Part::Failed(error)
        }
    }
}

/// The download: Central's export as it is and, beside it, what Central
/// holds of the e-mail address; the form of the website's file. The private
/// details and the reports of pictures are in that one alone.
#[derive(Serialize)]
struct ExportFile<'a> {
    #[serde(flatten)]
    account: &'a AccountExport,
    email: ExportedEmail<'a>,
}

#[derive(Serialize)]
struct ExportedEmail<'a> {
    address: Option<&'a str>,
    confirmed_at: Option<i64>,
    pending: Option<&'a str>,
    pending_until: Option<i64>,
}

fn export_text(
    account: &AccountExport,
    email: &EmailState,
) -> Result<zeroize::Zeroizing<String>, Error> {
    serde_json::to_string_pretty(&ExportFile {
        account,
        email: ExportedEmail {
            address: email.address.as_deref(),
            confirmed_at: email.confirmed_at,
            pending: email.pending.as_deref(),
            pending_until: email.pending_until,
        },
    })
    .map(zeroize::Zeroizing::new)
    .map_err(|_| Error::Unavailable)
}

impl Account {
    /// Reads the page.
    ///
    /// # Errors
    /// Only when no part was told: what kept Central from answering, and
    /// `Rejected` for a session that has ended.
    pub fn own(&self) -> Result<Own, Error> {
        let silent = &mut false;
        let own = Own {
            email: part(silent, || {
                self.session.email(&self.http, EmailRequest::Status)
            }),
            summary: part(silent, || self.session.account_summary(&self.http)),
            picture: part(silent, || self.session.own_picture(&self.http)),
            public_page: part(silent, || self.session.public_page(&self.http)),
            signed_in: part(silent, || self.signed_in()),
        };
        if own.told_any() {
            return Ok(own);
        }
        if let Some(error) = own.failure() {
            return Err(error);
        }
        // Every Central there is answers the address: an ended session is what
        // refuses all of it.
        self.check_active()?;
        Ok(own)
    }

    /// What Central keeps for the account and its e-mail address, as a file for
    /// the player. Needs a password sign-in less than 30 minutes old. The
    /// website's file holds more: the private details, and the reports of
    /// pictures.
    ///
    /// # Errors
    /// `Rejected` for an older sign-in.
    pub fn export_file(&self) -> Result<zeroize::Zeroizing<String>, Error> {
        let export = self.session.export(&self.http)?;
        let email = self.session.email(&self.http, EmailRequest::Status)?;
        export_text(&export, &email)
    }

    /// Whether the account has a display name and its tag. Without them
    /// Central carries no chat message of it.
    ///
    /// # Errors
    /// What kept Central from answering.
    pub fn named(&self) -> Result<bool, Error> {
        let summary = self.session.account_summary(&self.http)?;
        Ok(summary.tag.is_some()
            && summary
                .display_name
                .is_some_and(|name| !name.trim().is_empty()))
    }

    /// Chooses the display name of an account that has none; it is not
    /// changed later.
    ///
    /// # Errors
    /// `Rejected` for a name a person may not choose, `Conflict` when the
    /// account has another one by now.
    pub fn set_display_name(&self, name: &str) -> Result<(), Error> {
        self.session.set_display_name(&self.http, name)
    }

    /// Makes `png` the account's picture.
    ///
    /// # Errors
    /// `Busy` when the account sent too many, `Conflict` when a block began
    /// meanwhile, `TermsRequired` before Central's terms are accepted.
    pub fn send_picture(&self, png: &[u8]) -> Result<Sent, Error> {
        Ok(match self.session.upload_picture(&self.http, png)? {
            PictureUpload::Stored { .. } => Sent::Stored,
            PictureUpload::Blocked => Sent::Blocked,
            PictureUpload::Refused { reason } => Sent::Refused(reason),
        })
    }

    /// Removes the account's picture; nobody sees it from then on.
    ///
    /// # Errors
    /// As [`Self::send_picture`].
    pub fn remove_picture(&self) -> Result<(), Error> {
        self.session.remove_picture(&self.http)
    }

    /// Shows the public page, or hides it.
    ///
    /// # Errors
    /// As [`Self::send_picture`].
    pub fn show_public_page(&self, shown: bool) -> Result<(), Error> {
        self.session.show_public_page(&self.http, shown)
    }

    /// Signs the account out on the website.
    ///
    /// # Errors
    /// As [`Self::send_picture`].
    pub fn end_browser_session(&self) -> Result<(), Error> {
        self.session.end_browser_session(&self.http)
    }

    /// Signs the account out in one browser that plays at a gateway.
    ///
    /// # Errors
    /// As [`Self::send_picture`].
    pub fn end_play_session(&self, id: [u8; 16]) -> Result<(), Error> {
        self.session.end_play_session(&self.http, id)
    }

    /// Signs the account out everywhere but here: wherever it is signed in
    /// now, not where a page drawn earlier said it was. One that could not be
    /// ended keeps none of the others.
    ///
    /// # Errors
    /// The first one, once every session was tried; without any answer at
    /// once.
    pub fn end_others(&self) -> Result<(), Error> {
        let signed_in = self.signed_in()?;
        let website = signed_in
            .sessions
            .iter()
            .any(|session| !session.current && session.kind == SessionKind::Browser);
        every(
            website
                .then_some(None)
                .into_iter()
                .chain(signed_in.plays.iter().map(|play| Some(play.id))),
            |at| match at {
                None => self.end_browser_session(),
                Some(id) => self.end_play_session(id),
            },
        )
    }

    fn signed_in(&self) -> Result<SignedIn, Error> {
        Ok(SignedIn {
            sessions: self.session.sessions(&self.http)?,
            plays: self.session.play_sessions(&self.http)?,
        })
    }
}

/// Does `end` for every one of `all`, and answers the first error at the end.
/// Only without any answer it stops.
fn every<T>(
    all: impl Iterator<Item = T>,
    mut end: impl FnMut(T) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut first = Ok(());
    for one in all {
        let ended = end(one);
        if ended == Err(Error::Unavailable) {
            return ended;
        }
        first = first.and(ended);
    }
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Central that answers on its website alone is no failure; a part that
    /// got no answer is one, and the other parts do not wait for it again.
    #[test]
    fn each_part_is_told_refused_or_failed_on_its_own() {
        let silent = &mut false;
        assert_eq!(part(silent, || Ok(1)), Part::Told(1));
        assert_eq!(part::<u8>(silent, || Err(Error::Rejected)), Part::Website);
        assert_eq!(
            part::<u8>(silent, || Err(Error::Busy)),
            Part::Failed(Error::Busy)
        );
        assert_eq!(part(silent, || Ok(2)), Part::Told(2), "the next is asked");
        assert_eq!(
            part::<u8>(silent, || Err(Error::Unavailable)),
            Part::Failed(Error::Unavailable)
        );
        assert_eq!(
            part::<u8>(silent, || panic!("asked again")),
            Part::Failed(Error::Unavailable)
        );
    }

    #[test]
    fn a_page_with_one_answer_is_a_page() {
        let mut own = Own::default();
        assert_eq!((own.told_any(), own.failure()), (false, None));
        own.picture = Part::Failed(Error::TermsRequired);
        assert_eq!(
            (own.told_any(), own.failure()),
            (false, Some(Error::TermsRequired))
        );
        own.public_page = Part::Told(false);
        assert!(own.told_any());
    }

    /// One session that cannot be ended does not keep the others.
    #[test]
    fn every_other_session_is_tried() {
        let mut tried = Vec::new();
        let ended = every([1, 2, 3].into_iter(), |at| {
            tried.push(at);
            if at == 1 { Err(Error::Busy) } else { Ok(()) }
        });
        assert_eq!((ended, tried), (Err(Error::Busy), vec![1, 2, 3]));
        let mut tried = Vec::new();
        let ended = every([1, 2, 3].into_iter(), |at| {
            tried.push(at);
            Err(Error::Unavailable)
        });
        assert_eq!((ended, tried), (Err(Error::Unavailable), vec![1]));
    }

    /// The file holds the address as well, and nothing about this Central.
    #[test]
    fn the_download_holds_the_account_and_its_address() {
        let id = [1_u8; 16];
        let account: AccountExport = serde_json::from_value(serde_json::json!({
            "account": id, "username": "robin", "display_name": null,
            "display_name_at": null, "tag": null, "source": "registered", "legacy_id": null,
            "created_at": 1, "last_sign_in_at": null, "vault_epoch": 1,
            "document_revision": 1, "state": "enrolled", "admin": false,
            "recovery": true, "reset_until": null, "objects": 0, "object_bytes": 0,
            "archives": 0, "sessions": [], "terms": [], "gateways": [],
            "administers": [], "audit": [], "complete": true
        }))
        .expect("Central's export");
        let email = EmailState {
            mail: true,
            address: Some("robin@example.org".to_owned()),
            confirmed_at: Some(2),
            pending: None,
            pending_until: None,
        };
        let text = export_text(&account, &email).expect("written");
        let file: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(file["username"], "robin");
        assert_eq!(file["email"]["address"], "robin@example.org");
        assert!(file["email"].get("mail").is_none() && file.get("mail").is_none());
    }
}
