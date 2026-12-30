//! What Central keeps about the account that its page shows.
use crate::Error;
pub use central_api::picture::{PictureNotice, PictureReason, PictureRefusal, UploadBlock};
use central_api::{
    email::EmailState,
    owner::{PlaySession, SessionInfo},
    picture::Picture,
};

/// What the account is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountSummary {
    /// The name it signs in with.
    pub username: String,
    /// Its display name, if it chose one.
    pub display_name: Option<String>,
    /// Its tag, if it has one.
    pub tag: Option<u32>,
    /// Whether it has a recovery code.
    pub recovery: bool,
    /// The password sign-in of this session, in Unix seconds.
    pub signed_in_at: i64,
}

#[cfg(feature = "client")]
impl From<central_client::AccountSummary> for AccountSummary {
    fn from(told: central_client::AccountSummary) -> Self {
        let central_client::AccountSummary {
            username,
            display_name,
            tag,
            recovery,
            signed_in_at,
        } = told;
        Self {
            username,
            display_name,
            tag,
            recovery,
            signed_in_at,
        }
    }
}

/// The account's own picture, with what an administrator did about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnPicture {
    /// The current picture, if any.
    pub picture: Option<Picture>,
    /// An administrator's last removal, if any: when and why.
    pub notice: Option<PictureNotice>,
    /// An upload block in force, if any.
    pub block: Option<UploadBlock>,
}

#[cfg(feature = "client")]
impl From<central_client::OwnPicture> for OwnPicture {
    fn from(told: central_client::OwnPicture) -> Self {
        let central_client::OwnPicture {
            picture,
            notice,
            block,
        } = told;
        Self {
            picture,
            notice,
            block,
        }
    }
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
        Some(format_profile_handle(name.clone(), summary.tag))
    }
}

pub(crate) fn format_profile_handle(name: String, tag: Option<u32>) -> String {
    match tag {
        Some(tag) => format!("{name}#{tag:04x}"),
        None => name,
    }
}
