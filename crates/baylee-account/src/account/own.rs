//! The signed-in account's own page: what Central keeps about it that the
//! player sees and changes in the client (`docs/client.md` §"The account
//! page"). Passwords, the recovery key, the private details and the account's
//! gateways stay on the website.
//!
//! A Central that answers one of these on its website alone says `Rejected`;
//! [`Own`] keeps that as `None`, and the client then opens the website's page
//! for it.
use super::Account;
use crate::Error;
use central_api::email::{EmailRequest, EmailState};
use central_api::owner::{PlaySession, SessionInfo};
use central_api::picture::{Picture, PictureNotice, UploadBlock};

/// The account's own picture, and what an administrator said of it.
#[derive(Debug)]
pub struct OwnPicture {
    /// The current one.
    pub picture: Option<Picture>,
    /// An administrator's last removal: when and why.
    pub notice: Option<PictureNotice>,
    /// Until when no picture is taken.
    pub block: Option<UploadBlock>,
}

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
    /// Central could not use the file.
    Refused,
}

/// Everything the page shows, read at once. `None` is what this Central
/// answers on its website alone.
#[derive(Debug, Default)]
pub struct Own {
    /// The e-mail address and one that waits for its code.
    pub email: Option<EmailState>,
    /// The profile picture.
    pub picture: Option<OwnPicture>,
    /// Whether the public page is shown.
    pub public_page: Option<bool>,
    /// Where the account is signed in.
    pub signed_in: Option<SignedIn>,
}

/// `None` where this Central has the answer on its website alone.
fn offered<T>(answer: Result<T, Error>) -> Result<Option<T>, Error> {
    match answer {
        Ok(value) => Ok(Some(value)),
        Err(Error::Rejected) => Ok(None),
        Err(error) => Err(error),
    }
}

impl Account {
    /// Reads the page.
    ///
    /// # Errors
    /// Whatever keeps Central from answering; an ended session is told by
    /// [`Account::check_active`].
    pub fn own(&self) -> Result<Own, Error> {
        Ok(Own {
            email: offered(self.session.email(&self.http, EmailRequest::Status))?,
            picture: offered(self.own_picture())?,
            public_page: offered(self.public_page())?,
            signed_in: offered(self.signed_in())?,
        })
    }

    /// What Central stores about the account, as a file for the player: the
    /// same document the website saves. Needs a password sign-in less than 30
    /// minutes old.
    ///
    /// # Errors
    /// `Rejected` for an older sign-in.
    pub fn export_file(&self) -> Result<zeroize::Zeroizing<String>, Error> {
        let export = self.session.export(&self.http)?;
        serde_json::to_string_pretty(&export)
            .map(zeroize::Zeroizing::new)
            .map_err(|_| Error::Unavailable)
    }

    // The native listener of the pinned Central (2a5c64f2) answers none of
    // the following; the calls exist in the next one (`central_client`
    // `Session::{own_picture, upload_picture, remove_picture, public_page,
    // show_public_page, sessions, play_sessions, end_play_session,
    // end_browser_session}`) and replace these bodies when the pin moves.
    // Until then each says what that Central says.

    #[allow(clippy::unused_self)]
    fn own_picture(&self) -> Result<OwnPicture, Error> {
        Err(Error::Rejected)
    }

    #[allow(clippy::unused_self)]
    fn public_page(&self) -> Result<bool, Error> {
        Err(Error::Rejected)
    }

    #[allow(clippy::unused_self)]
    fn signed_in(&self) -> Result<SignedIn, Error> {
        Err(Error::Rejected)
    }

    /// Makes `png` the account's picture.
    ///
    /// # Errors
    /// `Busy` when the account sent too many, `TermsRequired` before
    /// Central's terms are accepted, `Rejected` from a Central that takes
    /// pictures on its website alone.
    #[allow(clippy::unused_self)]
    pub fn send_picture(&self, png: &[u8]) -> Result<Sent, Error> {
        let _ = png;
        Err(Error::Rejected)
    }

    /// Removes the account's picture; nobody sees it from then on.
    ///
    /// # Errors
    /// As [`Self::send_picture`].
    #[allow(clippy::unused_self)]
    pub fn remove_picture(&self) -> Result<(), Error> {
        Err(Error::Rejected)
    }

    /// Shows the public page, or hides it.
    ///
    /// # Errors
    /// As [`Self::send_picture`].
    #[allow(clippy::unused_self)]
    pub fn show_public_page(&self, shown: bool) -> Result<(), Error> {
        let _ = shown;
        Err(Error::Rejected)
    }

    /// Signs the account out on the website.
    ///
    /// # Errors
    /// As [`Self::send_picture`].
    #[allow(clippy::unused_self)]
    pub fn end_browser_session(&self) -> Result<(), Error> {
        Err(Error::Rejected)
    }

    /// Signs the account out in one browser that plays at a gateway.
    ///
    /// # Errors
    /// As [`Self::send_picture`].
    #[allow(clippy::unused_self)]
    pub fn end_play_session(&self, id: [u8; 16]) -> Result<(), Error> {
        let _ = id;
        Err(Error::Rejected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Central that answers on its website alone is no failure, and a
    /// Central that cannot be reached is.
    #[test]
    fn a_refusal_means_the_website_and_silence_means_trouble() {
        assert_eq!(offered(Ok(1)), Ok(Some(1)));
        assert_eq!(offered::<u8>(Err(Error::Rejected)), Ok(None));
        assert_eq!(
            offered::<u8>(Err(Error::Unavailable)),
            Err(Error::Unavailable)
        );
    }
}
